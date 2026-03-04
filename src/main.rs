// Copyright (c) 2024 Aaron Brodersen. All rights reserved.
// Licensed under the MIT license. See LICENSE file for details.

use anyhow::{Context, Result};
use clap::Parser;
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Configuration directories to watch (comma-separated)
    #[arg(short, long, env = "CONFIG_DIR")]
    config_dir: Option<String>,

    /// Process name to send signal to (alternative to pid-file)
    #[arg(short, long, env = "PROCESS_NAME")]
    process_name: Option<String>,

    /// PID file to read process ID from (alternative to process-name)
    #[arg(short = 'f', long, env = "PID_FILE")]
    pid_file: Option<PathBuf>,

    /// Signal to send on config change (default: SIGHUP)
    #[arg(short, long, env = "RELOAD_SIGNAL", default_value = "SIGHUP")]
    reload_signal: String,

    /// Enable verbose logging
    #[arg(short, long, env = "VERBOSE", default_value = "false")]
    verbose: bool,
}

fn parse_signal(s: &str) -> Result<std::os::raw::c_int> {
    match s.to_uppercase().as_str() {
        "SIGHUP" => Ok(signal_hook::consts::SIGHUP),
        "SIGINT" => Ok(signal_hook::consts::SIGINT),
        "SIGTERM" => Ok(signal_hook::consts::SIGTERM),
        "SIGUSR1" => Ok(signal_hook::consts::SIGUSR1),
        "SIGUSR2" => Ok(signal_hook::consts::SIGUSR2),
        _ => anyhow::bail!(
            "Unknown signal: {}. Use SIGHUP, SIGINT, SIGTERM, SIGUSR1, or SIGUSR2",
            s
        ),
    }
}

fn find_pid_by_name(name: &str) -> Result<u32> {
    let pid_content =
        std::fs::read_to_string("/proc/self/status").context("Failed to read /proc/self/status")?;

    for line in pid_content.lines() {
        if line.starts_with("Pid:") {
            let current_pid: u32 = line
                .split_whitespace()
                .nth(1)
                .context("Failed to parse current PID")?
                .parse()
                .context("Failed to parse PID as number")?;

            let proc_dir = PathBuf::from("/proc");
            for entry in std::fs::read_dir(proc_dir)? {
                let entry = entry?;
                let path = entry.path();

                if let Ok(pid_str) = path.file_name().unwrap().to_str().unwrap().parse::<u32>() {
                    if pid_str == current_pid {
                        continue;
                    }

                    let cmdline_path = path.join("comm");
                    if let Ok(cmdline) = std::fs::read_to_string(&cmdline_path) {
                        if cmdline.trim() == name {
                            return Ok(pid_str);
                        }
                    }
                }
            }
        }
    }

    anyhow::bail!("Process '{}' not found", name)
}

fn read_pid_file(path: &PathBuf) -> Result<u32> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read PID file: {}", path.display()))?;

    let pid = content
        .trim()
        .parse::<u32>()
        .with_context(|| format!("Failed to parse PID from file: {}", path.display()))?;

    Ok(pid)
}

fn send_signal_to_pid(pid: u32, signal: std::os::raw::c_int) -> Result<()> {
    unsafe {
        if libc::kill(pid as libc::pid_t, signal) != 0 {
            anyhow::bail!(
                "Failed to send signal to PID {}: {}",
                pid,
                std::io::Error::last_os_error()
            );
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        tracing_subscriber::fmt()
            .with_env_filter("config_reloader=debug,debug")
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter("config_reloader=info")
            .init();
    }

    let config_dirs: Vec<PathBuf> = args
        .config_dir
        .ok_or_else(|| anyhow::anyhow!("CONFIG_DIR is required"))?
        .split(',')
        .map(|s| PathBuf::from(s.trim()))
        .collect();

    if config_dirs.is_empty() {
        anyhow::bail!("At least one config directory must be specified");
    }

    for dir in &config_dirs {
        if !dir.exists() {
            anyhow::bail!("Config directory does not exist: {}", dir.display());
        }
    }

    let signal = parse_signal(&args.reload_signal)?;
    tracing::info!("Using signal: {:?}", signal);

    let pid = if let Some(pid_file) = &args.pid_file {
        tracing::info!("Reading PID from file: {}", pid_file.display());
        read_pid_file(pid_file)?
    } else if let Some(process_name) = &args.process_name {
        tracing::info!("Finding process by name: {}", process_name);
        find_pid_by_name(process_name)?
    } else {
        anyhow::bail!("Either --pid-file or --process-name must be specified");
    };

    tracing::info!("Target PID: {}", pid);

    let (tx, rx) = mpsc::channel();

    let mut watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                let _ = tx.send(event);
            }
        },
        Config::default().with_poll_interval(Duration::from_secs(2)),
    )?;

    for dir in &config_dirs {
        tracing::info!("Watching directory: {}", dir.display());
        watcher
            .watch(dir, RecursiveMode::Recursive)
            .with_context(|| format!("Failed to watch directory: {}", dir.display()))?;
    }

    let mut last_events: HashSet<(notify::EventKind, PathBuf)> = HashSet::new();
    let debounce_duration = Duration::from_millis(500);

    tracing::info!("Config reloader started, watching for changes...");

    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(event) => {
                let is_relevant = matches!(
                    event.kind,
                    notify::EventKind::Create(_)
                        | notify::EventKind::Modify(_)
                        | notify::EventKind::Remove(_)
                );

                if !is_relevant {
                    continue;
                }

                for path in &event.paths {
                    let event_key = (event.kind.clone(), path.clone());
                    if last_events.contains(&event_key) {
                        continue;
                    }
                    last_events.insert(event_key);
                }

                std::thread::sleep(debounce_duration);
                last_events.clear();

                if args.verbose {
                    tracing::debug!("Event: {:?}", event);
                }

                tracing::info!(
                    "Config change detected, sending {:?} to PID {}",
                    signal,
                    pid
                );

                if let Err(e) = send_signal_to_pid(pid, signal) {
                    tracing::error!("Failed to send signal: {}", e);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }

    Ok(())
}

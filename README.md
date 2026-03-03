# config-reloader

A lightweight Kubernetes sidecar to watch configuration files and trigger application reloads via signals.

## Overview

`config-reloader` watches one or more configuration directories for changes and sends a signal (default: SIGHUP) to a target process when changes are detected. This enables hot-reloading for applications that support it (e.g., nginx, gunicorn, pgbouncer, postgresql).

## Features

- **File watching** - Uses inotify (via `notify` crate) for efficient file system monitoring
- **Signal sending** - Supports SIGHUP, SIGINT, SIGTERM, SIGUSR1, SIGUSR2
- **Flexible PID resolution** - Find target process by name or read from PID file
- **Configuration** - CLI arguments and/or environment variables
- **Small image** - ~15MB Docker image based on debian-slim

## Installation

### From source

```bash
cargo build --release
```

### Docker

```bash
docker build -t config-reloader .
```

## Usage

### CLI Options

```
config-reloader [OPTIONS]

Options:
  -c, --config-dir <CONFIG_DIR>        Configuration directories to watch (comma-separated) [env: CONFIG_DIR=]
  -p, --process-name <PROCESS_NAME>    Process name to send signal to (alternative to pid-file) [env: PROCESS_NAME=]
  -f, --pid-file <PID_FILE>            PID file to read process ID from (alternative to process-name) [env: PID_FILE=]
  -r, --reload-signal <RELOAD_SIGNAL>  Signal to send on config change (default: SIGHUP) [env: RELOAD_SIGNAL=] [default: SIGHUP]
  -v, --verbose                        Enable verbose logging [env: VERBOSE=]
  -h, --help                           Print help
  -V, --version                        Print version
```

### Environment Variables

| Variable | Description | Required |
|----------|-------------|----------|
| `CONFIG_DIR` | Comma-separated list of directories to watch | Yes |
| `PROCESS_NAME` | Process name to find and signal | No* |
| `PID_FILE` | Path to file containing PID | No* |
| `RELOAD_SIGNAL` | Signal to send (default: SIGHUP) | No |
| `VERBOSE` | Enable verbose logging | No |

*Either `PROCESS_NAME` or `PID_FILE` must be specified.

### Examples

#### Using process name

```bash
config-reloader -c /etc/myapp/config -p myapp
```

#### Using PID file

```bash
config-reloader -c /etc/myapp/config -f /tmp/myapp.pid
```

#### Using environment variables

```bash
export CONFIG_DIR=/etc/myapp/config
export PID_FILE=/tmp/myapp.pid
export RELOAD_SIGUSR1=true
config-reloader
```

## Kubernetes Usage

Add as a sidecar container to your Pod:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: my-app
spec:
  shareProcessNamespace: true
  containers:
  - name: app
    image: my-app:latest
    # ...
  - name: config-reloader
    image: config-reloader:latest
    env:
    - name: CONFIG_DIR
      value: /etc/myapp/
    - name: PID_FILE
      value: /tmp/app.pid
    volumeMounts:
    - name: config
      mountPath: /etc/myapp/
  volumes:
  - name: config
    configMap:
      name: my-app-config
```

**Note:** Requires `shareProcessNamespace: true` to signal processes in other containers.

## License

Apache-2.0
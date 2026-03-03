# Agent Instructions

This project uses prek for git hooks and conventional commits.

## Pre-commit Hooks

Run `prek install` to set up git hooks. The following hooks are configured:

- **rustfmt** - Format Rust code
- **cargo check** - Check for compilation errors
- **cargo test** - Run tests
- **conventional-commit** - Validate commit messages follow conventional commits format

## Conventional Commits

Commit messages must follow the conventional commits specification:

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

- `feat`: A new feature
- `fix`: A bug fix
- `docs`: Documentation only changes
- `style`: Changes that do not affect the meaning of the code (formatting)
- `refactor`: Code change that neither fixes a bug nor adds a feature
- `perf`: A code change that improves performance
- `test`: Adding missing tests or correcting existing tests
- `chore`: Changes to the build process or auxiliary tools

### Examples

```
feat: add pid file support
fix: handle missing config directory
docs: update readme with kubernetes examples
```

## Release Process

Releases are automated using the release.sh script. To create a release:

1. Ensure you're on main branch and have the latest changes
2. Run `./scripts/release.sh` which uses convco to bump the version based on conventional commits
3. Push the tags

The release pipeline will:
- Build and test the code
- Build a Docker image
- Push the image to the registry

## Building

```bash
cargo build --release
```

## Running Tests

```bash
cargo test
```

## Docker Build

```bash
docker build -t config-reloader .
```

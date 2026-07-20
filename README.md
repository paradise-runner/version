# version-cli

**version** is a CLI tool that tells you the name and version of any project — regardless of language or build system.

Point it at a repo root and it:

1. Scans the project's manifest files (Cargo.toml, package.json, pyproject.toml, etc.)
2. Prints the project name and version
3. Falls back to the latest `git` tag when the manifest doesn't specify a version

## Installation

### From source

```sh
cargo install version-cli
```

### Pre-built binaries

Download the archive for your platform from the [latest release](https://github.com/edwardchampion/version-cli/releases/latest).

## Usage

```sh
# Basic usage
version /path/to/project

# JSON output (useful for scripting)
version --json /path/to/project

# Just the version string (great for CI / scripts)
version --only-version /path/to/project

# Just the project name
version --only-name /path/to/project
```

Example output:

```
my-app 1.4.2 (node, package.json)
my-lib 0.3.0 (rust, Cargo.toml)
```

If the manifest doesn't contain a version, the tool checks `git describe --tags` and strips the leading `v` (e.g. `v2.1.0` → `2.1.0`).

### Scripting examples

```sh
# Tag a Docker image with the project version
docker build -t my-app:$(version --only-version .)

# Read the project name in CI
NAME=$(version --only-name .)
echo "Building $NAME..."

# Combine with --json for more structured scripting
version --only-name --only-version --json .
```

## Supported ecosystems

| Ecosystem | Manifest file(s)                        |
|-----------|-----------------------------------------|
| Node      | `package.json`                          |
| Rust      | `Cargo.toml`                            |
| Go        | `go.mod`                                |
| Python    | `pyproject.toml`, `setup.cfg`, `setup.py` |
| Elixir    | `mix.exs`                               |
| JVM       | `pom.xml`, `build.gradle`, `build.gradle.kts`, `gradle.properties` |
| Ruby      | `*.gemspec`                             |
| PHP       | `composer.json`                         |
| .NET      | `*.csproj`, `Directory.Build.props`      |
| Swift     | `Package.swift`                         |

When a repo contains multiple projects (e.g. a monorepo with both `package.json` and `Cargo.toml`), all matching projects are listed.

## How it works

Each ecosystem has a *detector* that reads the project manifest and extracts the name and version. If no version is found in the manifest, a `git describe --tags` fallback is attempted.

## Development

```sh
git clone https://github.com/edwardchampion/version-cli
cd version-cli
cargo build
cargo test
```

## License

MIT

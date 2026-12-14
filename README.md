# xp3-cli

A fast, lightweight command-line tool written in Rust to pack, unpack, and inspect KiriKiri `.xp3` archives.

## Features

- **Pack**: Compress a directory of assets into a single `.xp3` archive with configurable compression levels (`0`–`9`).
- **Unpack**: Extract files from an `.xp3` archive with built-in path traversal protection (`..` and root path sanitization).
- **List**: Preview all file entries and total file count inside an archive without extracting.
- **Sensible Defaults**: Automatically infers output paths in the current working directory when omitted.

## Installation

### From Source

Ensure you have the [Rust toolchain](https://www.rust-lang.org/tools/install) (Edition 2024 / Rust 1.85+) installed, then build and install the `xp3` binary:

```bash
git clone https://github.com/ddCeka/xp3-cli
cd xp3-cli
cargo install --path .
```

Or build a standalone release binary:

```bash
cargo build --release
# Binary will be located at target/release/xp3
```

## Usage

```bash
xp3 <COMMAND> [OPTIONS]
```

### Pack a Directory

Create an `.xp3` archive from a target directory:

```bash
# Specify an output file and compression level (0-9)
xp3 pack ./game_assets ./data.xp3 -c 6

# Omit output path to automatically create ./game_assets.xp3 in the current directory
xp3 pack ./game_assets
```

| Argument / Option | Description |
| :--- | :--- |
| `<INPUT_DIR>` | Source directory containing files to archive |
| `[OUT_XP3]` | Optional output `.xp3` file path (defaults to `./<INPUT_DIR>.xp3`) |
| `-c, --compression <LEVEL>` | Optional compression level from `0` (none) to `9` (max) |

### Unpack an Archive

Extract files from an `.xp3` archive:

```bash
# Extract into a specific directory
xp3 unpack ./data.xp3 ./extracted

# Omit output path to extract directly into the current directory
xp3 unpack ./data.xp3
```

| Argument | Description |
| :--- | :--- |
| `<INPUT_XP3>` | Path to the `.xp3` archive to extract |
| `[OUT_DIR]` | Optional destination directory (defaults to `.`) |

> **Security Note:** During extraction, archive entry paths are normalized and checked against directory traversal (`..` or drive prefixes). Unsafe entries are automatically skipped.

### List Archive Contents

Inspect the files inside an `.xp3` archive without extracting them:

```bash
xp3 list ./data.xp3
```

## Credits & Acknowledgments

- **[xp3](https://crates.io/crates/xp3)** by [storycraft](https://github.com/storycraft): Provides the core runtime-agnostic XP3 archive reading and writing implementation powering this CLI (originally adapted from [storycraft/xp3-tool](https://github.com/storycraft/xp3-tool)).
- **[clap](https://crates.io/crates/clap)**: Command-line argument parsing.
- **[anyhow](https://crates.io/crates/anyhow)**: Ergonomic error handling.
- **[tokio](https://crates.io/crates/tokio)**: Async I/O traits and stream copying utilities.

## License

This project is licensed under the [MIT License](LICENSE).

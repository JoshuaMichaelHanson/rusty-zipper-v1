# Rusty Zipper

Rusty Zipper is a Rust-based tool designed to assist with grading programming assignments by automatically finding and extracting archive files (`.zip`, `.tar`, `.tar.gz`, `.tgz`) into organized directories. It offers both a Command Line Interface (CLI) and a Terminal User Interface (TUI).

## Co-Authors
- **Josh Hanson**
- **Antigravity**

## Features
- **CLI Mode**: Automatically scans the current directory and extracts all supported archives into folders named after the archive.
- **TUI Mode**: Interactive file system navigation, allowing you to select specific archives to extract or directories to zip.
- **Multi-format Support**: Handles `.zip`, `.tar`, and `.tar.gz` / `.tgz` files.
- **Zip Creation**: Create `.zip` archives from directories via the TUI.

## Installation
Ensure you have Rust and Cargo installed.
```bash
git clone <repository-url>
cd rusty-zipper-1
cargo build --release
```

## Usage

### TUI Mode (Default)
Run the application without arguments to start the interactive TUI:
```bash
cargo run
```
- **Navigation**: Use Up/Down arrows and Enter to navigate directories.
- **Extract**: Select an archive file and press Enter (or follow prompts) to extract it.
- **Zip**: Select a directory or file and press `z` to create a `.zip` archive.
- **Quit**: Press `q` to exit.

### CLI Mode
Run with the `--cli` flag to automatically extract all archives in the current directory:
```bash
cargo run -- --cli
```

To zip all files in the current directory:
```bash
cargo run -- --cli --zip
```

Options:
- `--format <format>`: Specify output format (zip, tar, tar.gz, tgz). Default: zip.
- `--output <filename>`: Specify output filename. Default: `rusty-zipped.<format>`.

Example:
```bash
cargo run -- --cli --zip --format tar.gz --output my-backup.tar.gz
```

## Testing

### Automated Tests
Run the standard Rust test suite:
```bash
cargo test
```

### Manual Verification
To manually verify the functionality:
1. Create a `test_zips` directory.
2. Populate it with dummy files and archives (zip, tar, tar.gz).
3. Run `cargo run -- --cli` inside that directory to verify bulk extraction.
4. Run `cargo run` to verify TUI navigation and interactive operations.

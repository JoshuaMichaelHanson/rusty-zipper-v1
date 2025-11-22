# Rusty Zipper

A robust, Rust-based CLI and TUI tool for managing zip archives. Rusty Zipper allows you to easily zip and unzip files, supporting multiple formats like `.zip`, `.tar`, `.tar.gz`, and `.tgz`.

## Features

*   **CLI Mode**: Automate zipping and unzipping tasks from the command line.
*   **TUI Mode**: Interactive Terminal User Interface for navigating directories and managing archives.
*   **Multi-Format Support**: Handles `.zip`, `.tar`, `.tar.gz`, `.tgz`, and `.7z` archives. Also supports extracting `.iso` files.
*   **Batch Operations**: Zip or unzip multiple files at once with progress tracking.
*   **Cross-Platform**: Works on Windows, macOS, and Linux.

## Installation

Ensure you have Rust installed. Then clone the repository and build:

```bash
git clone https://github.com/yourusername/rusty-zipper.git
cd rusty-zipper
cargo build --release
```

## Usage

### TUI Mode (Interactive)

Run the application without arguments to start the TUI:

```bash
cargo run
# or
./target/release/rusty-zipper
```

**TUI Controls:**

| Key | Action |
| :--- | :--- |
| `↑` / `↓` | Navigate file list |
| `Enter` | Enter directory / Unzip single file |
| `s` | Toggle selection of highlighted item |
| `a` | Select all files in current directory |
| `z` | Zip selected files (or highlighted if none selected) |
| `u` | Unzip selected archives (or highlighted if none selected) |
| `i` | **Quick Zip**: Zip all files in current directory |
| `o` | **Quick Unzip**: Unzip all archives in current directory |
| `h` | Show Help Dialog |
| `q` | Quit |

### CLI Mode (Automation)

Use the `--cli` flag to run in command-line mode.

**Unzip all archives in current directory:**
```bash
cargo run -- --cli
```

**Zip all files in current directory:**
```bash
cargo run -- --cli --zip
```

**Zip with custom output filename:**
```bash
cargo run -- --cli --zip --output my-backup.zip
```

**Zip with specific format (e.g., 7z, tar.gz):**
```bash
cargo run -- --cli --zip --format 7z
```

**Show CLI Help:**
```bash
cargo run -- --help
```

## Screenshots

*(Screenshots to be added)*

## License

This project is licensed under the MIT License.

## Copyright

Developed by **Josh Hanson** and **Antigravity** (Google DeepMind).

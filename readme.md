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
git clone https://github.com/JoshuaMichaelHanson/rusty-zipper-v1.git
cd rusty-zipper-v1
cargo build --release
```

## Usage

### TUI Mode (Interactive)

Run the application without arguments to start the TUI:

```bash
cargo run
# or
./target/release/rusty-zipper-1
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
| `i` | **Quick Zip (in)**: Zip all files in current directory |
| `o` | **Quick Unzip (out)**: Unzip all archives in current directory |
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

## Run anywhere
Can be done on any OS  
Windows example:
```bash
# Create utils folder
mkdir C:\Development\utils-custom

# Copy the binary to the utils folder
Copy-Item .\target\release\rusty-zipper-1 C:\Development\utils-custom

# Add utils folder to PATH
$env:Path += ";C:\Development\utils-custom"

# Test it works
rusty-zipper-1 --help
```

### Compress vs Uncompress
Compress will create a file in the directory where you run the command from. Allows you to use the TUI to navigate multiple directories and select files to compress into one file. As long as use same name.ext will add to file if it exists in the directory from where the command was run. 

If you want to use the --cli to compress a whole directory into itself run from that directory.

Uncompress will always make a folder in the same directory as the file you are uncompressing no matter where the command is run from.

Originaly created for unzipping student homework files for grading and got tired of clicking on them one by one and the clicking again to confirm.  Now I can just run the `rusty-zipper-1 --cli` command and it will unzip all the files in the directory into a folder for each students homework for that week.  All the rest of the features including the TUI are just bonuses.

## Screenshots

![alt text](image-9.png)

![alt text](image-10.png)

![alt text](image-11.png)

![alt text](image.png)

![alt text](image-3.png)

![alt text](image-4.png)

![alt text](image-5.png)

![alt text](image-6.png)

![alt text](image-7.png)

![alt text](image-8.png)




## License

This project is licensed under the MIT License.

## Copyright

Developed by **Josh Hanson** and **Antigravity** (Google DeepMind).

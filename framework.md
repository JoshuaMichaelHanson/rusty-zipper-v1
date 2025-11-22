# Framework

## Core
- **Language**: Rust
- **Build Tool**: Cargo

## Libraries
- **CLI**: `clap`
- **TUI**: `cursive` (with `crossterm-backend`)
- **Archive Handling**:
    - `zip`: For reading and writing .zip files.
    - `tar`: For reading .tar files.
    - `flate2`: For handling gzip compression (.tar.gz).
    - `sevenz-rust2`: For handling .7z archives (read/write).
    - `iso9660`: For reading .iso images.
- **Filesystem**:
    - `walkdir`: For recursive directory traversal during zip creation.
    - `std::fs`: Standard file system operations.

# Test Strategy

## Automated Tests
- Run `cargo test` to execute the full test suite.
- **Integration Tests**: `tests/integration_tests.rs` covers round-trip compression/decompression for Zip, Tar, Gz, and 7z, as well as extraction of sample files.

## Manual Verification
Since this is a TUI and file-system heavy application, manual verification is primary.

### CLI Mode Verification
1. Create a directory with sample archives (`.zip`, `.tar`, `.tar.gz`).
2. Run `cargo run -- --cli`.
3. Verify that new directories are created for each archive and contain the correct files.

### TUI Mode Verification
1. Run `cargo run`.
2. **Navigation**: Ensure you can enter and exit directories.
3. **Extraction**: Select an archive and confirm the extraction dialog works.
4. **Creation**: Highlight a directory, press `z`, enter a name, and verify the zip file is created.

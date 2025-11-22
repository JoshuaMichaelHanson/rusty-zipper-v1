# Task History

## Phase 1: Expanded Format Support & Debugging

### Objective
Extend the application to support `.7z`, `.rar`, and `.iso` formats in addition to the existing `.zip`, `.tar`, and `.gz` support. Ensure robust extraction and creation capabilities where possible.

### Work Log

#### 1. Initial Implementation of New Backends
- **Tried**: Implemented `SevenZBackend`, `RarBackend`, and `IsoBackend` implementing the `ArchiveBackend` trait.
- **Outcome**: Code compiled, but extraction issues were reported immediately.

#### 2. Debugging Extraction Failures
- **Issue**: Users reported failures extracting `.7z`, `.rar`, and `.iso` files via the TUI.
- **Investigation**:
    - Added comprehensive debug logging (`debug_archive.log`).
    - Discovered that the TUI event handlers (`on_submit`, `batch_unzip`) explicitly filtered for specific extensions, ignoring the new formats.
- **Fix**: Updated `src/tui.rs` to include `7z`, `rar`, and `iso` in the allowed extensions list.

#### 3. Addressing Specific Format Issues
- **7z & ISO**: After fixing the TUI filter, these formats started working correctly for extraction.
- **Gz/Tgz**: Encountered issues where non-tar `.gz` files caused panics or errors.
    - **Fix**: Implemented a fallback in `TarGzBackend` to treat non-tar Gz files as raw compressed files, decompressing them to a single file instead of trying to untar them.
- **RAR**:
    - **Issue**: Extraction consistently failed with "Could not create file".
    - **Hypothesis**: `unrar` crate might be skipping directory entries or failing to create parent directories.
    - **Attempt 1**: Modified `RarBackend` to explicitly extract all entries, not just files. Failed.
    - **Attempt 2**: Investigated `unrar` documentation. The issue seemed deep within the crate's interaction with the filesystem or path handling on Windows.
    - **Decision**: Due to persistent failures and low priority compared to other features, **RAR support was disabled**. It was removed from the TUI filters, help text, and backend dispatch.

#### 4. TUI Enhancements
- **Batch Operations**: Implemented 'i' (Zip All) and 'o' (Unzip All) keybindings.
- **Progress Tracking**: Added a progress bar with file count (current/total) for batch extraction operations to improve user experience during long tasks.
- **Refactoring**: Extracted `batch_unzip` logic into a reusable function to support both selection-based and directory-wide batch operations.

#### 5. Test Suite Expansion
- **Objective**: Ensure stability and prevent regressions.
- **Action**: Created `tests/integration_tests.rs`.
- **Coverage**:
    - Round-trip tests (Create -> Extract -> Verify content) for `zip`, `tar`, `tar.gz`.
    - Extraction tests for provided sample files (`sample-1.gz`, `sample-3.tar`, `sample-5.7z`).
- **Outcome**: All tests passed, providing a baseline for future changes.

#### 6. 7z Creation Support
- **Objective**: Allow creating `.7z` archives.
- **Implementation**: Added `create_7z_archive` in `src/archive.rs` using `sevenz_rust2::compress_to_path`.
- **Verification**: Added `test_7z_round_trip` to the integration suite.
- **Outcome**: Successfully implemented and verified.

#### 7. CLI/TUI Parity
- **Objective**: Ensure CLI and TUI offer the same capabilities.
- **Verification**: Checked `src/main.rs` and `src/tui.rs`. Confirmed that all enabled formats (Zip, Tar, Gz, 7z, ISO-extract) are accessible via both interfaces.
- **Update**: Updated CLI `--help` text to explicitly list supported formats.

### Current State
- **Supported Formats**:
    - **Read/Write**: Zip, Tar, Gz, 7z.
    - **Read-Only**: ISO.
    - **Disabled**: RAR (due to extraction bugs).
- **Testing**: Comprehensive integration tests in place.
- **Documentation**: Updated to reflect current capabilities.

### Notes for Future
- **RAR Support**: If re-enabling RAR, investigate the `unrar` crate's `extract_to` behavior on Windows deeply. Consider using a different crate or calling the `unrar` executable directly if necessary.
- **ISO Creation**: Currently read-only. `xorriso` or similar tools might be needed for creation.
- **Performance & Threading**:
    - **Batch Extraction**: ✅ Threaded with progress bar.
    - **Single Extraction**: ❌ Blocking (main thread). Needs to be moved to background thread.
    - **Compression**: ❌ Blocking (main thread). Needs to be moved to background thread.

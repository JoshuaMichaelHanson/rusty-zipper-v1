use rusty_zipper_1::archive::{ArchiveBackend, get_backend};
use std::path::PathBuf;

#[test]
fn test_backend_instantiation() {
    let path = PathBuf::from("test.7z");
    let backend = get_backend(&path);
    assert!(backend.is_ok(), "Should create 7z backend");

    let path = PathBuf::from("test.rar");
    let backend = get_backend(&path);
    assert!(backend.is_ok(), "Should create rar backend");

    let path = PathBuf::from("test.iso");
    let backend = get_backend(&path);
    assert!(backend.is_ok(), "Should create iso backend");
}

#[test]
fn test_logging_trigger() {
    // This test tries to extract a non-existent file to trigger logging
    let path = PathBuf::from("non_existent.7z");
    if let Ok(mut backend) = get_backend(&path) {
        let dest = PathBuf::from("output");
        let _ = backend.extract(&dest, None);
    }

    // Check if log file exists (optional, just running it is enough to generate log)
    assert!(
        std::path::Path::new("debug_archive.log").exists(),
        "Log file should be created"
    );
}

use anyhow::Result;
use rusty_zipper_1::archive;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use tempfile::TempDir;

fn create_dummy_file(dir: &Path, name: &str, content: &str) -> Result<()> {
    let path = dir.join(name);
    let mut file = File::create(path)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}

#[test]
fn test_zip_round_trip() -> Result<()> {
    let temp_dir = TempDir::new()?;
    let root = temp_dir.path();
    let src_dir = root.join("src");
    fs::create_dir(&src_dir)?;
    create_dummy_file(&src_dir, "test.txt", "Hello Zip")?;

    let archive_path = root.join("output.zip");

    // Compress
    archive::create_archive(&src_dir, archive_path.to_str().unwrap(), "zip")?;
    assert!(archive_path.exists());

    // Extract
    archive::extract_archive(&archive_path, None)?;

    let extracted_file = archive_path
        .parent()
        .unwrap()
        .join("output")
        .join("src")
        .join("test.txt");
    assert!(extracted_file.exists());
    let content = fs::read_to_string(extracted_file)?;
    assert_eq!(content, "Hello Zip");

    Ok(())
}

#[test]
fn test_tar_round_trip() -> Result<()> {
    let temp_dir = TempDir::new()?;
    let root = temp_dir.path();
    let src_dir = root.join("src");
    fs::create_dir(&src_dir)?;
    create_dummy_file(&src_dir, "test.txt", "Hello Tar")?;

    let archive_path = root.join("output.tar");

    // Compress
    archive::create_archive(&src_dir, archive_path.to_str().unwrap(), "tar")?;
    assert!(archive_path.exists());

    // Extract
    archive::extract_archive(&archive_path, None)?;

    let extracted_file = archive_path
        .parent()
        .unwrap()
        .join("output")
        .join("src")
        .join("test.txt");
    assert!(extracted_file.exists());
    let content = fs::read_to_string(extracted_file)?;
    assert_eq!(content, "Hello Tar");

    Ok(())
}

#[test]
fn test_targz_round_trip() -> Result<()> {
    let temp_dir = TempDir::new()?;
    let root = temp_dir.path();
    let src_dir = root.join("src");
    fs::create_dir(&src_dir)?;
    create_dummy_file(&src_dir, "test.txt", "Hello TarGz")?;

    let archive_path = root.join("output.tar.gz");

    // Compress
    archive::create_archive(&src_dir, archive_path.to_str().unwrap(), "tar.gz")?;
    assert!(archive_path.exists());

    // Extract
    archive::extract_archive(&archive_path, None)?;

    let extracted_dir = archive_path.parent().unwrap().join("output.tar");
    let extracted_file = extracted_dir.join("src").join("test.txt");

    if !extracted_file.exists() {
        let alt_file = archive_path
            .parent()
            .unwrap()
            .join("output")
            .join("src")
            .join("test.txt");
        if alt_file.exists() {
            let content = fs::read_to_string(alt_file)?;
            assert_eq!(content, "Hello TarGz");
            return Ok(());
        }
    }

    assert!(
        extracted_file.exists(),
        "Extracted file not found at {:?}",
        extracted_file
    );
    let content = fs::read_to_string(extracted_file)?;
    assert_eq!(content, "Hello TarGz");

    Ok(())
}

#[test]
fn test_7z_round_trip() -> Result<()> {
    let temp_dir = TempDir::new()?;
    let root = temp_dir.path();
    let src_dir = root.join("src");
    fs::create_dir(&src_dir)?;
    create_dummy_file(&src_dir, "test.txt", "Hello 7z")?;

    let archive_path = root.join("output.7z");

    // Compress
    archive::create_archive(&src_dir, archive_path.to_str().unwrap(), "7z")?;
    assert!(archive_path.exists());

    // Extract
    archive::extract_archive(&archive_path, None)?;

    // 7z extraction uses the file stem as directory
    let extracted_dir = archive_path.parent().unwrap().join("output");
    let extracted_file = extracted_dir.join("src").join("test.txt");

    if !extracted_file.exists() {
        let alt_file = extracted_dir.join("test.txt");
        if alt_file.exists() {
            let content = fs::read_to_string(alt_file)?;
            assert_eq!(content, "Hello 7z");
            return Ok(());
        }
    }

    assert!(
        extracted_file.exists(),
        "Extracted file not found at {:?} or {:?}",
        extracted_file,
        extracted_dir.join("test.txt")
    );
    let content = fs::read_to_string(extracted_file)?;
    assert_eq!(content, "Hello 7z");

    Ok(())
}

#[test]
fn test_extract_sample_gz() -> Result<()> {
    let root = std::env::current_dir()?;
    let sample_path = root.join("test_zips").join("sample-1.gz");
    if !sample_path.exists() {
        println!("Skipping test_extract_sample_gz: file not found");
        return Ok(());
    }

    let temp_dir = TempDir::new()?;
    let dest_path = temp_dir.path().join("sample-1.gz");
    fs::copy(&sample_path, &dest_path)?;

    archive::extract_archive(&dest_path, None)?;

    let extracted_file = temp_dir.path().join("sample-1");
    assert!(extracted_file.exists());

    Ok(())
}

#[test]
fn test_extract_sample_tar() -> Result<()> {
    let root = std::env::current_dir()?;
    let sample_path = root.join("test_zips").join("sample-3.tar");
    if !sample_path.exists() {
        println!("Skipping test_extract_sample_tar: file not found");
        return Ok(());
    }

    let temp_dir = TempDir::new()?;
    let dest_path = temp_dir.path().join("sample-3.tar");
    fs::copy(&sample_path, &dest_path)?;

    archive::extract_archive(&dest_path, None)?;

    let extracted_dir = temp_dir.path().join("sample-3");
    assert!(extracted_dir.exists());
    assert!(extracted_dir.is_dir());

    Ok(())
}

#[test]
fn test_extract_sample_7z() -> Result<()> {
    let root = std::env::current_dir()?;
    let sample_path = root.join("test_zips").join("sample-5.7z");
    if !sample_path.exists() {
        println!("Skipping test_extract_sample_7z: file not found");
        return Ok(());
    }

    let temp_dir = TempDir::new()?;
    let dest_path = temp_dir.path().join("sample-5.7z");
    fs::copy(&sample_path, &dest_path)?;

    archive::extract_archive(&dest_path, None)?;

    let extracted_dir = temp_dir.path().join("sample-5");
    assert!(extracted_dir.exists());
    assert!(extracted_dir.is_dir());

    Ok(())
}

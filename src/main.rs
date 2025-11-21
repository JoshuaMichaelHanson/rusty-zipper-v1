use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};

mod tui;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Run in CLI mode
    #[arg(long, short)]
    cli: bool,

    /// Zip all files in the current directory
    #[arg(long, short)]
    zip: bool,

    /// Output format (zip, tar, tar.gz, tgz)
    #[arg(long, short, default_value = "zip")]
    format: String,

    /// Output filename
    #[arg(long, short)]
    output: Option<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.cli {
        run_cli(&args)
    } else {
        tui::run();
        Ok(())
    }
}

fn run_cli(args: &Args) -> Result<()> {
    let current_dir = std::env::current_dir().context("Failed to get current directory")?;
    println!("Working directory: {}", current_dir.display());

    if args.zip {
        let format = &args.format;
        let output_filename = args
            .output
            .clone()
            .unwrap_or_else(|| format!("rusty-zipped.{}", format));

        println!(
            "Zipping all files to {} (format: {})",
            output_filename, format
        );
        create_archive(&current_dir, &output_filename, format)?;
        println!("Successfully created archive: {}", output_filename);
    } else {
        // Unzip mode (default)
        println!("Scanning for archives to extract...");
        let archives = find_archives(&current_dir)?;

        if archives.is_empty() {
            println!("No archive files found in the current directory.");
            return Ok(());
        }

        println!("Found {} archive file(s).", archives.len());

        for path in archives {
            if let Err(e) = extract_archive(&path) {
                eprintln!("Failed to extract {}: {}", path.display(), e);
            } else {
                println!("Successfully extracted {}", path.display());
            }
        }
    }

    Ok(())
}

fn find_archives(dir: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut archives = Vec::new();
    for entry in fs::read_dir(dir).context("Failed to read directory")? {
        let entry = entry.context("Failed to read directory entry")?;
        let path = entry.path();
        if path.is_file() {
            if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
                match extension {
                    "zip" | "tar" | "gz" | "tgz" => archives.push(path),
                    _ => {}
                }
            }
        }
    }
    Ok(archives)
}

pub fn extract_archive(path: &Path) -> Result<()> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    match extension {
        "zip" => unzip_file(path),
        "tar" => untar_file(path),
        "gz" | "tgz" => untar_gz_file(path),
        _ => anyhow::bail!("Unsupported file extension: {}", extension),
    }
}

fn unzip_file(zip_path: &Path) -> Result<()> {
    let file = fs::File::open(zip_path).context("Failed to open zip file")?;
    let mut archive = zip::ZipArchive::new(file).context("Failed to read zip archive")?;

    let parent_dir = zip_path.parent().unwrap_or(Path::new("."));
    let stem = zip_path.file_stem().context("Invalid file name")?;
    let output_dir = parent_dir.join(stem);

    if !output_dir.exists() {
        fs::create_dir(&output_dir).context("Failed to create output directory")?;
    }

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .context("Failed to read file from archive")?;
        let outpath = match file.enclosed_name() {
            Some(path) => output_dir.join(path),
            None => continue,
        };

        if file.name().ends_with('/') {
            fs::create_dir_all(&outpath).context("Failed to create directory path")?;
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p).context("Failed to create parent directories")?;
                }
            }
            let mut outfile = fs::File::create(&outpath).context("Failed to create output file")?;
            std::io::copy(&mut file, &mut outfile).context("Failed to copy file contents")?;
        }
    }

    Ok(())
}

fn untar_file(path: &Path) -> Result<()> {
    let file = fs::File::open(path).context("Failed to open tar file")?;
    let mut archive = tar::Archive::new(file);

    let parent_dir = path.parent().unwrap_or(Path::new("."));
    let stem = path.file_stem().context("Invalid file name")?;
    let output_dir = parent_dir.join(stem);

    archive
        .unpack(&output_dir)
        .context("Failed to unpack tar archive")?;
    Ok(())
}

fn untar_gz_file(path: &Path) -> Result<()> {
    let file = fs::File::open(path).context("Failed to open tar.gz file")?;
    let tar = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(tar);

    let parent_dir = path.parent().unwrap_or(Path::new("."));
    // Handle .tar.gz double extension or just .tgz
    let stem = if path.extension().and_then(|s| s.to_str()) == Some("gz") {
        Path::new(path.file_stem().unwrap()).file_stem().unwrap()
    } else {
        path.file_stem().unwrap()
    };
    let output_dir = parent_dir.join(stem);

    archive
        .unpack(&output_dir)
        .context("Failed to unpack tar.gz archive")?;
    Ok(())
}

pub fn zip_directory(dir: &Path, zip_filename: &str) -> Result<()> {
    let zip_file = fs::File::create(zip_filename).context("Failed to create zip file")?;
    let mut zip = zip::ZipWriter::new(zip_file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .unix_permissions(0o755);

    let mut buffer = Vec::new();
    let prefix = dir.parent().unwrap_or(Path::new("."));

    let walker = walkdir::WalkDir::new(dir);
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        let name = path.strip_prefix(prefix)?;
        let path_as_string = name.to_string_lossy().into_owned();

        if path.is_file() {
            zip.start_file(path_as_string, options)?;
            let mut f = fs::File::open(path)?;
            use std::io::Read;
            f.read_to_end(&mut buffer)?;
            use std::io::Write;
            zip.write_all(&buffer)?;
            buffer.clear();
        } else if !name.as_os_str().is_empty() {
            zip.add_directory(path_as_string, options)?;
        }
    }
    zip.finish()?;
    Ok(())
}

fn create_archive(dir: &Path, output_filename: &str, format: &str) -> Result<()> {
    match format {
        "zip" => zip_directory(dir, output_filename),
        "tar" => tar_directory(dir, output_filename),
        "tar.gz" | "tgz" => tar_gz_directory(dir, output_filename),
        _ => anyhow::bail!("Unsupported format: {}", format),
    }
}

fn tar_directory(dir: &Path, output_filename: &str) -> Result<()> {
    let file = fs::File::create(output_filename).context("Failed to create tar file")?;
    let mut builder = tar::Builder::new(file);

    let prefix = dir.parent().unwrap_or(Path::new("."));

    // We want to add files relative to the current directory, but excluding the output file itself if it's in the dir
    let output_path = dir.join(output_filename);

    let walker = walkdir::WalkDir::new(dir);
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path == output_path {
            continue;
        } // Skip the output file itself

        let name = path.strip_prefix(prefix)?;

        if path.is_file() {
            let mut f = fs::File::open(path)?;
            builder.append_file(name, &mut f)?;
        } else if path.is_dir() {
            builder.append_dir(name, path)?;
        }
    }
    builder.finish()?;
    Ok(())
}

fn tar_gz_directory(dir: &Path, output_filename: &str) -> Result<()> {
    let file = fs::File::create(output_filename).context("Failed to create tar.gz file")?;
    let enc = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut builder = tar::Builder::new(enc);

    let prefix = dir.parent().unwrap_or(Path::new("."));
    let output_path = dir.join(output_filename);

    let walker = walkdir::WalkDir::new(dir);
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path == output_path {
            continue;
        }

        let name = path.strip_prefix(prefix)?;

        if path.is_file() {
            let mut f = fs::File::open(path)?;
            builder.append_file(name, &mut f)?;
        } else if path.is_dir() {
            builder.append_dir(name, path)?;
        }
    }
    builder.finish()?;
    Ok(())
}

pub fn create_archive_from_paths(
    base_dir: &Path,
    paths: &[PathBuf],
    output_filename: &str,
    format: &str,
) -> Result<()> {
    match format {
        "zip" => zip_paths(base_dir, paths, output_filename),
        "tar" => tar_paths(base_dir, paths, output_filename),
        "tar.gz" | "tgz" => tar_gz_paths(base_dir, paths, output_filename),
        _ => anyhow::bail!("Unsupported format: {}", format),
    }
}

fn zip_paths(base_dir: &Path, paths: &[PathBuf], output_filename: &str) -> Result<()> {
    let zip_file = fs::File::create(output_filename).context("Failed to create zip file")?;
    let mut zip = zip::ZipWriter::new(zip_file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .unix_permissions(0o755);

    let mut buffer = Vec::new();

    for path in paths {
        let walker = walkdir::WalkDir::new(path);
        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            let entry_path = entry.path();
            if let Ok(name) = entry_path.strip_prefix(base_dir) {
                let path_as_string = name.to_string_lossy().into_owned();

                if entry_path.is_file() {
                    zip.start_file(path_as_string, options)?;
                    let mut f = fs::File::open(entry_path)?;
                    use std::io::Read;
                    f.read_to_end(&mut buffer)?;
                    use std::io::Write;
                    zip.write_all(&buffer)?;
                    buffer.clear();
                } else if !name.as_os_str().is_empty() {
                    zip.add_directory(path_as_string, options)?;
                }
            }
        }
    }
    zip.finish()?;
    Ok(())
}

fn tar_paths(base_dir: &Path, paths: &[PathBuf], output_filename: &str) -> Result<()> {
    let file = fs::File::create(output_filename).context("Failed to create tar file")?;
    let mut builder = tar::Builder::new(file);

    for path in paths {
        let walker = walkdir::WalkDir::new(path);
        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            let entry_path = entry.path();
            if let Ok(name) = entry_path.strip_prefix(base_dir) {
                if entry_path.is_file() {
                    let mut f = fs::File::open(entry_path)?;
                    builder.append_file(name, &mut f)?;
                } else if entry_path.is_dir() {
                    builder.append_dir(name, entry_path)?;
                }
            }
        }
    }
    builder.finish()?;
    Ok(())
}

fn tar_gz_paths(base_dir: &Path, paths: &[PathBuf], output_filename: &str) -> Result<()> {
    let file = fs::File::create(output_filename).context("Failed to create tar.gz file")?;
    let enc = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut builder = tar::Builder::new(enc);

    for path in paths {
        let walker = walkdir::WalkDir::new(path);
        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            let entry_path = entry.path();
            if let Ok(name) = entry_path.strip_prefix(base_dir) {
                if entry_path.is_file() {
                    let mut f = fs::File::open(entry_path)?;
                    builder.append_file(name, &mut f)?;
                } else if entry_path.is_dir() {
                    builder.append_dir(name, entry_path)?;
                }
            }
        }
    }
    builder.finish()?;
    Ok(())
}

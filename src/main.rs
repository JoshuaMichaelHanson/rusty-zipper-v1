use anyhow::{Context, Result};
use clap::Parser;
use std::fs;
use std::path::Path;

mod tui;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Run in CLI mode (unzip all in current dir)
    #[arg(long, short)]
    cli: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.cli {
        run_cli()
    } else {
        tui::run();
        Ok(())
    }
}

fn run_cli() -> Result<()> {
    let current_dir = std::env::current_dir().context("Failed to get current directory")?;
    println!("Scanning directory: {}", current_dir.display());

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
        let mut file = archive.by_index(i).context("Failed to read file from archive")?;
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
    
    archive.unpack(&output_dir).context("Failed to unpack tar archive")?;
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

    archive.unpack(&output_dir).context("Failed to unpack tar.gz archive")?;
    Ok(())
}

pub fn zip_directory(dir: &Path, zip_filename: &str) -> Result<()> {
    let zip_file = fs::File::create(zip_filename).context("Failed to create zip file")?;
    let mut zip = zip::ZipWriter::new(zip_file);
    let options = zip::write::FileOptions::default()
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

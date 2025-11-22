use anyhow::{Context, Result, anyhow};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

pub fn log_debug(msg: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("debug_archive.log")
    {
        let _ = writeln!(file, "{}", msg);
    }
}

pub trait ArchiveBackend {
    fn extract(&mut self, dest: &Path, password: Option<&str>) -> Result<()>;
    fn list(&mut self) -> Result<Vec<String>>;
}

pub struct ZipBackend {
    file_path: PathBuf,
}

impl ZipBackend {
    pub fn new(path: &Path) -> Self {
        Self {
            file_path: path.to_path_buf(),
        }
    }
}

impl ArchiveBackend for ZipBackend {
    fn extract(&mut self, dest: &Path, password: Option<&str>) -> Result<()> {
        let file = File::open(&self.file_path)?;
        let mut archive = ZipArchive::new(file)?;

        for i in 0..archive.len() {
            let mut file = if let Some(pwd) = password {
                archive.by_index_decrypt(i, pwd.as_bytes())?
            } else {
                archive.by_index(i)?
            };

            let outpath = match file.enclosed_name() {
                Some(path) => dest.join(path),
                None => continue,
            };

            if file.name().ends_with('/') {
                fs::create_dir_all(&outpath)?;
            } else {
                if let Some(p) = outpath.parent() {
                    if !p.exists() {
                        fs::create_dir_all(p)?;
                    }
                }
                let mut outfile = File::create(&outpath)?;
                std::io::copy(&mut file, &mut outfile)?;
            }
        }
        Ok(())
    }

    fn list(&mut self) -> Result<Vec<String>> {
        let file = File::open(&self.file_path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut names = Vec::new();
        for i in 0..archive.len() {
            let file = archive.by_index(i)?;
            names.push(file.name().to_string());
        }
        Ok(names)
    }
}

pub struct SevenZBackend {
    file_path: PathBuf,
}

impl SevenZBackend {
    pub fn new(path: &Path) -> Self {
        Self {
            file_path: path.to_path_buf(),
        }
    }
}

impl ArchiveBackend for SevenZBackend {
    fn extract(&mut self, dest: &Path, password: Option<&str>) -> Result<()> {
        log_debug(&format!(
            "SevenZBackend::extract: {:?} -> {:?}",
            self.file_path, dest
        ));
        let res = if let Some(pwd) = password {
            sevenz_rust2::decompress_file_with_password(&self.file_path, dest, pwd.into())
                .map_err(|e| anyhow!(e))
        } else {
            sevenz_rust2::decompress_file(&self.file_path, dest).map_err(|e| anyhow!(e))
        };
        if let Err(ref e) = res {
            log_debug(&format!("SevenZBackend error: {:?}", e));
        }
        res
    }

    fn list(&mut self) -> Result<Vec<String>> {
        Ok(vec![])
    }
}

pub struct RarBackend {
    file_path: PathBuf,
}

impl RarBackend {
    pub fn new(path: &Path) -> Self {
        Self {
            file_path: path.to_path_buf(),
        }
    }
}

impl ArchiveBackend for RarBackend {
    fn extract(&mut self, dest: &Path, _password: Option<&str>) -> Result<()> {
        log_debug(&format!(
            "RarBackend::extract: {:?} -> {:?}",
            self.file_path, dest
        ));
        let path_str = self.file_path.to_string_lossy().to_string();
        let archive = unrar::Archive::new(path_str.as_str());
        let mut open_archive = match archive.open_for_processing() {
            Ok(a) => a,
            Err(e) => {
                log_debug(&format!("RarBackend open error: {:?}", e));
                return Err(anyhow!(e));
            }
        };

        while let Some(header) = open_archive.read_header()? {
            open_archive = header.extract_to(dest)?;
        }
        Ok(())
    }

    fn list(&mut self) -> Result<Vec<String>> {
        let mut names = Vec::new();
        let path_str = self.file_path.to_string_lossy().to_string();
        for entry in unrar::Archive::new(path_str.as_str()).open_for_listing()? {
            let entry = entry?;
            names.push(entry.filename.to_string_lossy().to_string());
        }
        Ok(names)
    }
}

pub struct IsoBackend {
    file_path: PathBuf,
}

impl IsoBackend {
    pub fn new(path: &Path) -> Self {
        Self {
            file_path: path.to_path_buf(),
        }
    }
}

impl ArchiveBackend for IsoBackend {
    fn extract(&mut self, dest: &Path, _password: Option<&str>) -> Result<()> {
        let file = File::open(&self.file_path)?;
        let fs = iso9660::ISO9660::new(file).map_err(|e| anyhow!(e))?;

        // Recursive extraction helper
        fn extract_dir<T: iso9660::ISO9660Reader>(
            dir: iso9660::ISODirectory<T>,
            dest: &Path,
        ) -> Result<()> {
            if !dest.exists() {
                fs::create_dir_all(dest)?;
            }

            for entry in dir.contents() {
                let entry = entry.map_err(|e| anyhow!(e))?;
                match entry {
                    iso9660::DirectoryEntry::File(f) => {
                        let mut name = f.identifier.clone();
                        // Strip version number (e.g. ";1")
                        if let Some(idx) = name.rfind(';') {
                            name.truncate(idx);
                        }
                        let outpath = dest.join(name);
                        let mut reader = f.read();
                        let mut outfile = File::create(&outpath)?;
                        std::io::copy(&mut reader, &mut outfile)?;
                    }
                    iso9660::DirectoryEntry::Directory(d) => {
                        let mut name = d.identifier.clone();
                        if let Some(idx) = name.rfind(';') {
                            name.truncate(idx);
                        }
                        // Skip . and ..
                        if name == "." || name == ".." {
                            continue;
                        }
                        let outpath = dest.join(name);
                        extract_dir(d, &outpath)?;
                    }
                }
            }
            Ok(())
        }

        let res = extract_dir(fs.root, dest);
        if let Err(ref e) = res {
            log_debug(&format!("IsoBackend error: {:?}", e));
        }
        res
    }

    fn list(&mut self) -> Result<Vec<String>> {
        Ok(vec![])
    }
}

pub struct TarBackend {
    file_path: PathBuf,
}

impl TarBackend {
    pub fn new(path: &Path) -> Self {
        Self {
            file_path: path.to_path_buf(),
        }
    }
}

impl ArchiveBackend for TarBackend {
    fn extract(&mut self, dest: &Path, _password: Option<&str>) -> Result<()> {
        let file = File::open(&self.file_path)?;
        let mut archive = tar::Archive::new(file);
        archive.unpack(dest).map_err(|e| anyhow!(e))
    }

    fn list(&mut self) -> Result<Vec<String>> {
        let file = File::open(&self.file_path)?;
        let mut archive = tar::Archive::new(file);
        let mut names = Vec::new();
        for entry in archive.entries()? {
            let entry = entry?;
            if let Ok(path) = entry.path() {
                names.push(path.to_string_lossy().to_string());
            }
        }
        Ok(names)
    }
}

pub struct TarGzBackend {
    file_path: PathBuf,
}

impl TarGzBackend {
    pub fn new(path: &Path) -> Self {
        Self {
            file_path: path.to_path_buf(),
        }
    }
}

impl ArchiveBackend for TarGzBackend {
    fn extract(&mut self, dest: &Path, _password: Option<&str>) -> Result<()> {
        let file = File::open(&self.file_path)?;
        let tar = flate2::read::GzDecoder::new(file);
        let mut archive = tar::Archive::new(tar);

        // Try to unpack as tar first
        if let Err(_) = archive.unpack(dest) {
            // If tar unpacking fails, it might be a raw gz file (not tar.gz)
            // Re-open file for raw decompression
            let file = File::open(&self.file_path)?;
            let mut decoder = flate2::read::GzDecoder::new(file);

            // Determine output filename (strip .gz)
            let file_stem = self
                .file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow!("Invalid filename"))?;

            // If file_stem ends with .tar, we already tried and failed, so it's likely corrupted or weird.
            // But if it's just "file.gz", we extract to "file".

            let out_path = dest.join(file_stem);
            if let Some(p) = out_path.parent() {
                fs::create_dir_all(p)?;
            }

            let mut out_file = File::create(&out_path)?;
            std::io::copy(&mut decoder, &mut out_file)?;
        }
        Ok(())
    }

    fn list(&mut self) -> Result<Vec<String>> {
        let file = File::open(&self.file_path)?;
        let tar = flate2::read::GzDecoder::new(file);
        let mut archive = tar::Archive::new(tar);
        let mut names = Vec::new();
        for entry in archive.entries()? {
            let entry = entry?;
            if let Ok(path) = entry.path() {
                names.push(path.to_string_lossy().to_string());
            }
        }
        Ok(names)
    }
}

pub fn get_backend(path: &Path) -> Result<Box<dyn ArchiveBackend>> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "zip" => Ok(Box::new(ZipBackend::new(path))),
        "7z" => Ok(Box::new(SevenZBackend::new(path))),
        // "rar" => Ok(Box::new(RarBackend::new(path))),
        "iso" => Ok(Box::new(IsoBackend::new(path))),
        "tar" => Ok(Box::new(TarBackend::new(path))),
        "gz" | "tgz" => Ok(Box::new(TarGzBackend::new(path))),
        _ => Err(anyhow!("Unsupported archive format: {}", ext)),
    }
}

pub fn find_archives(dir: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut archives = Vec::new();
    for entry in fs::read_dir(dir).context("Failed to read directory")? {
        let entry = entry.context("Failed to read directory entry")?;
        let path = entry.path();
        if path.is_file() {
            if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
                match extension {
                    "zip" | "tar" | "gz" | "tgz" | "7z" | "iso" => archives.push(path),
                    _ => {}
                }
            }
        }
    }
    Ok(archives)
}

pub fn extract_archive(path: &Path, password: Option<&str>) -> Result<()> {
    let parent_dir = path.parent().unwrap_or(Path::new("."));
    let stem = path.file_stem().context("Invalid file name")?;
    let output_dir = parent_dir.join(stem);

    if !output_dir.exists() {
        fs::create_dir(&output_dir).context("Failed to create output directory")?;
    }

    // Try to use the generic backend
    if let Ok(mut backend) = get_backend(path) {
        backend.extract(&output_dir, password)
    } else {
        anyhow::bail!(
            "Unsupported file extension or backend error for: {}",
            path.display()
        )
    }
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

pub fn create_archive(dir: &Path, output_filename: &str, format: &str) -> Result<()> {
    match format {
        "zip" => zip_directory(dir, output_filename),
        "tar" => tar_directory(dir, output_filename),
        "tar.gz" | "tgz" => tar_gz_directory(dir, output_filename),
        "7z" => create_7z_archive(dir, output_filename),
        _ => anyhow::bail!("Unsupported format: {}", format),
    }
}

fn create_7z_archive(dir: &Path, output_filename: &str) -> Result<()> {
    sevenz_rust2::compress_to_path(dir, output_filename).map_err(|e| anyhow!(e))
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

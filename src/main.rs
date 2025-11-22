use anyhow::{Context, Result};
use clap::Parser;
use rusty_zipper_1::archive;
use rusty_zipper_1::tui;

#[derive(Parser, Debug)]
#[command(author, version, about = "A TUI and CLI file archiver. Supports Zip, Tar, Gz, 7z, ISO (extract only).", long_about = None)]
struct Args {
    /// Run in CLI mode
    #[arg(long, short)]
    cli: bool,

    /// Zip all files in the current directory
    #[arg(long, short)]
    zip: bool,

    /// Output format (zip, tar, tar.gz, tgz, 7z)
    #[arg(long, short, default_value = "zip")]
    format: String,

    /// Output filename
    #[arg(long, short)]
    output: Option<String>,

    /// Password for encryption/decryption
    #[arg(long, short)]
    password: Option<String>,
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
        archive::create_archive(&current_dir, &output_filename, format)?;
        println!("Successfully created archive: {}", output_filename);
    } else {
        // Unzip mode (default)
        println!("Scanning for archives to extract...");
        let archives = archive::find_archives(&current_dir)?;

        if archives.is_empty() {
            println!("No archive files found in the current directory.");
            return Ok(());
        }

        println!("Found {} archive file(s).", archives.len());

        for path in archives {
            if let Err(e) = archive::extract_archive(&path, args.password.as_deref()) {
                eprintln!("Failed to extract {}: {}", path.display(), e);
            } else {
                println!("Successfully extracted {}", path.display());
            }
        }
    }

    Ok(())
}

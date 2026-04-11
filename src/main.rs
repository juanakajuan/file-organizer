use clap::Parser;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "file-organizer",
    about = "Organizes files in a target directory"
)]
struct Cli {
    #[arg(default_value_os_t = default_downloads_directory())]
    target_directory: PathBuf,
}

fn default_downloads_directory() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn read_all_files(directory: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            continue;
        }

        files.push(path.display().to_string());

        if let Some(file_name) = path.file_name() {
            println!("{}", file_name.to_string_lossy());
        }
    }

    Ok(files)
}

fn create_category_directories(directory: &Path) -> io::Result<()> {
    let categories = ["Pictures", "Documents", "Videos", "Music"];

    for category in categories {
        fs::create_dir_all(directory.join(category))?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();
    let directory = Path::new(&cli.target_directory);

    read_all_files(directory)?;
    create_category_directories(directory)?;

    Ok(())
}

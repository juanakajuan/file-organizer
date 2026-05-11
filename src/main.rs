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

fn read_all_files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            continue;
        }

        let category = category_for_file(&path);

        if let Some(file_name) = path.file_name() {
            println!("{} -> {}", file_name.to_string_lossy(), category);
        }

        files.push(path);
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

fn category_for_file(path: &Path) -> &'static str {
    let file_extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_lowercase());

    match file_extension.as_deref() {
        Some("jpg") | Some("jpeg") | Some("png") => "Pictures",
        Some("pdf") | Some("docx") | Some("txt") => "Documents",
        Some("mp4") | Some("mov") => "Videos",
        Some("mp3") | Some("wav") => "Music",
        _ => "Other",
    }
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();
    let directory = Path::new(&cli.target_directory);

    read_all_files(directory)?;
    create_category_directories(directory)?;

    Ok(())
}

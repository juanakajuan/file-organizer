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

fn category_for_file(path: &Path) -> &'static str {
    let file_extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_lowercase());

    match file_extension.as_deref() {
        Some("jpg") | Some("jpeg") | Some("png") => "Pictures",
        Some("pdf") | Some("docx") | Some("txt") | Some("json") => "Documents",
        Some("mp4") | Some("mov") => "Videos",
        Some("mp3") | Some("wav") => "Music",
        _ => "Other",
    }
}

fn destination_directory_for_category(category: &str) -> Option<PathBuf> {
    match category {
        "Pictures" => dirs::picture_dir(),
        "Documents" => dirs::document_dir(),
        "Videos" => dirs::video_dir(),
        "Music" => dirs::audio_dir(),
        _ => None,
    }
}

fn organize_files(directory: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            continue;
        }

        let category = category_for_file(&path);

        if category == "Other" {
            continue;
        }

        let Some(file_name) = path.file_name() else {
            continue;
        };

        let Some(destination_directory) = destination_directory_for_category(category) else {
            continue;
        };

        fs::create_dir_all(&destination_directory)?;

        let destination = destination_directory.join(file_name);

        fs::rename(&path, destination)?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();
    let directory = Path::new(&cli.target_directory);

    organize_files(directory)?;

    Ok(())
}

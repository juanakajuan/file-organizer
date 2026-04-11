use clap::Parser;
use std::fs;
use std::io;
use std::iter::Skip;
use std::path::Path;

#[derive(Parser)]
#[command(
    name = "file-organizer",
    about = "Organizes files in a target directory"
)]
struct Cli {
    #[arg(default_value = "/home/juanix/Downloads")]
    target_directory: String,
}

fn read_all_files(directory: &Path) -> io::Result<Vec<String>> {
    let files = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            continue;
        }

        println!("{}", path.display());
    }

    Ok(files)
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();
    let directory = Path::new(&cli.target_directory);
    read_all_files(directory)?;

    Ok(())
}

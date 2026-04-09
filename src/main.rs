use clap::Parser;

#[derive(Parser)]
#[command(
    name = "file-organizer",
    about = "Organizes files in a target directory"
)]
struct Cli {
    #[arg(default_value = "~Downloads")]
    target_directory: String,
}

fn main() {
    let cli = Cli::parse();
    println!("Target directory: {}", cli.target_directory);
}

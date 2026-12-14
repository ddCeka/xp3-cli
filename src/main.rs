mod io_utils;
mod pack;
mod unpack;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "xp3", about = "A cli tool to pack and unpack XP3 archives")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Pack a directory into an XP3 archive
    Pack(pack::PackArgs),
    /// Unpack an XP3 archive into a directory
    Unpack(unpack::UnpackArgs),
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Pack(args) => pack::run(args),
        Commands::Unpack(args) => unpack::run(args),
    };

    if let Err(err) = result {
        eprintln!("Error: {err:?}");
        std::process::exit(1);
    }
}

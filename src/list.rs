use std::{fs::File, io::BufReader, path::PathBuf};

use anyhow::Context;
use clap::Args;
use xp3::read::XP3Archive;

use crate::io_utils::{SyncIo, oneshot_async};

#[derive(Args)]
pub struct ListArgs {
    /// Input XP3 archive path
    input_xp3: PathBuf,
}

pub fn run(args: ListArgs) -> anyhow::Result<()> {
    let input_xp3 = File::open(&args.input_xp3)
        .with_context(|| format!("cannot open {} for read", args.input_xp3.display()))?;
    let archive = oneshot_async(XP3Archive::open(SyncIo(BufReader::new(input_xp3))))
        .context("invalid input file")?;

    let entries = archive.entries();
    for entry in entries {
        println!("{}", entry.name);
    }
    println!("\nTotal files: {}", entries.len());

    Ok(())
}

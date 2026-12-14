use std::{
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::PathBuf,
};

use anyhow::Context;
use clap::Args;
use xp3::read::XP3Archive;

use crate::io_utils::{SyncIo, copy, oneshot_async};

#[derive(Args)]
pub struct UnpackArgs {
    /// Input XP3 archive path
    input_xp3: PathBuf,
    /// Output path for archive files (defaults to current directory)
    out_dir: Option<PathBuf>,
}

pub fn run(args: UnpackArgs) -> anyhow::Result<()> {
    let out_dir = args.out_dir.unwrap_or_else(|| PathBuf::from("."));

    let input_xp3 = File::open(&args.input_xp3)
        .with_context(|| format!("cannot open {} for read", args.input_xp3.display()))?;
    let mut archive = oneshot_async(XP3Archive::open(SyncIo(BufReader::new(input_xp3))))
        .context("invalid input file")?;

    for i in 0..archive.entries().len() {
        let entry = &archive.entries()[i];
        println!("Extracting: {}", entry.name);

        if entry.name.len() > 260 {
            println!("Skipping {} . File name is too long.", entry.name);
            continue;
        }

        let mut path = out_dir.clone();
        for comps in entry.name.split('\\') {
            if comps.is_empty() {
                continue;
            }
            path.push(comps);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }

        let mut stream =
            SyncIo(BufWriter::new(File::create(&path).with_context(|| {
                format!("failed to create output file: {}", path.display())
            })?));

        let mut file = oneshot_async(archive.by_index(i))
            .unwrap()
            .context("failed to open file")?;
        oneshot_async(copy(&mut file, &mut stream)).context("failed to unpack file")?;
    }

    Ok(())
}

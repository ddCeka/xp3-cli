use std::{
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::{Component, Path, PathBuf},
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
        let entry_name = archive.entries()[i].name.clone();

        if entry_name.len() > 260 {
            println!("Skipping {}. File name is too long.", entry_name);
            continue;
        }

        let Some(safe_rel_path) = sanitize_entry_path(&entry_name) else {
            eprintln!(
                "Skipping unsafe path (path traversal detected): {}",
                entry_name
            );
            continue;
        };

        let path = out_dir.join(safe_rel_path);
        println!("Extracting: {}", path.display());

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create directory: {}", parent.display()))?;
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

fn sanitize_entry_path(raw_name: &str) -> Option<PathBuf> {
    let normalized = raw_name.replace('\\', "/");
    let mut clean_path = PathBuf::new();

    for component in Path::new(&normalized).components() {
        match component {
            Component::Normal(part) => clean_path.push(part),
            Component::CurDir | Component::RootDir => continue,
            Component::ParentDir | Component::Prefix(_) => return None,
        }
    }

    if clean_path.as_os_str().is_empty() {
        None
    } else {
        Some(clean_path)
    }
}

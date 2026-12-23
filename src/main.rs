mod cli;
mod hasher;
use clap::Parser;
use cli::Cli;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use walkdir::WalkDir;

fn main() {
    let args = Cli::parse();
    let mut files: Vec<PathBuf> = Vec::new();
    let start_time = Instant::now();
    let copied_count = AtomicUsize::new(0);
    let skipped_count = AtomicUsize::new(0);
    for entry in WalkDir::new(&args.source) {
        let Ok(entry) = entry else {
            eprintln!("An error appear");
            continue;
        };
        if !entry.file_type().is_file() {
            continue;
        }
        files.push(entry.path().to_path_buf());
    }

    files.par_iter().for_each(|_file_path| {
        let Ok(rel_path) = _file_path.strip_prefix(&args.source) else {
            return;
        };

        let dest_path = args.destination.join(rel_path);

        let Some(parent_dir) = dest_path.parent() else {
            return;
        };
        if dest_path.exists() {
            match scr_hash_equals_dest_path(_file_path, &dest_path) {
                Ok(true) => {
                    println!("file doesn't change, {:?} skipped", dest_path);
                    skipped_count.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                Ok(false) => {}
                Err(e) => {
                    eprintln!("fail to create file {:?}: {}", parent_dir, e);
                    return;
                }
            }
        }
        if let Err(e) = std::fs::create_dir_all(parent_dir) {
            eprintln!("fail to create file {:?}: {}", parent_dir, e);
            return;
        }
        if let Err(e) = std::fs::copy(_file_path, &dest_path) {
            eprint!("fail to copy file {:?}: {}", _file_path, e);
        } else {
            copied_count.fetch_add(1, Ordering::Relaxed);
        }
    });
    let duration = start_time.elapsed();
    println!(
        "\nComplete ! Updated {} file，skipped {} file, total time {:.2?}",
        copied_count.load(Ordering::Relaxed),
        skipped_count.load(Ordering::Relaxed),
        duration
    );
}

fn scr_hash_equals_dest_path(entry: &Path, dest: &Path) -> anyhow::Result<bool> {
    let entry_hash = hasher::calculate_hash(entry)?;
    let dest_hash = hasher::calculate_hash(dest)?;

    Ok(entry_hash == dest_hash)
}

mod cli;
mod hasher;
use clap::Parser;
use cli::Cli;
use walkdir::WalkDir;
use std::path::Path;

fn main() {
    let args = Cli::parse();
    for entry in WalkDir::new(&args.source) {
        let Ok(entry) = entry else {
            println!("An error appear");
            continue;
        };

        if !entry.file_type().is_file() {
            continue;
        }

        let Ok(rel_path) = entry.path().strip_prefix(&args.source) else {
            continue;
        };

        let dest_path = args.destination.join(rel_path);

        let Some(parent_dir) = dest_path.parent() else {
            continue;
        };

        println!("Hash: {:?}", hasher::calculate_hash(Path::new("./test_src/hello.txt")));
        if dest_path.exists() && scr_hash_equals_dest_path(entry.path(), &dest_path){
            println!("file doesn't change, {:?} skipped", dest_path);
            continue;
        }
        std::fs::create_dir_all(parent_dir).expect("create file fail");
        std::fs::copy(entry.path(), &dest_path).expect("copy file fail");
    }
}

fn scr_hash_equals_dest_path(entry: &Path, dest: &Path) -> bool{
    let entry_hash = hasher::calculate_hash(entry).expect("An error appear");
    let dest_hash = hasher::calculate_hash(dest).expect("An error appear");
    entry_hash == dest_hash
}

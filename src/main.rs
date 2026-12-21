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
            error_appear();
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
        std::fs::create_dir_all(parent_dir).expect("create file fail");
        std::fs::copy(entry.path(), &dest_path).expect("copy file fail");
    }
}

fn error_appear() {
    println!("An error appear");
}

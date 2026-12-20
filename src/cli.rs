use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
pub struct Cli {
    pub source: PathBuf,
    pub destination: PathBuf
}
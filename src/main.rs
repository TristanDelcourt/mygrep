use clap::Parser;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;
use walkdir::WalkDir;

/// Simple grep implementation in Rust
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path(s) of the file(s) to search in
    #[arg(short, long)]
    path: String,

    /// Pattern to look for
    #[arg(short, long)]
    search_term: String,

    /// Ignore case
    #[arg(short, long, default_value_t = false)]
    ignore_case: bool,
}

fn search_in_file(
    path: &std::path::Path,
    search_term: &str,
    ignore_case: bool,
) -> std::io::Result<()> {
    let f = File::open(&path)?;
    let reader = BufReader::new(f);
    let pattern = if ignore_case {
        search_term.to_lowercase()
    } else {
        search_term.to_string()
    };
    let file_name = path.file_name().and_then(|f| f.to_str()).unwrap_or("???");

    let lines = reader.lines();
    for (i, line) in lines.into_iter().enumerate() {
        let l = if ignore_case {
            line?.to_lowercase()
        } else {
            line?
        };
        if l.contains(&pattern) {
            println!("{file_name}:{}: {l}", i + 1);
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    for f in WalkDir::new(&args.path) {
        let path = f?.into_path();
        if path.is_file() {
            search_in_file(&path, &args.search_term, args.ignore_case)?;
        }
    }
    Ok(())
}

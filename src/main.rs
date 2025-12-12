use clap::Parser;
use rayon::prelude::*;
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

    /// Verbose debug
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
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
        let preserved_line = line?;
        let matches = if ignore_case {
            preserved_line.to_lowercase().find(&pattern)
        } else {
            preserved_line.find(&pattern)
        };
        if let Some(size) = matches {
            let (before, rest) = preserved_line.split_at(size);
            let (matched, after) = rest.split_at(pattern.len());

            println!(
                "\x1b[90m{file_name}:{}\x1b[0m: {before}\x1b[31m{matched}\x1b[0m{after}",
                i + 1
            );
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let mut file_paths = Vec::new();
    let args = Args::parse();
    for f in WalkDir::new(&args.path) {
        let path = f?.into_path();
        if path.is_file() {
            file_paths.push(path);
        }
    }
    file_paths.par_iter().for_each(|f| {
        search_in_file(&f, &args.search_term, args.ignore_case).unwrap_or_else(|e| {
            if args.verbose {
                eprintln!("Error searching file {:?}: {e}", f)
            }
        })
    });
    Ok(())
}

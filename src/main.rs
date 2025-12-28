use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "syncer")]
struct Args {
    source: PathBuf,
    destination: PathBuf,
}

fn main() {
    let args = Args::parse();

    let files = collect_files(&args.source, &args.destination);

    if files.is_empty() {
        println!("Nothing to sync");
        return;
    }

    println!("Files to copy:");
    for (s, _) in &files {
        println!("{}", s.strip_prefix(&args.source).unwrap().display());
    }

    if !confirm() {
        println!("Cancelled");
        return;
    }

    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(
        ProgressStyle::with_template(
            "[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}",
        )
        .unwrap(),
    );

    files.par_iter().for_each(|(src, dst)| {
        if let Some(parent) = dst.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let _ = fs::copy(src, dst);
        pb.inc(1);
    });

    pb.finish_with_message("Done");
}

fn collect_files(src: &Path, dst: &Path) -> Vec<(PathBuf, PathBuf)> {
    let mut result = Vec::new();

    for entry in WalkDir::new(src).into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file() {
            let rel = entry.path().strip_prefix(src).unwrap();
            let dst_path = dst.join(rel);

            let src_meta = fs::metadata(entry.path()).unwrap();
            let copy = match fs::metadata(&dst_path) {
                Ok(dst_meta) => {
                    src_meta.len() != dst_meta.len()
                        || src_meta.modified().unwrap() != dst_meta.modified().unwrap()
                }
                Err(_) => true,
            };

            if copy {
                result.push((entry.path().to_path_buf(), dst_path));
            }
        }
    }

    result
}

fn confirm() -> bool {
    use std::io::{self, Write};

    print!("Proceed? (y/N): ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().eq_ignore_ascii_case("y")
}
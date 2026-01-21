use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::collections::HashMap;
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "syncer")]
struct Args {
    source: String,
    destination: String,
    #[arg(long)]
    device: Option<String>,
}

struct AdbFile {
    name: String,
    size: u64,
    mtime: u64,
}

fn main() {
    let args = Args::parse();

    let source_is_adb = args.source.starts_with("adb:");
    let destination_is_adb = args.destination.starts_with("adb:");

    match (source_is_adb, destination_is_adb) {
        (false, true) => sync_to_adb(&args),
        (true, false) => sync_from_adb(&args),
        (true, true) => {
            println!("Error: Cannot sync from ADB to ADB.");
        }
        (false, false) => {
            sync_to_local(&args);
        }
    }
}

fn sync_from_adb(args: &Args) {
    let devices = match get_adb_devices() {
        Ok(d) => d,
        Err(e) => {
            println!("Failed to get adb devices: {}", e);
            return;
        }
    };

    if devices.is_empty() {
        println!("No devices found");
        return;
    }

    let device_serial = match &args.device {
        Some(serial) => {
            if !devices.contains(serial) {
                println!("Device {} not found", serial);
                return;
            }
            serial.clone()
        }
        None => {
            if devices.len() > 1 {
                println!("Multiple devices found, please specify one with --device");
                for device in devices {
                    println!("- {}", device);
                }
                return;
            }
            devices[0].clone()
        }
    };

    println!("Using device: {}", &device_serial);

    let remote_path = args.source.strip_prefix("adb:").unwrap();
    let local_path = PathBuf::from(&args.destination);

    let files = match collect_adb_files_to_pull(remote_path, &local_path, &device_serial) {
        Ok(f) => f,
        Err(e) => {
            println!("Failed to collect files to sync: {}", e);
            return;
        }
    };

    if files.is_empty() {
        println!("Nothing to sync");
        return;
    }

    println!("Files to pull:");
    for (remote, local) in &files {
        println!("{} -> {}", remote, local.display());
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

    files.par_iter().for_each(|(remote, local)| {
        if let Some(parent) = local.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match adb_pull_file(&device_serial, remote, local.to_str().unwrap()) {
            Ok(_) => pb.inc(1),
            Err(e) => {
                pb.println(format!(
                    "Failed to pull {}: {}",
                    remote,
                    e
                ));
            }
        }
    });

    pb.finish_with_message("Done");
}

fn collect_adb_files_to_pull(
    remote_path: &str,
    local_path: &Path,
    serial: &str,
) -> Result<Vec<(String, PathBuf)>, std::io::Error> {
    let mut result = Vec::new();
    let remote_files = list_remote_files_recursively(serial, remote_path)?;

    let mut local_files = HashMap::new();
    if local_path.exists() {
        for entry in WalkDir::new(local_path).into_iter().filter_map(Result::ok) {
            if entry.file_type().is_file() {
                if let Ok(rel_path) = entry.path().strip_prefix(local_path) {
                    let rel_path_str = rel_path.to_str().unwrap().replace('\\', "/");
                    if let Ok(metadata) = fs::metadata(entry.path()) {
                        local_files.insert(rel_path_str, metadata.len());
                    }
                }
            }
        }
    }

    for (rel_path, remote_file) in remote_files {
        let pull = match local_files.get(&rel_path) {
            Some(&local_size) => remote_file.size != local_size,
            None => true,
        };

        if pull {
            let full_remote_path = format!("{}/{}", remote_path, rel_path);
            let local_dest_path = local_path.join(rel_path.replace('/', &std::path::MAIN_SEPARATOR.to_string()));
            result.push((full_remote_path, local_dest_path));
        }
    }

    Ok(result)
}



fn sync_to_local(args: &Args) {
    let source = PathBuf::from(&args.source);
    let destination = PathBuf::from(&args.destination);
    let files = collect_files(&source, &destination);

    if files.is_empty() {
        println!("Nothing to sync");
        return;
    }

    println!("Files to copy:");
    for (s, _) in &files {
        println!("{}", s.strip_prefix(&source).unwrap().display());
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

fn sync_to_adb(args: &Args) {
    let source = PathBuf::from(&args.source);
    let devices = match get_adb_devices() {
        Ok(d) => d,
        Err(e) => {
            println!("Failed to get adb devices: {}", e);
            return;
        }
    };

    if devices.is_empty() {
        println!("No devices found");
        return;
    }

    let device_serial = match &args.device {
        Some(serial) => {
            if !devices.contains(serial) {
                println!("Device {} not found", serial);
                return;
            }
            serial.clone()
        }
        None => {
            if devices.len() > 1 {
                println!("Multiple devices found, please specify one with --device");
                for device in devices {
                    println!("- {}", device);
                }
                return;
            }
            devices[0].clone()
        }
    };

    println!("Using device: {}", &device_serial);

    let remote_path = args.destination.strip_prefix("adb:").unwrap();
    let files = match collect_adb_files(&source, remote_path, &device_serial) {
        Ok(f) => f,
        Err(e) => {
            println!("Failed to collect files to sync: {}", e);
            return;
        }
    };

    if files.is_empty() {
        println!("Nothing to sync");
        return;
    }

    println!("Files to push:");
    for (s, _) in &files {
        println!("{}", s.strip_prefix(&source).unwrap().display());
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
        match adb_push_file(&device_serial, src.to_str().unwrap(), dst) {
            Ok(_) => pb.inc(1),
            Err(e) => {
                pb.println(format!(
                    "Failed to push {}: {}",
                    src.to_string_lossy(),
                    e
                ));
            }
        }
    });

    pb.finish_with_message("Done");
}

fn get_adb_devices() -> Result<Vec<String>, std::io::Error> {
    let output = Command::new("adb").arg("devices").output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut devices = Vec::new();
    for line in stdout.lines().skip(1) {
        if let Some((serial, _)) = line.split_once('\t') {
            if !serial.is_empty() {
                devices.push(serial.to_string());
            }
        }
    }
    Ok(devices)
}

fn adb_push_file(serial: &str, local: &str, remote: &str) -> Result<(), std::io::Error> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(serial)
        .arg("push")
        .arg(local)
        .arg(remote)
        .output()?;

    if !output.status.success() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!(
                "adb push failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ),
        ));
    }

    Ok(())
}

fn adb_pull_file(serial: &str, remote: &str, local: &str) -> Result<(), std::io::Error> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(serial)
        .arg("pull")
        .arg(remote)
        .arg(local)
        .output()?;

    if !output.status.success() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!(
                "adb pull failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ),
        ));
    }

    Ok(())
}

fn list_remote_files_recursively(serial: &str, path: &str) -> Result<HashMap<String, AdbFile>, std::io::Error> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(serial)
        .arg("shell")
        .arg("ls")
        .arg("-lAR")
        .arg(path)
        .output()?;

    if !output.status.success() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!(
                "adb shell ls failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ),
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut files = HashMap::new();
    let mut current_dir = PathBuf::from(path); // Start with the base path

    let path_re = Regex::new(r"^(.*):$").unwrap();
    let date_re = Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap();
    let time_re = Regex::new(r"^\d{2}:\d{2}$").unwrap();

    for line in stdout.lines() {
        if line.is_empty() || line.starts_with("total") {
            continue;
        }

        if let Some(caps) = path_re.captures(line) {
            let dir_str = caps.get(1).unwrap().as_str();
            if dir_str == "." {
                current_dir = PathBuf::from(path);
            } else if dir_str.starts_with("./") {
                current_dir = PathBuf::from(path).join(dir_str.strip_prefix("./").unwrap());
            } else {
                current_dir = PathBuf::from(dir_str);
            }
            continue;
        }

        if line.starts_with('d') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            continue;
        }

        let mut date_idx = -1;
        let mut time_idx = -1;

        for (i, &part) in parts.iter().enumerate() {
            if date_re.is_match(part) {
                date_idx = i as i32;
            } else if time_re.is_match(part) && date_idx != -1 && i as i32 == date_idx + 1 {
                time_idx = i as i32;
                break;
            }
        }
        
        if time_idx != -1 && date_idx > 0 {
            let date_idx = date_idx as usize;
            let time_idx = time_idx as usize;
            let size_str = parts[date_idx - 1];
            let name = parts[time_idx + 1..].join(" ");
            
            if let Ok(size) = size_str.parse::<u64>() {
                let full_path = current_dir.join(&name);
                
                if let Ok(relative_path) = full_path.strip_prefix(path) {
                    let relative_path_str = relative_path.to_str().unwrap().replace('\\', "/");
                    files.insert(
                        relative_path_str,
                        AdbFile {
                            name,
                            size,
                            mtime: 0, // mtime is not reliably available
                        },
                    );
                }
            }
        }
    }

    Ok(files)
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

fn collect_adb_files(
    src: &Path,
    dst: &str,
    serial: &str,
) -> Result<Vec<(PathBuf, String)>, std::io::Error> {
    let mut result = Vec::new();
    let remote_files = list_remote_files_recursively(serial, dst)?;

    for entry in WalkDir::new(src).into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file() {
            let rel = entry.path().strip_prefix(src).unwrap();
            let rel_str = rel.to_str().unwrap().replace('\\', "/");
            let remote_path = format!("{}/{}", dst, rel_str);
            let src_meta = fs::metadata(entry.path())?;

            let copy = match remote_files.get(&rel_str) {
                Some(remote_file) => src_meta.len() != remote_file.size,
                None => true,
            };

            if copy {
                result.push((entry.path().to_path_buf(), remote_path));
            }
        }
    }

    Ok(result)
}


fn confirm() -> bool {
    use std::io::{self, Write};

    print!("Proceed? (y/N): ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().eq_ignore_ascii_case("y")
}
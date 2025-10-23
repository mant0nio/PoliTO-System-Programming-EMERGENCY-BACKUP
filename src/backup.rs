use std::fs;
use std::io;
use std::path::Path;
use std::time::Instant;
use std::io::Write;

pub fn perform_backup(source: &str, destination: &str, file_types: &str) -> io::Result<u64> {
    let start_time = Instant::now();
    let mut total_size = 0;

    let file_types: Vec<&str> = file_types.split(',').collect();

    fn should_backup(file_types: &[&str], file_name: &str) -> bool {
        let file_name = file_name.to_lowercase();
        if file_types.contains(&"*") {
            return true;
        }
        file_types.iter().any(|&ext| file_name.ends_with(&ext.to_lowercase()))
    }

    fn contains_desired_files(src: &Path, file_types: &[&str]) -> bool {
        if src.is_dir() {
            for entry in fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let file_type = entry.file_type().unwrap();
                let src_path = entry.path();

                if file_type.is_dir() {
                    if contains_desired_files(&src_path, file_types) {
                        return true;
                    }
                } else if should_backup(file_types, src_path.to_str().unwrap()) {
                    return true;
                }
            }
        }
        false
    }

    fn copy_files(src: &Path, dst: &Path, file_types: &[&str], total_size: &mut u64) -> io::Result<()> {
        if src.is_dir() && contains_desired_files(src, file_types) {
            fs::create_dir_all(dst)?;
            for entry in fs::read_dir(src)? {
                let entry = entry?;
                let file_type = entry.file_type()?;
                let src_path = entry.path();
                let dst_path = dst.join(entry.file_name());

                if file_type.is_dir() {
                    copy_files(&src_path, &dst_path, file_types, total_size)?;
                } else if should_backup(file_types, src_path.to_str().unwrap()) {
                    fs::copy(&src_path, &dst_path)?;
                    *total_size += fs::metadata(&src_path)?.len();
                }
            }
        }
        Ok(())
    }

    // Create a folder with the current date and time
    let now = chrono::Local::now();
    let backup_folder_name = format!("backup_{}", now.format("%Y-%m-%d_%H-%M-%S"));
    let backup_path = Path::new(destination).join(backup_folder_name);

    // Perform the backup in the newly created folder
    copy_files(Path::new(source), &backup_path, &file_types, &mut total_size)?;

    // Log the backup details
    let elapsed_time = start_time.elapsed();
    if backup_path.exists() {
        log_backup_details(total_size, elapsed_time.as_millis(), backup_path.to_str().unwrap());
    } else {
        return Err(io::Error::new(io::ErrorKind::Other, "Backup path not found."));
    }

    Ok(total_size)
}

fn log_backup_details(size: u64, elapsed_time: u128, destination: &str) {
    let now = chrono::Local::now();
    let elapsed_time_str = if elapsed_time > 3_600_000 {
        format!("{} hr", elapsed_time / 3_600_000)
    } else if elapsed_time > 60_000 {
        format!("{} min", elapsed_time / 60_000)
    } else if elapsed_time > 1_000 {
        format!("{} s", elapsed_time / 1_000)
    } else {
        format!("{} ms", elapsed_time)
    };

    let size_str = if size > 1_000_000_000 {
        format!("{:.2} GB", size as f64 / 1_000_000_000.0)
    } else if size > 1_000_000 {
        format!("{:.2} MB", size as f64 / 1_000_000.0)
    } else if size > 1_000 {
        format!("{:.2} KB", size as f64 / 1_000.0)
    } else {
        format!("{} bytes", size)
    };

    let log_message = format!(
        "[{}]\nBackup completed.\nTotal size: {}\nTime taken: {}\n",
        now.format("%Y-%m-%d %H:%M:%S"),
        size_str,
        elapsed_time_str
    );

    // Add hour, minutes, and seconds to the log file name
    let log_file_name = format!(
        "backup_log_{}_{}.txt",
        now.format("%Y-%m-%d"),
        now.format("%H-%M-%S")
    );

    let log_file_path = Path::new(destination).join(log_file_name);

    // Create and write to the log file
    let mut log_file = fs::File::create(log_file_path).expect("Error creating log file.");
    log_file
        .write_all(log_message.as_bytes())
        .expect("Error writing to log file.");
}

pub fn show_confirmation_dialog(outcome: io::Result<u64>) {
    let message = match outcome {
        Ok(_) => "Backup completed successfully.",
        Err(e) => &format!("Error during backup: {}", e),
    };

    rfd::MessageDialog::new()
        .set_title("Emergency Backup")
        .set_description(message)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
} 

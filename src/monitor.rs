use std::fs;
use std::io::Write;
use std::thread;
use std::time::Duration;
use sysinfo::{System, Pid};

pub fn monitor_cpu_usage() {
    let mut system = System::new_all();
    let mut current_date = chrono::Local::now().format("%Y-%m-%d").to_string();

    let pid = Pid::from(std::process::id() as usize);
    system.refresh_all();
    let _ = system.process(pid).expect("Error getting process info.").cpu_usage();
    thread::sleep(Duration::from_secs(10)); // wait 10 seconds for warmup

    loop {
        system.refresh_all();

        let pid = Pid::from(std::process::id() as usize);
        let process = system.process(pid).expect("Error getting process info.");
        let cpu_usage = process.cpu_usage();

        let now = chrono::Local::now();
        let log_message = format!(
            "[{}] CPU Usage of process #{}: {}%\n",
            now.format("%Y-%m-%d %H:%M:%S"),
            pid,
            cpu_usage
        );

        // Check for new date file
        let current_date_check = now.format("%Y-%m-%d").to_string();
        if current_date_check != current_date {
            current_date = current_date_check; // Update current date
        }

        let exe_path = std::env::current_exe().expect("Failed to get current executable path");
        let log_file_name = format!("cpu_usage_{}.txt", current_date);
        let log_file_path = exe_path.parent().unwrap().join(log_file_name);

        // Write on file
        let mut log_file = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&log_file_path)
            .expect("Error opening CPU log file.");
        log_file
            .write_all(log_message.as_bytes())
            .expect("Error writing to CPU log file.");
        println!("CPU usage saved in {}:\n{}", log_file_path.display(), log_message);

        thread::sleep(Duration::from_secs(120)); // wait two minutes
    }
} 
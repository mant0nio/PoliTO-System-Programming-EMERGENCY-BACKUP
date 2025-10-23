#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use enigo::{Enigo, Settings};
use serde::Deserialize;
use std::{env, fs};
use std::thread;
use std::time::Duration;

mod backup;
mod gesture;
mod autolaunch;
mod monitor;
mod sound;

#[derive(Deserialize)]
struct BackupConfig {
    source: String,
    destination: String,
    file_type: String,
}

// Load configuration file `config.toml`
fn load_config() -> BackupConfig {
    let exe_path = env::current_exe().expect("Failed to get current executable path");
    let config_path = exe_path.parent().unwrap().join("config.toml");
    let config_contents = match fs::read_to_string(config_path) {
        Ok(contents) => contents,
        Err(e) => {
            rfd::MessageDialog::new()
                .set_title("Error")
                .set_description(&format!("Error reading the configuration file: {}", e))
                .show();
            std::process::exit(1);
        }
    };

    match toml::from_str(&config_contents) {
        Ok(config) => config,
        Err(e) => {
            rfd::MessageDialog::new()
                .set_title("Error")
                .set_description(&format!("Error parsing the configuration file: {}", e))
                .show();
            std::process::exit(1);
        }
    }
}

fn main() {
    // Check for the --install or --uninstall command line arguments
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        if args[1] == "--install" {
            println!("Installing autolaunch...");
            autolaunch::install_autolaunch();
            return;
        } else if args[1] == "--uninstall" {
            println!("Uninstalling autolaunch...");
            autolaunch::uninstall_autolaunch();
            return;
        }
    }

    // Load the configuration from the config.toml file
    let config = load_config();

    // Initialize Enigo with default settings
    let settings = Settings::default();
    let mut enigo = Enigo::new(&settings).unwrap();

    // Start monitoring CPU usage in a separate thread
    thread::spawn(|| {
        monitor::monitor_cpu_usage();
    });

    // Wait for the user to execute the backup command with the mouse
    loop {
        let origin = gesture::detect_mouse_starting_point(&mut enigo);
        if origin.is_some() {
            if gesture::detect_mouse_gesture_rect(&mut enigo) {
                println!("Rectangle gesture detected. Waiting for cross gesture...");
                if gesture::detect_mouse_gesture_cross(&mut enigo) {
                    println!("Cross gesture detected. Starting backup...");
                    let outcome = backup::perform_backup(&config.source, &config.destination, &config.file_type);
                    backup::show_confirmation_dialog(outcome);
                } else {
                    println!("Cross recognition timed out.");
                }
            } else {
                println!("Rectangle recognition timed out.");
            }
        }

        // If the gesture has not started, pause to avoid excessive CPU usage
        thread::sleep(Duration::from_millis(500));
    }
}

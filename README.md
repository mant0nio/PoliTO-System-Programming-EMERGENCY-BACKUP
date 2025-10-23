# Emergency Backup

A Rust-based application that provides a gesture-controlled emergency backup system for your files. The application runs in the background and allows you to trigger backups using specific mouse gestures, making it both secure and convenient.

## Features

-  Mouse gesture-based backup triggering
-  Configurable source and destination directories
-  Selective file type backup
-  CPU usage monitoring
-  Detailed backup logging
-  Auto-launch capability
-  Audio feedback for gesture recognition

## Installation

### Prerequisites

1. Install Rust and Cargo (the Rust package manager):
   - Visit [rustup.rs](https://rustup.rs/) and follow the installation instructions for your platform

### Building from Source

1. Clone the repository:
   ```bash
   git clone https://github.com/ProgrammazioneDiSistema2024-IA-ZZ/Group-26.git
   cd Group-26
   ```

2. Build the application:
   ```bash
   cargo build --release
   ```

The compiled binary will be available in `target/release/emergency_backup`

### Configuration

1. Create a `config.toml` file in the same directory as the executable with the following structure:
   ```toml
   source = "C:/Path/To/Source/Directory"
   destination = "D:/Path/To/Backup/Directory"
   file_type = "*.txt,*.doc,*.docx"  # Use "*" for all files
   ```

### Auto-Launch Setup

To configure the application to start automatically with your system:

- Enable auto-launch:
  ```bash
  emergency_backup --install
  ```

- Disable auto-launch:
  ```bash
  emergency_backup --uninstall
  ```

## Usage

1. Start the application. It will run in the background and monitor for specific mouse gestures.

2. To initiate a backup:
   1. Move your mouse to the top-left corner of the screen (0,0 coordinates)
   2. Draw a rectangle by moving your mouse to each corner in this order:
      - Top-left
      - Top-right
      - Bottom-right
      - Bottom-left
   3. After the rectangle is recognized, draw a cross by:
      - Starting from the center
      - Moving to the top
      - Moving to the bottom
      - Moving to the left
      - Moving to the right

3. The application will provide audio feedback (a short beep) each time a gesture point is correctly recognized.

4. After successful gesture recognition, the backup process will start automatically.

## Logs and Monitoring

The application generates two types of logs:

1. **Backup Logs**: Created in the destination directory with the format `backup_log_YYYY-MM-DD_HH-MM-SS.txt`
   - Contains information about backup size, duration, and completion status

2. **CPU Usage Logs**: Created in the application directory with the format `cpu_usage_YYYY-MM-DD.txt`
   - Monitors the application's CPU usage every 2 minutes
   - Helps track the application's performance impact

## Troubleshooting

1. **Gesture Recognition Issues**:
   - Ensure you're moving to the exact corners of the screen
   - The application has a tolerance of 200 pixels for gesture recognition
   - You have 5 seconds to complete each gesture (rectangle and cross)

2. **Backup Failures**:
   - Check if the source and destination paths in `config.toml` are correct
   - Ensure you have proper permissions for both directories
   - Verify that the specified file types are correct

3. **Auto-Launch Issues**:
   - Run the installation command with administrator privileges
   - Check system logs for any permission-related errors

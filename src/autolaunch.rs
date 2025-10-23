use auto_launch::*;

pub fn install_autolaunch() {
    let app_name = "Emergency Backup";
    let binding = std::env::current_exe().expect("Failed to get current executable path");
    let app_path = binding.to_str().expect("Failed to convert path to string");

    let auto = AutoLaunchBuilder::new()
        .set_app_name(app_name)
        .set_app_path(app_path)
        .set_use_launch_agent(true)
        .build()
        .expect("Failed to build autolaunch");
    if !auto.is_enabled().expect("Failed to check if autolaunch is enabled") {
        auto.enable().expect("Failed to enable autolaunch");
        println!("Autolaunch enabled for {}", app_name);
    } else {
        println!("Autolaunch is already enabled for {}", app_name);
    }
}

pub fn uninstall_autolaunch() {
    let app_name = "Emergency Backup";
    let binding = std::env::current_exe().expect("Failed to get current executable path");
    let app_path = binding.to_str().expect("Failed to convert path to string");
    let auto = AutoLaunchBuilder::new()
        .set_app_name(app_name)
        .set_app_path(app_path)
        .set_use_launch_agent(true)
        .build()
        .expect("Failed to build autolaunch");

    if auto.is_enabled().expect("Failed to check if autolaunch is enabled") {
        auto.disable().expect("Failed to disable autolaunch");
        println!("Autolaunch disabled for {}", app_name);
    } else {
        println!("Autolaunch is already disabled for {}", app_name);
    }
} 
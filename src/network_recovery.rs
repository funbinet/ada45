//! Network recovery module — restores the network to a managed, connected state.

use crate::ui::theme::{print_box, print_error, print_info, print_success};
use std::process::Command;
use std::{thread, time::Duration};

/// Detects monitor mode interfaces, stops them, unblocks rfkill, and restarts NetworkManager.
pub fn run_recovery() {
    print_info("Initiating Network Recovery sequence...");

    // 1. Unblock RFKill first (sometimes stopping monitor mode requires the radio to be on)
    let _ = Command::new("rfkill").arg("unblock").arg("all").status();

    // 2. Find interfaces in monitor mode
    let monitor_ifaces = get_monitor_interfaces();
    
    if monitor_ifaces.is_empty() {
        print_info("No interfaces found in monitor mode.");
    } else {
        for iface in monitor_ifaces {
            print_info(&format!("Stopping monitor mode on {}...", iface));
            
            // Try airmon-ng first
            let status = Command::new("airmon-ng")
                .arg("stop")
                .arg(&iface)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();

            // If airmon-ng fails or isn't installed, do it manually
            if status.is_err() || !status.unwrap().success() {
                print_info(&format!("airmon-ng failed, manually restoring {} to managed mode...", iface));
                let _ = Command::new("ip").args(["link", "set", &iface, "down"]).status();
                let _ = Command::new("iw").args(["dev", &iface, "set", "type", "managed"]).status();
                let _ = Command::new("ip").args(["link", "set", &iface, "up"]).status();
            }
        }
    }

    // 3. Restart NetworkManager to restore internet connectivity
    print_info("Restarting NetworkManager...");
    let nm_status = Command::new("systemctl")
        .args(["restart", "NetworkManager"])
        .status();

    match nm_status {
        Ok(s) if s.success() => {
            // Give it a moment to connect
            thread::sleep(Duration::from_secs(2));
            print_success("NetworkManager restarted successfully.");
        }
        _ => {
            print_error("Failed to restart NetworkManager. Are you running as root?");
        }
    }

    // 4. Show the final interface status
    show_interface_status();
}

/// Parses the output of `iw dev` to find any interface with `type monitor`.
fn get_monitor_interfaces() -> Vec<String> {
    let mut monitors = Vec::new();
    
    if let Ok(output) = Command::new("iw").arg("dev").output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut current_iface = String::new();

        for line in stdout.lines() {
            let line = line.trim();
            if line.starts_with("Interface ") {
                current_iface = line.replace("Interface ", "");
            } else if line == "type monitor" && !current_iface.is_empty() {
                monitors.push(current_iface.clone());
            }
        }
    }
    
    monitors
}

/// Shows a summary of all wireless interfaces and their types.
fn show_interface_status() {
    if let Ok(output) = Command::new("iw").arg("dev").output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut display_lines = Vec::new();
        let mut current_iface = String::new();

        for line in stdout.lines() {
            let line = line.trim();
            if line.starts_with("Interface ") {
                current_iface = line.replace("Interface ", "");
            } else if line.starts_with("type ") {
                let iface_type = line.replace("type ", "");
                display_lines.push(format!("{:15} -> {}", current_iface, iface_type));
            }
        }

        if !display_lines.is_empty() {
            let refs: Vec<&str> = display_lines.iter().map(|s| s.as_str()).collect();
            print_box("Current Interface Status", &refs);
        }
    }
}

use crate::core;
use crate::ui;
use std::process::Command;

pub fn status() {
    println!("{}", ui::print_status());
}

pub fn mode() {
    println!("{}", core::get_mode());
}

pub fn toggle() {
    core::toggle();
}

pub fn menu() {
    println!("{}", ui::print_menu());
}

pub fn set_mode(mode: &str) {
    core::set_mode(mode);
}

pub fn start_service() {
    let _ = Command::new("systemctl")
        .args(["--user", "start", "sing-box"])
        .spawn();
}

pub fn stop_service() {
    let _ = Command::new("systemctl")
        .args(["--user", "stop", "sing-box"])
        .spawn();
}

pub fn restart_service() {
    let _ = Command::new("systemctl")
        .args(["--user", "restart", "sing-box"])
        .spawn();
}

pub fn vk_status() {
    let running = core::is_vk_client_running();
    let link = core::get_vk_link();

    let status = serde_json::json!({
        "running": running,
        "link": link,
        "status": if running { "active" } else { "inactive" }
    });

    println!("{}", status);
}

pub fn vk_start(link: Option<&str>) {
    let default_link = core::get_vk_link();
    let vk_link = link.unwrap_or(&default_link);

    match core::start_vk_client(vk_link) {
        Ok(_) => println!("VK client started"),
        Err(e) => eprintln!("Error: {}", e),
    }
}

pub fn vk_stop() {
    match core::stop_vk_client() {
        Ok(_) => println!("VK client stopped"),
        Err(e) => eprintln!("Error: {}", e),
    }
}

pub fn vk_configure() {
    let current_link = core::get_vk_link();

    // Output JSON for applet to handle
    let config = serde_json::json!({
        "action": "configure_vk",
        "current_link": current_link,
        "default_link": "https://vk.com/call/join/sWFPF1MlL5qqKgs3qv6WtrGjVYJXJpDbYjOt4s-DlPA"
    });

    println!("{}", config);
}

pub fn service_status() {
    match Command::new("systemctl")
        .args(["--user", "status", "sing-box", "--no-pager", "-l"])
        .output()
    {
        Ok(output) => {
            let status_text = String::from_utf8_lossy(&output.stdout);
            let status_info = serde_json::json!({
                "action": "service_status",
                "status": status_text.to_string(),
                "exit_code": output.status.code().unwrap_or(-1)
            });
            println!("{}", status_info);
        }
        Err(e) => {
            let error_info = serde_json::json!({
                "action": "service_status",
                "error": format!("Error getting service status: {}", e),
                "exit_code": -1
            });
            println!("{}", error_info);
        }
    }
}

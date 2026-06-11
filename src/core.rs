use std::process::Command;
use std::os::unix::fs::symlink;
use std::fs;

pub struct StatusView {
    pub text: String,
    pub class: String,
    pub tooltip: String,
}

pub fn singbox_state() -> String {
    match Command::new("systemctl")
        .args(["--user", "is-active", "sing-box"])
        .output()
    {
        Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_string(),
        Err(_) => "unknown".to_string(),
    }
}

pub fn get_mode() -> String {
    // Check current config symlink to determine mode
    let current_config = format!("{}/.config/sing-box/current.json",
        std::env::var("HOME").unwrap_or_default());

    if let Ok(link_target) = std::fs::read_link(&current_config) {
        if let Some(filename) = link_target.file_name() {
            match filename.to_string_lossy().as_ref() {
                "tun.json" => return "TUN".to_string(),
                "proxy.json" => return "PROXY".to_string(),
                "whitelist.json" => return "WHITELIST".to_string(),
                _ => {}
            }
        }
    }

    // Fallback: check if sing-box is running
    match singbox_state().as_str() {
        "active" => "PROXY".to_string(), // Default to proxy if running but unknown config
        _ => "OFF".to_string(),
    }
}

pub fn toggle() {
    let mode = get_mode();
    let target = match mode.as_str() {
        "TUN" => "proxy",
        "PROXY" => "whitelist",
        "WHITELIST" => "tun",
        _ => "tun",
    };

    let _ = Command::new("singbox-mode").arg(target).spawn();
}

pub fn set_mode(mode: &str) {
    let base_dir = format!("{}/.config/sing-box", std::env::var("HOME").unwrap_or_default());
    let current_config = format!("{}/current.json", base_dir);

    match mode {
        "tun" => {
            // Link TUN config
            let tun_config = format!("{}/tun.json", base_dir);
            let _ = std::fs::remove_file(&current_config);
            let _ = symlink(&tun_config, &current_config);

            // Restart sing-box
            let _ = Command::new("systemctl")
                .args(["--user", "restart", "sing-box"])
                .spawn();
        },
        "proxy" => {
            // Link proxy config
            let proxy_config = format!("{}/proxy.json", base_dir);
            let _ = std::fs::remove_file(&current_config);
            let _ = symlink(&proxy_config, &current_config);

            // Restart sing-box
            let _ = Command::new("systemctl")
                .args(["--user", "restart", "sing-box"])
                .spawn();
        },
        "whitelist" => {
            // Link whitelist config (sing-box with WireGuard outbound)
            let whitelist_config = format!("{}/whitelist.json", base_dir);
            let _ = std::fs::remove_file(&current_config);
            let _ = symlink(&whitelist_config, &current_config);

            // Restart sing-box
            let _ = Command::new("systemctl")
                .args(["--user", "restart", "sing-box"])
                .spawn();
        },
        _ => {
            eprintln!("Usage: singboxctl set [tun|proxy|whitelist]");
        }
    }
}

pub fn status_view() -> StatusView {
    match singbox_state().as_str() {
        "active" => {
            match get_mode().as_str() {
                "TUN" => StatusView {
                    text: "TUN".to_string(),
                    class: "tun".to_string(),
                    tooltip: "Sing-box: RUNNING (TUN)".to_string(),
                },
                "WHITELIST" => StatusView {
                    text: "WHITELIST".to_string(),
                    class: "whitelist".to_string(),
                    tooltip: "Sing-box: RUNNING (WHITELIST)".to_string(),
                },
                _ => StatusView {
                    text: "PROXY".to_string(),
                    class: "proxy".to_string(),
                    tooltip: "Sing-box: RUNNING (PROXY)".to_string(),
                }
            }
        }
        "inactive" | "failed" => StatusView {
            text: "OFF".to_string(),
            class: "off".to_string(),
            tooltip: "Sing-box: STOPPED".to_string(),
        },
        _ => StatusView {
            text: "UNKNOWN".to_string(),
            class: "unknown".to_string(),
            tooltip: "Sing-box: UNKNOWN STATE".to_string(),
        },
    }
}

const VK_CLIENT_PATH: &str = "/home/existingloner/Coding/whitelist-bypass/vk-turn-proxy/client-linux-amd64";
const VK_STATE_FILE: &str = "/home/existingloner/.config/sing-box/vk_state.txt";
const DEFAULT_VK_LINK: &str = "https://vk.com/call/join/sWFPF1MlL5qqKgs3qv6WtrGjVYJXJpDbYjOt4s-DlPA";

pub fn get_vk_link() -> String {
    match fs::read_to_string(VK_STATE_FILE) {
        Ok(content) => content.trim().to_string(),
        Err(_) => DEFAULT_VK_LINK.to_string(),
    }
}

pub fn save_vk_link(link: &str) {
    let _ = fs::write(VK_STATE_FILE, link);
}

pub fn is_vk_client_running() -> bool {
    match Command::new("pgrep")
        .args(["-f", "client-linux-amd64"])
        .output()
    {
        Ok(output) => output.status.success() && !output.stdout.is_empty(),
        Err(_) => false,
    }
}

pub fn start_vk_client(vk_link: &str) -> Result<(), String> {
    if is_vk_client_running() {
        return Err("VK client is already running".to_string());
    }

    save_vk_link(vk_link);

    match Command::new(VK_CLIENT_PATH)
        .args([
            "-peer", "arcraiderscontacts.online:56000",
            "-vk-link", vk_link,
            "-listen", "127.0.0.1:9000"
        ])
        .spawn()
    {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to start VK client: {}", e)),
    }
}

pub fn stop_vk_client() -> Result<(), String> {
    match Command::new("pkill")
        .args(["-f", "client-linux-amd64"])
        .output()
    {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to stop VK client: {}", e)),
    }
}

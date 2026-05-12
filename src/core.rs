use std::process::Command;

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
    match Command::new("ip")
        .args(["link", "show", "singtun0"])
        .output()
    {
        Ok(output) if output.status.success() => "TUN".to_string(),
        _ => "PROXY".to_string(),
    }
}

pub fn toggle() {
    let mode = get_mode();
    let target = if mode == "TUN" { "proxy" } else { "tun" };

    let _ = Command::new("singbox-mode").arg(target).spawn();
}

pub fn status_view() -> StatusView {
    match singbox_state().as_str() {
        "active" => {
            if get_mode() == "TUN" {
                StatusView {
                    text: "󰖂 TUN".to_string(),
                    class: "tun".to_string(),
                    tooltip: "Sing-box: RUNNING (TUN)".to_string(),
                }
            } else {
                StatusView {
                    text: "󰈀 PROXY".to_string(),
                    class: "proxy".to_string(),
                    tooltip: "Sing-box: RUNNING (PROXY)".to_string(),
                }
            }
        }
        "inactive" | "failed" => StatusView {
            text: "󰅚 OFF".to_string(),
            class: "off".to_string(),
            tooltip: "Sing-box: STOPPED".to_string(),
        },
        _ => StatusView {
            text: "󰅖 UNKNOWN".to_string(),
            class: "unknown".to_string(),
            tooltip: "Sing-box: UNKNOWN STATE".to_string(),
        },
    }
}

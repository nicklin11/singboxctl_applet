use crate::core;

pub fn print_status() -> serde_json::Value {
    let view = core::status_view();

    serde_json::json!({
        "text": view.text,
        "class": view.class,
        "tooltip": view.tooltip,
    })
}

pub fn print_menu() -> serde_json::Value {
    let current_mode = core::get_mode();
    let service_state = core::singbox_state();
    let vk_running = core::is_vk_client_running();

    serde_json::json!([
        {
            "text": format!("󰖂 TUN Mode{}", if current_mode == "TUN" { " ✓" } else { "" }),
            "command": "singboxctl set tun",
            "enabled": true,
            "checked": current_mode == "TUN"
        },
        {
            "text": format!("󰈀 Proxy Mode{}", if current_mode == "PROXY" { " ✓" } else { "" }),
            "command": "singboxctl set proxy",
            "enabled": true,
            "checked": current_mode == "PROXY"
        },
        {
            "text": format!("󰒃 Whitelist Mode{}", if current_mode == "WHITELIST" { " ✓" } else { "" }),
            "command": "singboxctl set whitelist",
            "enabled": true,
            "checked": current_mode == "WHITELIST"
        },
        {
            "text": "---",
            "separator": true
        },
        {
            "text": if vk_running { "󰓛 Stop VK Call Proxy" } else { "󰐊 Start VK Call Proxy" },
            "command": if vk_running {
                "singboxctl vk stop"
            } else {
                "singboxctl vk start"
            },
            "enabled": current_mode == "WHITELIST"
        },
        {
            "text": "󰑓 VK Call Link Settings",
            "command": "singboxctl vk configure",
            "enabled": true
        },
        {
            "text": "---",
            "separator": true
        },
        {
            "text": if service_state == "active" { "󰓛 Stop Service" } else { "󰐊 Start Service" },
            "command": if service_state == "active" {
                "singboxctl stop"
            } else {
                "singboxctl start"
            },
            "enabled": true
        },
        {
            "text": "󰑓 Restart Service",
            "command": "singboxctl restart",
            "enabled": true
        },
        {
            "text": "---",
            "separator": true
        },
        {
            "text": "󰒓 Refresh Status",
            "command": "singboxctl status",
            "enabled": true
        }
    ])
}

# singboxctl_applet

A minimal Rust control + status applet for managing and displaying **sing-box VPN state** across Linux desktop environments.

Designed for **Waybar**, **Noctalia Shell**, and CLI usage.

---

## Features

- Toggle between **TUN mode** and **Proxy mode**
- Detect real sing-box service state (systemd user service)
- Detect active network mode (TUN interface vs proxy)
- JSON output for Waybar / shell widgets
- CLI interface for manual control
- Lightweight, no background daemon required

---

## Architecture

The project is split into 3 layers:

### Core
Handles all system logic:
- sing-box service state detection
- mode detection (TUN / PROXY)
- `toggle` cycles between TUN and Proxy. Choose Whitelist explicitly with `singboxctl set whitelist`. Both commands validate the profile and restart the user service directly. The legacy `singbox-mode` script is independent.

### CLI
Command interface:
```bash
singboxctl status
singboxctl mode
singboxctl toggle

mod cli;
mod core;
mod ui;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("toggle") => cli::toggle(),
        Some("mode") => cli::mode(),
        Some("menu") => cli::menu(),
        Some("set") => {
            if let Some(mode) = std::env::args().nth(2) {
                cli::set_mode(&mode);
            } else {
                eprintln!("Usage: singboxctl set [tun|proxy|whitelist]");
                std::process::exit(1);
            }
        }
        Some("start") => cli::start_service(),
        Some("stop") => cli::stop_service(),
        Some("restart") => cli::restart_service(),
        Some("service-status") => cli::service_status(),
        Some("vk") => {
            match std::env::args().nth(2).as_deref() {
                Some("status") => cli::vk_status(),
                Some("start") => {
                    let link = std::env::args().nth(3);
                    cli::vk_start(link.as_deref());
                }
                Some("stop") => cli::vk_stop(),
                Some("configure") => cli::vk_configure(),
                _ => {
                    eprintln!("Usage: singboxctl vk [status|start [link]|stop|configure]");
                }
            }
        }
        _ => cli::status(),
    }
}

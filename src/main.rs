mod cli;
mod core;
mod ui;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("toggle") => cli::toggle(),
        Some("mode") => cli::mode(),
        _ => cli::status(),
    }
}

use crate::core;
use crate::ui;

pub fn status() {
    println!("{}", ui::print_status());
}

pub fn mode() {
    println!("{}", core::get_mode());
}

pub fn toggle() {
    core::toggle();
}

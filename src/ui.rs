use crate::core;

pub fn print_status() -> serde_json::Value {
    let view = core::status_view();

    serde_json::json!({
        "text": view.text,
        "class": view.class,
        "tooltip": view.tooltip,
    })
}

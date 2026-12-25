#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn desktop_window_matches_product_requirements() {
        let config: Value = serde_json::from_str(include_str!("../tauri.conf.json"))
            .expect("Tauri configuration should be valid JSON");
        let windows = config["app"]["windows"]
            .as_array()
            .expect("Tauri configuration should define windows");

        assert_eq!(windows.len(), 1);
        let window = &windows[0];
        assert_eq!(window["title"], config["productName"]);
        assert_eq!(window["minWidth"], 520);
        assert_eq!(window["minHeight"], 640);
        assert_eq!(window["resizable"], true);
        assert!(window["width"].as_u64() >= window["minWidth"].as_u64());
        assert!(window["height"].as_u64() >= window["minHeight"].as_u64());
    }
}

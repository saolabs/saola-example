#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![saola_native::secure_get, saola_native::secure_set, saola_native::secure_delete])
        .run(tauri::generate_context!())
        .expect("không chạy được ứng dụng Tauri");
}

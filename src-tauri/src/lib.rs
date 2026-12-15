#[tauri::command]
fn open_mini_player(app: tauri::AppHandle) -> Result<(), String> {
  use tauri::Manager;

  if let Some(window) = app.get_webview_window("mini-player") {
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    return Ok(());
  }

  tauri::WebviewWindowBuilder::new(
    &app,
    "mini-player",
    tauri::WebviewUrl::App("index.html".into()),
  )
  .title("Sonora Mini Player")
  .inner_size(390.0, 205.0)
  .min_inner_size(320.0, 160.0)
  .resizable(true)
  .always_on_top(true)
  .build()
  .map(|_| ())
  .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![open_mini_player])
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}

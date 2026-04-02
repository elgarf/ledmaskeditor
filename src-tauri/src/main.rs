#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use base64::Engine;

#[tauri::command]
#[allow(non_snake_case)]
fn save_file_dialog(suggestedName: String, dataBase64: String) -> Result<(), String> {
  let bytes = base64::engine::general_purpose::STANDARD
    .decode(dataBase64)
    .map_err(|e| format!("base64 decode error: {e}"))?;

  let Some(path) = rfd::FileDialog::new().set_file_name(&suggestedName).save_file() else {
    return Ok(());
  };

  std::fs::write(path, bytes).map_err(|e| format!("write error: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![save_file_dialog])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

fn main() {
  run();
}



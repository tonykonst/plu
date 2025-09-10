// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod window;
mod shortcuts;
mod audio;
mod activate;
mod api;

#[cfg(target_os = "macos")]
use tauri_plugin_macos_permissions;
use xcap::Monitor;
use base64::Engine;
use image::codecs::png::PngEncoder;
use image::{ColorType, ImageEncoder};
use tauri_plugin_http;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
fn set_window_height(window: tauri::WebviewWindow, height: u32) -> Result<(), String> {
    use tauri::{LogicalSize, Size};
    
    let new_size = LogicalSize::new(700.0, height as f64);
    
    match window.set_size(Size::Logical(new_size)) {
        Ok(_) => {
            if let Err(e) = window::position_window_top_center(&window, 54) {
                eprintln!("Failed to reposition window: {}", e);
            }
            Ok(())
        }
        Err(e) => Err(format!("Failed to resize window: {}", e))
    }
}

#[tauri::command]
fn drag_window(window: tauri::WebviewWindow, delta_x: i32, delta_y: i32) -> Result<(), String> {
    use tauri::Position;
    
    // Get current window position
    let current_pos = window.outer_position()
        .map_err(|e| format!("Failed to get window position: {}", e))?;
    
    // Calculate new position
    let new_x = current_pos.x + delta_x;
    let new_y = current_pos.y + delta_y;
    
    // Set new position
    window.set_position(Position::Physical(tauri::PhysicalPosition { x: new_x, y: new_y }))
        .map_err(|e| format!("Failed to set window position: {}", e))?;
    
    Ok(())
}

#[tauri::command]
fn capture_to_base64() -> Result<String, String> {
    let monitors = Monitor::all().map_err(|e| format!("Failed to get monitors: {}", e))?;
    let primary_monitor = monitors
        .into_iter()
        .find(|m| m.is_primary())
        .ok_or("No primary monitor found".to_string())?;

    let image = primary_monitor.capture_image().map_err(|e| format!("Failed to capture image: {}", e))?;
    let mut png_buffer = Vec::new();
    PngEncoder::new(&mut png_buffer)
        .write_image(image.as_raw(), image.width(), image.height(), ColorType::Rgba8.into())
        .map_err(|e| format!("Failed to encode to PNG: {}", e))?;
    let base64_str = base64::engine::general_purpose::STANDARD.encode(png_buffer);

    Ok(base64_str)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_keychain::init())
        .invoke_handler(tauri::generate_handler![
            greet, 
            get_app_version,
            set_window_height,
            drag_window,
            capture_to_base64,
            shortcuts::get_shortcuts,
            shortcuts::check_shortcuts_registered,
            shortcuts::set_app_icon_visibility,
            shortcuts::set_always_on_top,
            audio::start_system_audio_capture,
            audio::stop_system_audio_capture,
            audio::get_audio_devices,
            audio::set_vad_sensitivity,
            audio::set_speech_threshold,
            audio::set_silence_threshold,
            audio::set_min_speech_duration,
            audio::set_pre_speech_buffer_size,
            audio::reset_audio_settings,
            audio::get_vad_status,
            audio::debug_audio_devices,
            audio::test_audio_levels,
            activate::activate_license_api,
            activate::mask_license_key_cmd,
            activate::get_checkout_url,
            activate::secure_storage_save,
            activate::secure_storage_get,
            activate::secure_storage_remove,
            api::transcribe_audio,
            api::chat_stream,
            api::check_license_status
        ])
        .setup(|app| {
            // Setup main window positioning
            window::setup_main_window(app).expect("Failed to setup main window");
            
            // Setup global shortcuts
            if let Err(e) = shortcuts::setup_global_shortcuts(app.handle()) {
                eprintln!("Failed to setup global shortcuts: {}", e);
            }
            
            // Apply macOS vibrancy effect and rounded corners
            #[cfg(target_os = "macos")]
            {
                use tauri::Manager;
                use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial, NSVisualEffectState};
                
                if let Some(window) = app.get_webview_window("main") {
                    apply_vibrancy(&window, NSVisualEffectMaterial::HudWindow, Some(NSVisualEffectState::Active), None)
                        .expect("Failed to apply vibrancy effect");
                    
                    // Set rounded corners (macOS 11+) - temporarily disabled due to panic
                    // if let Ok(ns_window) = window.ns_window() {
                    //     unsafe {
                    //         use objc::{msg_send, sel, sel_impl};
                    //         use objc::runtime::Object;
                    //         
                    //         let corner_radius: f64 = 20.0; // 20px radius
                    //         let ns_window_obj = ns_window as *const Object;
                    //         let _: () = msg_send![ns_window_obj, setCornerRadius: corner_radius];
                    //     }
                    // }
                }
            }
            
            Ok(())
        });

    // Add macOS-specific permissions plugin
    #[cfg(target_os = "macos")]
    {
        builder = builder.plugin(tauri_plugin_macos_permissions::init());
    }

    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

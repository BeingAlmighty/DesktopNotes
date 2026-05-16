#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod workerw;

use tauri::{CustomMenuItem, SystemTray, SystemTrayMenu, SystemTrayMenuItem, SystemTrayEvent, Manager};
use std::fs;
use tauri::api::path::app_data_dir;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::Foundation::POINT;

#[derive(serde::Deserialize, Clone)]
struct Region {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[tauri::command]
fn update_regions(
    regions: Vec<Region>,
    state: tauri::State<'_, Arc<Mutex<Vec<Region>>>>,
) {
    let mut st = state.lock().unwrap();
    *st = regions;
}

#[tauri::command]
fn init_app(app_handle: tauri::AppHandle) -> Result<(), String> {
    if let Some(app_dir) = app_data_dir(&app_handle.config()) {
        if !app_dir.exists() {
            fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn main() {
    let quit = CustomMenuItem::new("quit".to_string(), "Quit");
    let hide = CustomMenuItem::new("hide".to_string(), "Hide Notes");
    let show = CustomMenuItem::new("show".to_string(), "Show Notes");
    
    let tray_menu = SystemTrayMenu::new()
        .add_item(show)
        .add_item(hide)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit);
        
    let system_tray = SystemTray::new().with_menu(tray_menu);

    let regions_state: Arc<Mutex<Vec<Region>>> = Arc::new(Mutex::new(Vec::new()));
    let regions_state_clone = regions_state.clone();

    tauri::Builder::default()
        .manage(regions_state)
        .system_tray(system_tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::MenuItemClick { id, .. } => {
                let window = app.get_window("main").unwrap();
                match id.as_str() {
                    "quit" => {
                        std::process::exit(0);
                    }
                    "hide" => {
                        window.hide().unwrap();
                    }
                    "show" => {
                        window.show().unwrap();
                    }
                    _ => {}
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![update_regions, init_app])
        .setup(move |app| {
            let window = app.get_window("main").unwrap();
            
            let w_init = window.clone();
            thread::spawn(move || {
                let is_startup = std::env::args().any(|arg| arg == "--startup");
                if is_startup {
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
                
                if let Ok(Some(monitor)) = w_init.current_monitor() {
                    let size = monitor.size();
                    let _ = w_init.set_size(tauri::Size::Physical(*size));
                    let _ = w_init.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x: 0, y: 0 }));
                }
                
                let hwnd = w_init.hwnd().unwrap().0;
                workerw::attach_to_desktop(hwnd);
                
                w_init.show().unwrap();
            });

            let w = window.clone();
            thread::spawn(move || {
                let mut currently_ignoring = false;
                loop {
                    thread::sleep(Duration::from_millis(50));
                    
                    let mut pt = POINT::default();
                    unsafe {
                        let _ = GetCursorPos(&mut pt);
                    }

                    let regs = regions_state_clone.lock().unwrap().clone();
                    let scale_factor = w.scale_factor().unwrap_or(1.0);
                    
                    let mut in_note = false;
                    for r in regs {
                        let rx = r.x * scale_factor;
                        let ry = r.y * scale_factor;
                        let rw = r.width * scale_factor;
                        let rh = r.height * scale_factor;

                        if (pt.x as f64) >= rx && (pt.x as f64) <= (rx + rw) &&
                           (pt.y as f64) >= ry && (pt.y as f64) <= (ry + rh) {
                            in_note = true;
                            break;
                        }
                    }

                    if in_note && currently_ignoring {
                        let _ = w.set_ignore_cursor_events(false);
                        currently_ignoring = false;
                    } else if !in_note && !currently_ignoring {
                        let _ = w.set_ignore_cursor_events(true);
                        currently_ignoring = true;
                    }
                }
            });
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

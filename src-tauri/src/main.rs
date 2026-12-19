#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod model;
mod platform;
mod server;
mod util;

use model::{Item, Shared};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::{LogicalSize, Manager, PhysicalPosition, PhysicalSize, State};

const DOCK_BUBBLE: u32 = 52;
const DOCK_PANEL_WIDTH: u32 = 352;
const FULL_MIN_WIDTH: u32 = 420;
const FULL_MIN_HEIGHT: u32 = 400;

#[derive(Clone)]
struct DockSaved {
    inner: PhysicalSize<u32>,
    position: PhysicalPosition<i32>,
    monitor_position: PhysicalPosition<i32>,
    monitor_size: PhysicalSize<u32>,
    bubble_y: i32,
}

static DOCK_SAVED: OnceLock<Mutex<Option<DockSaved>>> = OnceLock::new();

fn dock_saved() -> &'static Mutex<Option<DockSaved>> {
    DOCK_SAVED.get_or_init(|| Mutex::new(None))
}

fn fit_window(window: &tauri::WebviewWindow) {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let scale = monitor.scale_factor();
        let logical = monitor.size().to_logical::<f64>(scale);
        let width = (logical.width - 110.0).clamp(420.0, 1140.0);
        let height = (logical.height - 110.0).clamp(400.0, 780.0);
        let _ = window.set_size(LogicalSize::new(width, height));
        let _ = window.center();
    }
    let _ = window.show();
}

#[tauri::command]
fn dock_if_near_edge(window: tauri::WebviewWindow) -> Result<bool, String> {
    let inner = window.inner_size().map_err(|e| e.to_string())?;
    let outer = window.outer_size().map_err(|e| e.to_string())?;
    let position = window.outer_position().map_err(|e| e.to_string())?;
    let monitor = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no monitor".to_string())?;
    let mp = monitor.position();
    let ms = monitor.size();
    let screen_right = mp.x + ms.width as i32;
    let window_right = position.x + outer.width as i32;
    if (screen_right - window_right).abs() > 32 || outer.width < FULL_MIN_WIDTH {
        return Ok(false);
    }
    if dock_saved().lock().unwrap().is_some() {
        return Ok(true);
    }

    let bubble_y = (position.y + (outer.height as i32 / 2) - (DOCK_BUBBLE as i32 / 2))
        .clamp(mp.y + 42, mp.y + ms.height as i32 - 42 - DOCK_BUBBLE as i32);
    let saved = DockSaved {
        inner,
        position,
        monitor_position: *mp,
        monitor_size: *ms,
        bubble_y,
    };
    *dock_saved().lock().unwrap() = Some(saved);

    window
        .set_min_size(Some(PhysicalSize::new(DOCK_BUBBLE, DOCK_BUBBLE)))
        .map_err(|e| e.to_string())?;
    window.set_resizable(false).map_err(|e| e.to_string())?;
    window.set_decorations(false).map_err(|e| e.to_string())?;
    let _ = window.set_shadow(false);
    window.set_always_on_top(true).map_err(|e| e.to_string())?;
    window.set_skip_taskbar(true).map_err(|e| e.to_string())?;
    window
        .set_size(PhysicalSize::new(DOCK_BUBBLE, DOCK_BUBBLE))
        .map_err(|e| e.to_string())?;
    window
        .set_position(PhysicalPosition::new(screen_right - DOCK_BUBBLE as i32, bubble_y))
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
fn expand_dock_window(window: tauri::WebviewWindow) -> Result<(), String> {
    let saved = dock_saved()
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "not docked".to_string())?;
    let screen_right = saved.monitor_position.x + saved.monitor_size.width as i32;
    let screen_bottom = saved.monitor_position.y + saved.monitor_size.height as i32;
    let panel_width = DOCK_PANEL_WIDTH
        .min(saved.monitor_size.width.saturating_sub(24))
        .max(260);
    let panel_height = saved
        .monitor_size
        .height
        .saturating_sub(80)
        .clamp(320, 640)
        .min(saved.monitor_size.height.saturating_sub(24));
    let x = screen_right - panel_width as i32;
    let desired_y = saved.bubble_y + (DOCK_BUBBLE as i32 / 2) - (panel_height as i32 / 2);
    let max_y = (screen_bottom - 20 - panel_height as i32)
        .max(saved.monitor_position.y + 20);
    let y = desired_y.clamp(saved.monitor_position.y + 20, max_y);
    window
        .set_size(PhysicalSize::new(panel_width, panel_height))
        .map_err(|e| e.to_string())?;
    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn collapse_dock_window(window: tauri::WebviewWindow) -> Result<(), String> {
    let saved = dock_saved()
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "not docked".to_string())?;
    let screen_right = saved.monitor_position.x + saved.monitor_size.width as i32;
    window
        .set_size(PhysicalSize::new(DOCK_BUBBLE, DOCK_BUBBLE))
        .map_err(|e| e.to_string())?;
    window
        .set_position(PhysicalPosition::new(screen_right - DOCK_BUBBLE as i32, saved.bubble_y))
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn restore_window_from_dock(window: tauri::WebviewWindow) -> Result<(), String> {
    let saved = dock_saved()
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "not docked".to_string())?;
    window
        .set_min_size(Some(PhysicalSize::new(FULL_MIN_WIDTH, FULL_MIN_HEIGHT)))
        .map_err(|e| e.to_string())?;
    window.set_resizable(true).map_err(|e| e.to_string())?;
    window.set_decorations(true).map_err(|e| e.to_string())?;
    let _ = window.set_shadow(true);
    window.set_always_on_top(false).map_err(|e| e.to_string())?;
    window.set_skip_taskbar(false).map_err(|e| e.to_string())?;
    window.set_size(saved.inner).map_err(|e| e.to_string())?;
    window.set_position(saved.position).map_err(|e| e.to_string())?;
    let _ = window.set_focus();
    *dock_saved().lock().unwrap() = None;
    Ok(())
}

#[tauri::command]
fn get_state(shared: State<'_, Arc<Shared>>) -> serde_json::Value {
    shared.state_json()
}

#[tauri::command]
fn refresh_net(shared: State<'_, Arc<Shared>>) -> serde_json::Value {
    let ips = util::lan_ips();
    serde_json::json!({
        "urls": shared.urls_from(&ips),
        "lan": ips.first(),
        "port": shared.port
    })
}

#[tauri::command]
fn add_paths(paths: Vec<String>, shared: State<'_, Arc<Shared>>) -> Vec<Item> {
    let mut added = Vec::new();
    for p in paths {
        let path = std::path::PathBuf::from(&p);
        if !path.is_file() {
            continue;
        }
        let duplicate = {
            let outbox = shared.outbox.lock().unwrap();
            outbox.iter().any(|item| item.path.eq_ignore_ascii_case(&p))
        };
        if duplicate {
            continue;
        }
        let item = shared.item_from_path(path.as_path(), "desktop");
        shared.outbox.lock().unwrap().insert(0, item.clone());
        added.push(item);
    }
    if !added.is_empty() {
        shared.emit("outbox://change", true);
    }
    added
}

#[tauri::command]
fn remove_item(id: String, list: String, shared: State<'_, Arc<Shared>>) -> bool {
    let mut guard = if list == "inbox" {
        shared.inbox.lock().unwrap()
    } else {
        shared.outbox.lock().unwrap()
    };
    let before = guard.len();
    guard.retain(|item| item.id != id);
    let changed = guard.len() != before;
    drop(guard);
    if changed {
        shared.emit(if list == "inbox" { "inbox://change" } else { "outbox://change" }, true);
    }
    changed
}

#[tauri::command]
fn clear_list(list: String, shared: State<'_, Arc<Shared>>) -> bool {
    if list == "inbox" {
        shared.inbox.lock().unwrap().clear();
        shared.emit("inbox://change", true);
    } else {
        shared.outbox.lock().unwrap().clear();
        shared.emit("outbox://change", true);
    }
    true
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    platform::open_path(&path)
}

#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    platform::reveal_path(&path)
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    platform::open_folder(&path)
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    platform::copy_text(&text)
}

#[tauri::command]
fn open_firewall() -> Result<String, String> {
    platform::open_firewall()
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    if !platform::single_instance() {
        platform::focus_existing_window();
        return;
    }
    platform::prepare_webview_data();

    let shared = Shared::boot();
    if std::env::var("STARDROP_HEADLESS").ok().as_deref() == Some("1") {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    }

    tauri::Builder::default()
        .manage(shared.clone())
        .setup(move |app| {
            shared.set_app(app.handle().clone());
            if let Some(window) = app.get_webview_window("main") {
                fit_window(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            refresh_net,
            add_paths,
            remove_item,
            clear_list,
            open_path,
            reveal_path,
            open_folder,
            copy_text,
            open_firewall,
            quit_app,
            dock_if_near_edge,
            expand_dock_window,
            collapse_dock_window,
            restore_window_from_dock
        ])
        .run(tauri::generate_context!())
        .expect("StarDrop failed to start");
}

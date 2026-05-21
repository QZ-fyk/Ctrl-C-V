mod cleanup;
mod clipboard;
mod db;
mod formats;
mod settings;
mod startup;
mod win_ffi;

use db::Database;
use settings::AppSettings;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use tauri::{Emitter, Manager};

struct AppState {
    db: Arc<Database>,
    app_data: std::path::PathBuf,
    retention_days: Arc<AtomicI64>,
}

// ── Tauri Commands ──

#[tauri::command]
fn get_items(state: tauri::State<AppState>, search: Option<String>) -> Result<Vec<db::ClipItem>, String> {
    state.db.get_items(search.as_deref())
}

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> Result<AppSettings, String> {
    Ok(settings::load(&state.app_data))
}

#[tauri::command]
fn update_settings(state: tauri::State<AppState>, settings: AppSettings) -> Result<(), String> {
    state.retention_days.store(settings.retention_days, Ordering::Relaxed);
    startup::set_autostart(settings.launch_at_startup)?;
    settings::save(&state.app_data, &settings)
}

#[tauri::command]
fn restore_clipboard(state: tauri::State<AppState>, id: i64) -> Result<(), String> {
    let items = state.db.get_items(None)?;
    let item = items.into_iter().find(|it| it.id == id).ok_or("Item not found")?;

    clipboard::set_suppress(true);
    do_restore(&item);
    std::thread::sleep(std::time::Duration::from_millis(150));
    clipboard::set_suppress(false);
    Ok(())
}

#[tauri::command]
fn toggle_pin(state: tauri::State<AppState>, id: i64) -> Result<bool, String> {
    state.db.toggle_pin(id)
}

#[tauri::command]
fn delete_item(state: tauri::State<AppState>, id: i64) -> Result<(), String> {
    state.db.delete_item(id)
}

#[tauri::command]
fn update_note(state: tauri::State<AppState>, id: i64, note: String) -> Result<(), String> {
    state.db.update_note(id, &note)
}

#[tauri::command]
fn toggle_keep_forever(state: tauri::State<AppState>, id: i64) -> Result<bool, String> {
    state.db.toggle_keep_forever(id)
}

#[tauri::command]
fn exit_app() {
    std::process::exit(0);
}

#[tauri::command]
fn hide_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.hide().map_err(|e| e.to_string())
    } else {
        Err("window not found".into())
    }
}

// ── Clipboard restore ──

#[cfg(windows)]
fn do_restore(item: &db::ClipItem) {
    use win_ffi::*;

    unsafe {
        if !formats::open_clipboard() {
            return;
        }
        EmptyClipboard();

        match item.content_type {
            0 | 1 => {
                if let Some(ref text) = item.plain_text {
                    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
                    let bytes = wide.len() * 2;
                    let hg = GlobalAlloc(GMEM_MOVEABLE, bytes);
                    if hg != 0 {
                        let ptr = GlobalLock(hg);
                        if !ptr.is_null() {
                            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr as *mut u16, wide.len());
                            GlobalUnlock(hg);
                            SetClipboardData(CF_UNICODETEXT, hg);
                        }
                    }
                }
                if item.content_type == 1 {
                    if let Some(ref html) = item.rich_text {
                        let fname = to_wide("HTML Format");
                        let format = RegisterClipboardFormatW(fname.as_ptr());
                        if format != 0 {
                            let bytes = html.as_bytes();
                            let hg = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
                            if hg != 0 {
                                let ptr = GlobalLock(hg);
                                if !ptr.is_null() {
                                    std::ptr::copy_nonoverlapping(
                                        bytes.as_ptr(),
                                        ptr as *mut u8,
                                        bytes.len(),
                                    );
                                    GlobalUnlock(hg);
                                    SetClipboardData(format, hg);
                                }
                            }
                        }
                    }
                }
            }
            2 => {
                if let Some(ref path) = item.image_path {
                    if let Ok(data) = std::fs::read(path) {
                        if let Ok(img) = image::load_from_memory(&data) {
                            let rgba = img.to_rgba8();
                            let (w, h) = rgba.dimensions();
                            let row_size = w as usize * 4;
                            let mut dib = Vec::with_capacity(40 + row_size * h as usize);

                            dib.extend_from_slice(&40u32.to_le_bytes());
                            dib.extend_from_slice(&(w as i32).to_le_bytes());
                            dib.extend_from_slice(&(h as i32).to_le_bytes());
                            dib.extend_from_slice(&1u16.to_le_bytes());
                            dib.extend_from_slice(&32u16.to_le_bytes());
                            dib.extend_from_slice(&0u32.to_le_bytes());
                            dib.extend_from_slice(&(row_size as u32 * h).to_le_bytes());
                            dib.extend_from_slice(&0i32.to_le_bytes());
                            dib.extend_from_slice(&0i32.to_le_bytes());
                            dib.extend_from_slice(&0u32.to_le_bytes());
                            dib.extend_from_slice(&0u32.to_le_bytes());

                            for y in (0..h).rev() {
                                for x in 0..w {
                                    let p = rgba.get_pixel(x, y);
                                    dib.push(p[2]);
                                    dib.push(p[1]);
                                    dib.push(p[0]);
                                    dib.push(p[3]);
                                }
                            }

                            let hg = GlobalAlloc(GMEM_MOVEABLE, dib.len());
                            if hg != 0 {
                                let ptr = GlobalLock(hg);
                                if !ptr.is_null() {
                                    std::ptr::copy_nonoverlapping(
                                        dib.as_ptr(),
                                        ptr as *mut u8,
                                        dib.len(),
                                    );
                                    GlobalUnlock(hg);
                                    SetClipboardData(CF_DIB, hg);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        formats::close_clipboard();
    }
}

#[cfg(not(windows))]
fn do_restore(_item: &db::ClipItem) {}

// ── Clipboard capture ──

fn process_clipboard(db: &Database) {
    #[cfg(windows)]
    unsafe {
        use win_ffi::*;

        if !formats::open_clipboard() {
            return;
        }

        let plain_text = formats::get_plain_text();
        let html = formats::get_html();
        let is_image = IsClipboardFormatAvailable(CF_DIB) != 0;

        formats::close_clipboard();

        if plain_text.is_none() && !is_image {
            return;
        }

        let content_hash = formats::hash_content(plain_text.as_deref(), html.as_deref(), None);

        if let Ok(Some(last)) = db.get_last_hash() {
            if last == content_hash {
                return;
            }
        }

        let now = chrono::Utc::now()
            .format("%Y-%m-%dT%H:%M:%S")
            .to_string();

        if is_image && plain_text.is_none() {
            let id = match db.insert(
                &formats::ClipContent {
                    plain_text: None,
                    rich_text: None,
                    image_path: None,
                    thumb_path: None,
                },
                2,
                &content_hash,
                &now,
            ) {
                Ok(id) => id,
                Err(_) => return,
            };

            if formats::open_clipboard() {
                if let Some((img, thumb)) = formats::get_bitmap_png(&db.images_dir, id) {
                    if let Ok(conn) = db.conn.lock() {
                        let _ = conn.execute(
                            "UPDATE clipboard_items SET image_path=?1, thumb_path=?2 WHERE id=?3",
                            rusqlite::params![img, thumb, id],
                        );
                    }
                }
                formats::close_clipboard();
            }
        } else if let Some(ref text) = plain_text {
            let content_type = if html.is_some() { 1 } else { 0 };
            let _ = db.insert(
                &formats::ClipContent {
                    plain_text: Some(text.clone()),
                    rich_text: html,
                    image_path: None,
                    thumb_path: None,
                },
                content_type,
                &content_hash,
                &now,
            );
        }
    }
}

// ── App entry ──

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            get_items,
            get_settings,
            update_settings,
            restore_clipboard,
            toggle_pin,
            delete_item,
            update_note,
            toggle_keep_forever,
            exit_app,
            hide_window,
        ])
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| {
                    let home = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
                    std::path::PathBuf::from(home).join("Ctrl C & V")
                });

            let app_settings = settings::load(&app_data);
            let retention = Arc::new(AtomicI64::new(app_settings.retention_days));

            let db = Arc::new(Database::new(&app_data)?);
            app.manage(AppState {
                db: db.clone(),
                app_data: app_data.clone(),
                retention_days: retention.clone(),
            });

            if app_settings.retention_days > 0 {
                let _ = db.cleanup_expired(app_settings.retention_days);
            }

            // ── System tray ──
            {
                use tauri::menu::{MenuBuilder, MenuItemBuilder};
                use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

                let show_item = MenuItemBuilder::with_id("show", "显示/隐藏窗口").build(app)?;
                let exit_item = MenuItemBuilder::with_id("exit", "退出").build(app)?;
                let menu = MenuBuilder::new(app)
                    .item(&show_item)
                    .separator()
                    .item(&exit_item)
                    .build()?;

                let handle = app.handle().clone();
                let _tray = TrayIconBuilder::new()
                    .icon(app.default_window_icon().unwrap().clone())
                    .tooltip("Ctrl C & V")
                    .menu(&menu)
                    .show_menu_on_left_click(false)
                    .on_menu_event(move |_app, event| match event.id().as_ref() {
                        "show" => {
                            if let Some(w) = handle.get_webview_window("main") {
                                if w.is_visible().unwrap_or(false) {
                                    let _ = w.hide();
                                } else {
                                    let _ = w.show();
                                    let _ = w.set_focus();
                                }
                            }
                        }
                        "exit" => {
                            std::process::exit(0);
                        }
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            if let Some(w) = tray.app_handle().get_webview_window("main") {
                                if w.is_visible().unwrap_or(false) {
                                    let _ = w.hide();
                                } else {
                                    let _ = w.show();
                                    let _ = w.set_focus();
                                }
                            }
                        }
                    })
                    .build(app)?;
            }

            // ── Clipboard listener ──
            #[cfg(windows)]
            {
                let (tx, rx) = std::sync::mpsc::channel::<()>();
                clipboard::set_tx(tx);
                clipboard::start_listener();

                let db_listener = db.clone();
                let app_handle = app.handle().clone();

                std::thread::spawn(move || {
                    for () in rx {
                        process_clipboard(&db_listener);
                        let _ = app_handle.emit("clipboard-updated", ());
                    }
                });
            }

            let db_cleanup = db.clone();
            cleanup::start_cleanup_timer(db_cleanup, retention);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

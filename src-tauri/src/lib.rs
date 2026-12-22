mod mobile_html;
mod network;
mod server;
mod util;

use network::{list_interfaces, pick_default_ip, NetInterface};
use server::{start_server, ServerState, SharedFile};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Mutex;
use util::{classify_file, default_save_dir, generate_token, render_qr_svg, sanitize_filename, temp_paste_dir};
use uuid::Uuid;

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AppSnapshot {
    mode: String,
    port: u16,
    interfaces: Vec<NetInterface>,
    selected_ip: String,
    url: String,
    qr_svg: String,
    files: Vec<SharedFile>,
    total_size: u64,
    save_dir: String,
    server_error: Option<String>,
}

struct PendingBatch {
    paths: Vec<String>,
    scheduled: bool,
}

struct AppData {
    server: ServerState,
    port: Arc<Mutex<u16>>,
    server_error: Arc<Mutex<Option<String>>>,
    selected_ip: Arc<Mutex<String>>,
    mode: Arc<Mutex<String>>,
    pending_batch: Arc<Mutex<PendingBatch>>,
}

impl AppData {
    async fn snapshot(&self) -> AppSnapshot {
        let interfaces = list_interfaces();
        let mut selected_ip = self.selected_ip.lock().await;
        if selected_ip.is_empty()
            || (!interfaces.is_empty() && !interfaces.iter().any(|i| i.ip == *selected_ip))
        {
            *selected_ip = pick_default_ip(&interfaces);
        }
        let ip = selected_ip.clone();
        drop(selected_ip);

        let port = *self.port.lock().await;
        let token = self.server.token.read().await.clone();
        let url = format!("http://{ip}:{port}/s/{token}");
        let qr_svg = render_qr_svg(&url);
        let files = self.server.files.read().await.clone();
        let total_size = files.iter().map(|f| f.size).sum();
        let save_dir = self.server.save_dir.read().await.to_string_lossy().to_string();
        let mode = self.mode.lock().await.clone();
        let server_error = self.server_error.lock().await.clone();

        AppSnapshot {
            mode,
            port,
            interfaces,
            selected_ip: ip,
            url,
            qr_svg,
            files,
            total_size,
            save_dir,
            server_error,
        }
    }

    async fn add_paths_internal(&self, paths: Vec<String>) -> usize {
        let mut added = 0usize;
        let mut files = self.server.files.write().await;
        let existing: HashSet<String> = files.iter().map(|f| f.path.to_lowercase()).collect();
        let mut seen = existing;

        for raw in paths {
            let trimmed = raw.trim().trim_matches('"');
            if trimmed.is_empty() {
                continue;
            }
            let p = PathBuf::from(trimmed);
            if !p.is_file() {
                continue;
            }
            let canonical_str = p
                .canonicalize()
                .map(|c| {
                    let s = c.to_string_lossy().to_string();
                    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
                })
                .unwrap_or_else(|_| p.to_string_lossy().to_string());

            if !seen.insert(canonical_str.to_lowercase()) {
                continue;
            }

            let Ok(meta) = std::fs::metadata(&canonical_str) else {
                continue;
            };
            let name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("file")
                .to_string();
            let (kind, mime) = classify_file(Path::new(&canonical_str));

            files.push(SharedFile {
                id: Uuid::new_v4().simple().to_string(),
                name,
                path: canonical_str,
                size: meta.len(),
                kind: kind.to_string(),
                mime,
                is_temp: false,
            });
            added += 1;
        }
        added
    }

    async fn clear_session_files_and_rotate(&self) {
        let temp_paths: Vec<String> = {
            let mut files = self.server.files.write().await;
            let temps = files
                .iter()
                .filter(|f| f.is_temp)
                .map(|f| f.path.clone())
                .collect();
            files.clear();
            temps
        };
        for p in temp_paths {
            let _ = std::fs::remove_file(p);
        }
        let mut token = self.server.token.write().await;
        *token = generate_token();
    }
}

fn cleanup_all_temp_pastes() {
    let dir = temp_paste_dir();
    if dir.exists() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn extract_file_args<I: IntoIterator<Item = String>>(args: I) -> Vec<String> {
    args.into_iter()
        .skip(1)
        .filter(|a| !a.starts_with('-') && Path::new(a.trim_matches('"')).is_file())
        .collect()
}

fn show_and_focus_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn queue_explorer_batch(app: &AppHandle, incoming: Vec<String>) {
    if incoming.is_empty() {
        show_and_focus_main(app);
        return;
    }
    let handle = app.clone();
    let data = app.state::<AppData>();
    let pending = data.pending_batch.clone();
    let server_files = data.server.files.clone();
    let mode = data.mode.clone();

    tauri::async_runtime::spawn(async move {
        let should_schedule = {
            let mut guard = pending.lock().await;
            guard.paths.extend(incoming);
            if !guard.scheduled {
                guard.scheduled = true;
                true
            } else {
                false
            }
        };

        if !should_schedule {
            return;
        }

        // Wait briefly so multi-select invocations from Windows Explorer merge into one QR
        tokio::time::sleep(std::time::Duration::from_millis(220)).await;

        let batch = {
            let mut guard = pending.lock().await;
            guard.scheduled = false;
            std::mem::take(&mut guard.paths)
        };

        if batch.is_empty() {
            return;
        }

        let _ = server_files; // Keep access via state
        let state = handle.state::<AppData>();
        let added = state.add_paths_internal(batch).await;
        if added > 0 {
            *mode.lock().await = "send".to_string();
        }
        let snap = state.snapshot().await;
        let _ = handle.emit("state-updated", snap);
        show_and_focus_main(&handle);
    });
}

#[tauri::command]
async fn get_state(state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn set_mode(mode: String, state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    let normalized = if mode == "receive" { "receive" } else { "send" };
    *state.mode.lock().await = normalized.to_string();
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn select_ip(ip: String, state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    *state.selected_ip.lock().await = ip;
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn add_files(paths: Vec<String>, state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    let added = state.add_paths_internal(paths).await;
    if added > 0 {
        *state.mode.lock().await = "send".to_string();
    }
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn add_pasted_image(
    bytes: Vec<u8>,
    filename: Option<String>,
    state: State<'_, AppData>,
) -> Result<AppSnapshot, String> {
    if bytes.is_empty() {
        return Err("Буфер обмена пуст".to_string());
    }
    let dir = temp_paste_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Ошибка временной папки: {e}"))?;

    let raw_name = filename.unwrap_or_else(|| "Скриншот.png".to_string());
    let clean_name = sanitize_filename(&raw_name);
    let temp_name = format!("{}_{}", &Uuid::new_v4().simple().to_string()[..8], clean_name);
    let path = dir.join(temp_name);
    std::fs::write(&path, &bytes).map_err(|e| format!("Ошибка сохранения изображения: {e}"))?;

    let (kind, mime) = classify_file(&path);
    let size = bytes.len() as u64;

    {
        let mut files = state.server.files.write().await;
        files.push(SharedFile {
            id: Uuid::new_v4().simple().to_string(),
            name: clean_name,
            path: path.to_string_lossy().to_string(),
            size,
            kind: kind.to_string(),
            mime,
            is_temp: true,
        });
    }
    *state.mode.lock().await = "send".to_string();
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn remove_file(id: String, state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    let removed_temp = {
        let mut files = state.server.files.write().await;
        if let Some(pos) = files.iter().position(|f| f.id == id) {
            let f = files.remove(pos);
            if f.is_temp {
                Some(f.path)
            } else {
                None
            }
        } else {
            None
        }
    };
    if let Some(p) = removed_temp {
        let _ = std::fs::remove_file(p);
    }
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn clear_files(state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    state.clear_session_files_and_rotate().await;
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn rotate_token(state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    let mut token = state.server.token.write().await;
    *token = generate_token();
    drop(token);
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn pick_files(app: AppHandle, state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Выберите фото, видео или файлы")
        .pick_files(move |selected| {
            let _ = tx.send(selected);
        });

    if let Ok(Some(list)) = rx.await {
        let paths: Vec<String> = list
            .into_iter()
            .filter_map(|fp| fp.into_path().ok().map(|p| p.to_string_lossy().to_string()))
            .collect();
        let added = state.add_paths_internal(paths).await;
        if added > 0 {
            *state.mode.lock().await = "send".to_string();
        }
    }
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn pick_save_dir(app: AppHandle, state: State<'_, AppData>) -> Result<AppSnapshot, String> {
    let current = state.server.save_dir.read().await.clone();
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Папка для входящих файлов")
        .set_directory(current)
        .pick_folder(move |selected| {
            let _ = tx.send(selected);
        });

    if let Ok(Some(fp)) = rx.await {
        if let Ok(path) = fp.into_path() {
            let mut dir = state.server.save_dir.write().await;
            *dir = path;
        }
    }
    Ok(state.snapshot().await)
}

#[tauri::command]
async fn open_save_dir(app: AppHandle, state: State<'_, AppData>) -> Result<(), String> {
    let dir = state.server.save_dir.read().await.clone();
    let _ = std::fs::create_dir_all(&dir);
    app.opener()
        .open_path(dir.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| format!("Не удалось открыть папку: {e}"))
}

#[tauri::command]
async fn window_minimize(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.minimize();
    }
    Ok(())
}

#[tauri::command]
async fn window_hide(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    Ok(())
}

#[tauri::command]
async fn window_close_and_exit(app: AppHandle, state: State<'_, AppData>) -> Result<(), String> {
    state.clear_session_files_and_rotate().await;
    cleanup_all_temp_pastes();
    app.exit(0);
    Ok(())
}

pub fn run() {
    let initial_files = extract_file_args(std::env::args());

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            let paths = extract_file_args(args);
            queue_explorer_batch(app, paths);
        }))
        .setup(move |app| {
            let handle = app.handle().clone();
            let token = generate_token();
            let save_dir = default_save_dir();
            let server_state = ServerState::new(token, save_dir, Some(handle.clone()));
            let interfaces = list_interfaces();
            let default_ip = pick_default_ip(&interfaces);

            let app_data = AppData {
                server: server_state.clone(),
                port: Arc::new(Mutex::new(server::DEFAULT_PORT)),
                server_error: Arc::new(Mutex::new(None)),
                selected_ip: Arc::new(Mutex::new(default_ip)),
                mode: Arc::new(Mutex::new("send".to_string())),
                pending_batch: Arc::new(Mutex::new(PendingBatch {
                    paths: Vec::new(),
                    scheduled: false,
                })),
            };
            app.manage(app_data);

            // Start local HTTP server
            let handle_srv = handle.clone();
            tauri::async_runtime::spawn(async move {
                match start_server(server_state).await {
                    Ok(port) => {
                        let st = handle_srv.state::<AppData>();
                        *st.port.lock().await = port;
                        if !initial_files.is_empty() {
                            let _ = st.add_paths_internal(initial_files).await;
                            *st.mode.lock().await = "send".to_string();
                        }
                        let snap = st.snapshot().await;
                        let _ = handle_srv.emit("state-updated", snap);
                    }
                    Err(err) => {
                        let st = handle_srv.state::<AppData>();
                        *st.server_error.lock().await = Some(err);
                        let snap = st.snapshot().await;
                        let _ = handle_srv.emit("state-updated", snap);
                    }
                }
            });

            // Apply native Windows vibrancy (Mica on Win 11, Acrylic fallback)
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                {
                    if window_vibrancy::apply_mica(&window, None).is_err() {
                        let _ = window_vibrancy::apply_acrylic(&window, None);
                    }
                }

                // Listen for native drag & drop to capture full file paths
                let win_handle = handle.clone();
                window.on_window_event(move |event| match event {
                    WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                        let list: Vec<String> = paths
                            .iter()
                            .map(|p| p.to_string_lossy().to_string())
                            .collect();
                        let h = win_handle.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = h.state::<AppData>();
                            let added = st.add_paths_internal(list).await;
                            if added > 0 {
                                *st.mode.lock().await = "send".to_string();
                            }
                            let snap = st.snapshot().await;
                            let _ = h.emit("state-updated", snap);
                        });
                    }
                    WindowEvent::CloseRequested { .. } => {
                        cleanup_all_temp_pastes();
                    }
                    _ => {}
                });
            }

            // System tray
            let show_item = MenuItem::with_id(app, "show", "Открыть QRDrop", true, None::<&str>)?;
            let folder_item =
                MenuItem::with_id(app, "folder", "Открыть папку загрузок", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &folder_item, &sep, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("QRDrop")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => show_and_focus_main(app),
                    "folder" => {
                        let h = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = h.state::<AppData>();
                            let dir = st.server.save_dir.read().await.clone();
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = h
                                .opener()
                                .open_path(dir.to_string_lossy().to_string(), None::<&str>);
                        });
                    }
                    "quit" => {
                        cleanup_all_temp_pastes();
                        app.exit(0);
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
                        show_and_focus_main(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _tray = tray_builder.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            set_mode,
            select_ip,
            add_files,
            add_pasted_image,
            remove_file,
            clear_files,
            rotate_token,
            pick_files,
            pick_save_dir,
            open_save_dir,
            window_minimize,
            window_hide,
            window_close_and_exit
        ])
        .run(tauri::generate_context!())
        .expect("error while running QRDrop");
}

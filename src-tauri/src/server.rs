use crate::mobile_html::MOBILE_HTML;
use crate::util::{
    ascii_fallback_filename, parse_range_header, part_path_for, sanitize_filename, unique_dest_path,
};
use axum::body::Body;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use crc32fast::Hasher;
use futures_util::StreamExt;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::SeekFrom;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{Mutex, RwLock};
use tokio_util::io::ReaderStream;

pub const DEFAULT_PORT: u16 = 48765;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedFile {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub kind: String,
    pub mime: String,
    pub is_temp: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicFileInfo {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub kind: String,
    pub mime: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfoResponse {
    pub files: Vec<PublicFileInfo>,
    pub total_size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadProgressEvent {
    pub client_id: String,
    pub file_name: String,
    pub saved_name: String,
    pub received: u64,
    pub total: u64,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Clone)]
pub struct ServerState {
    pub token: Arc<RwLock<String>>,
    pub files: Arc<RwLock<Vec<SharedFile>>>,
    pub save_dir: Arc<RwLock<PathBuf>>,
    pub dest_lock: Arc<Mutex<()>>,
    pub app_handle: Option<AppHandle>,
}

impl ServerState {
    pub fn new(token: String, save_dir: PathBuf, app_handle: Option<AppHandle>) -> Self {
        Self {
            token: Arc::new(RwLock::new(token)),
            files: Arc::new(RwLock::new(Vec::new())),
            save_dir: Arc::new(RwLock::new(save_dir)),
            dest_lock: Arc::new(Mutex::new(())),
            app_handle,
        }
    }

    async fn check_token(&self, provided: &str) -> bool {
        let current = self.token.read().await;
        !current.is_empty() && constant_time_eq(current.as_bytes(), provided.as_bytes())
    }

    fn emit_upload(&self, evt: UploadProgressEvent) {
        if let Some(app) = &self.app_handle {
            let _ = app.emit("upload-progress", evt);
        }
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn build_router(state: ServerState) -> Router {
    Router::new()
        .route("/s/{token}", get(mobile_page_handler))
        .route("/s/{token}/api/info", get(info_handler))
        .route("/s/{token}/file/{id}", get(file_handler))
        .route("/s/{token}/zip", get(zip_handler))
        .route("/s/{token}/upload", post(upload_handler))
        .route("/favicon.ico", get(|| async { StatusCode::NO_CONTENT }))
        .with_state(state)
}

pub async fn start_server(state: ServerState) -> Result<u16, String> {
    let preferred = SocketAddr::from(([0, 0, 0, 0], DEFAULT_PORT));
    let listener = match TcpListener::bind(preferred).await {
        Ok(l) => l,
        Err(_) => TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], 0)))
            .await
            .map_err(|e| format!("Не удалось запустить локальный сервер: {e}"))?,
    };

    let port = listener
        .local_addr()
        .map_err(|e| format!("Не удалось определить порт: {e}"))?
        .port();

    let app = build_router(state);
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    Ok(port)
}

async fn mobile_page_handler(
    AxumPath(token): AxumPath<String>,
    State(state): State<ServerState>,
) -> Response {
    if !state.check_token(&token).await {
        return (
            StatusCode::NOT_FOUND,
            Html("<!doctype html><html lang='ru'><head><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'><title>QRDrop</title><style>body{font-family:-apple-system,system-ui,sans-serif;display:grid;place-items:center;min-height:100vh;margin:0;padding:24px;text-align:center;background:#f5f5f7;color:#1d1d1f}@media(prefers-color-scheme:dark){body{background:#111113;color:#f5f5f7}}.c{max-width:340px;padding:28px 24px;border-radius:22px;background:rgba(128,128,128,.1)}</style></head><body><div class='c'><h2>Ссылка устарела</h2><p>Отсканируйте новый QR-код в окне QRDrop на компьютере.</p></div></body></html>"),
        )
            .into_response();
    }

    (
        StatusCode::OK,
        [(CACHE_CONTROL, "no-store")],
        Html(MOBILE_HTML),
    )
        .into_response()
}

async fn info_handler(
    AxumPath(token): AxumPath<String>,
    State(state): State<ServerState>,
) -> Response {
    if !state.check_token(&token).await {
        return StatusCode::NOT_FOUND.into_response();
    }

    let files = state.files.read().await;
    let total_size = files.iter().map(|f| f.size).sum();
    let list: Vec<PublicFileInfo> = files
        .iter()
        .map(|f| PublicFileInfo {
            id: f.id.clone(),
            name: f.name.clone(),
            size: f.size,
            kind: f.kind.clone(),
            mime: f.mime.clone(),
        })
        .collect();

    (
        StatusCode::OK,
        [(CACHE_CONTROL, "no-store")],
        Json(SessionInfoResponse {
            files: list,
            total_size,
        }),
    )
        .into_response()
}

#[derive(Deserialize)]
struct FileQuery {
    download: Option<u8>,
}

fn content_disposition_attachment(filename: &str) -> HeaderValue {
    let ascii = ascii_fallback_filename(filename);
    let encoded = utf8_percent_encode(filename, NON_ALPHANUMERIC).to_string();
    let value = format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}");
    HeaderValue::from_str(&value)
        .unwrap_or_else(|_| HeaderValue::from_static("attachment; filename=\"file\""))
}

async fn file_handler(
    AxumPath((token, id)): AxumPath<(String, String)>,
    Query(query): Query<FileQuery>,
    headers: HeaderMap,
    State(state): State<ServerState>,
) -> Response {
    if !state.check_token(&token).await {
        return StatusCode::NOT_FOUND.into_response();
    }

    let entry = {
        let files = state.files.read().await;
        files.iter().find(|f| f.id == id).cloned()
    };

    let Some(entry) = entry else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let mut file = match File::open(&entry.path).await {
        Ok(f) => f,
        Err(_) => return StatusCode::NOT_FOUND.into_response(),
    };

    let total_len = match file.metadata().await {
        Ok(m) => m.len(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    let range_header = headers
        .get(axum::http::header::RANGE)
        .and_then(|v| v.to_str().ok());

    let mime_header = HeaderValue::from_str(&entry.mime)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));

    if let Some(raw_range) = range_header {
        if let Some((start, end)) = parse_range_header(raw_range, total_len) {
            let chunk_len = end - start + 1;
            if file.seek(SeekFrom::Start(start)).await.is_err() {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
            let limited = file.take(chunk_len);
            let stream = ReaderStream::with_capacity(limited, 64 * 1024);

            let mut resp = Response::new(Body::from_stream(stream));
            *resp.status_mut() = StatusCode::PARTIAL_CONTENT;
            let h = resp.headers_mut();
            h.insert(CONTENT_TYPE, mime_header);
            h.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
            h.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
            if let Ok(v) = HeaderValue::from_str(&format!("bytes {start}-{end}/{total_len}")) {
                h.insert(CONTENT_RANGE, v);
            }
            if let Ok(v) = HeaderValue::from_str(&chunk_len.to_string()) {
                h.insert(CONTENT_LENGTH, v);
            }
            if query.download == Some(1) {
                h.insert(CONTENT_DISPOSITION, content_disposition_attachment(&entry.name));
            }
            return resp;
        } else {
            let mut resp = StatusCode::RANGE_NOT_SATISFIABLE.into_response();
            if let Ok(v) = HeaderValue::from_str(&format!("bytes */{total_len}")) {
                resp.headers_mut().insert(CONTENT_RANGE, v);
            }
            return resp;
        }
    }

    let stream = ReaderStream::with_capacity(file, 64 * 1024);
    let mut resp = Response::new(Body::from_stream(stream));
    *resp.status_mut() = StatusCode::OK;
    let h = resp.headers_mut();
    h.insert(CONTENT_TYPE, mime_header);
    h.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    h.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Ok(v) = HeaderValue::from_str(&total_len.to_string()) {
        h.insert(CONTENT_LENGTH, v);
    }
    if query.download == Some(1) {
        h.insert(CONTENT_DISPOSITION, content_disposition_attachment(&entry.name));
    }
    resp
}

struct ZipEntryMeta {
    name_bytes: Vec<u8>,
    crc32: u32,
    size: u64,
    local_header_offset: u64,
    use_zip64_dd: bool,
}

fn unique_zip_name(raw: &str, used: &mut HashSet<String>) -> String {
    let base = sanitize_filename(raw);
    if used.insert(base.clone()) {
        return base;
    }
    let path = std::path::Path::new(&base);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path.extension().and_then(|s| s.to_str());
    for n in 1..10_000 {
        let candidate = match ext {
            Some(e) if !e.is_empty() => format!("{stem} ({n}).{e}"),
            _ => format!("{stem} ({n})"),
        };
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }
    base
}

/// Streams a valid UTF-8, Stored (zero-compression, full Wi-Fi speed), ZIP64-capable archive.
async fn write_streaming_zip<W: tokio::io::AsyncWrite + Unpin>(
    mut w: W,
    files: Vec<SharedFile>,
) -> Result<(), std::io::Error> {
    const UTF8_AND_DD_FLAGS: u16 = 0x0808; // Bit 3 (data descriptor) + Bit 11 (UTF-8)
    let mut entries: Vec<ZipEntryMeta> = Vec::with_capacity(files.len());
    let mut offset: u64 = 0;
    let mut used_names = HashSet::new();
    let mut buf = vec![0u8; 64 * 1024];

    for item in files {
        let Ok(mut f) = File::open(&item.path).await else {
            continue;
        };
        let Ok(meta) = f.metadata().await else {
            continue;
        };
        let expected_size = meta.len();
        let entry_name = unique_zip_name(&item.name, &mut used_names);
        let name_bytes = entry_name.into_bytes();
        let local_header_offset = offset;
        let use_zip64_dd = expected_size >= u32::MAX as u64;
        let version_needed: u16 = if use_zip64_dd { 45 } else { 20 };

        // Local file header (30 bytes + name)
        let mut lfh = Vec::with_capacity(30 + name_bytes.len());
        lfh.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        lfh.extend_from_slice(&version_needed.to_le_bytes());
        lfh.extend_from_slice(&UTF8_AND_DD_FLAGS.to_le_bytes());
        lfh.extend_from_slice(&0u16.to_le_bytes()); // Compression: Stored (0)
        lfh.extend_from_slice(&0u16.to_le_bytes()); // mod time
        lfh.extend_from_slice(&0x5821u16.to_le_bytes()); // mod date (valid DOS date)
        lfh.extend_from_slice(&0u32.to_le_bytes()); // CRC-32 (in data descriptor)
        lfh.extend_from_slice(&0u32.to_le_bytes()); // compressed size (in DD)
        lfh.extend_from_slice(&0u32.to_le_bytes()); // uncompressed size (in DD)
        lfh.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        lfh.extend_from_slice(&0u16.to_le_bytes()); // extra len
        lfh.extend_from_slice(&name_bytes);
        w.write_all(&lfh).await?;
        offset += lfh.len() as u64;

        // Stream file contents while calculating CRC32
        let mut hasher = Hasher::new();
        let mut size: u64 = 0;
        loop {
            let n = f.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            w.write_all(&buf[..n]).await?;
            size += n as u64;
        }
        let crc32 = hasher.finalize();
        offset += size;

        // Data descriptor
        let actual_zip64 = use_zip64_dd || size >= u32::MAX as u64;
        if actual_zip64 {
            let mut dd = Vec::with_capacity(24);
            dd.extend_from_slice(&0x0807_4b50u32.to_le_bytes());
            dd.extend_from_slice(&crc32.to_le_bytes());
            dd.extend_from_slice(&size.to_le_bytes());
            dd.extend_from_slice(&size.to_le_bytes());
            w.write_all(&dd).await?;
            offset += dd.len() as u64;
        } else {
            let mut dd = Vec::with_capacity(16);
            dd.extend_from_slice(&0x0807_4b50u32.to_le_bytes());
            dd.extend_from_slice(&crc32.to_le_bytes());
            dd.extend_from_slice(&(size as u32).to_le_bytes());
            dd.extend_from_slice(&(size as u32).to_le_bytes());
            w.write_all(&dd).await?;
            offset += dd.len() as u64;
        }

        entries.push(ZipEntryMeta {
            name_bytes,
            crc32,
            size,
            local_header_offset,
            use_zip64_dd: actual_zip64,
        });
    }

    // Central directory
    let cd_start = offset;
    let mut needs_zip64_eocd = false;

    for e in &entries {
        let need_size64 = e.use_zip64_dd || e.size >= u32::MAX as u64;
        let need_offset64 = e.local_header_offset >= u32::MAX as u64;
        let mut extra = Vec::new();
        if need_size64 || need_offset64 {
            needs_zip64_eocd = true;
            let mut payload = Vec::new();
            if need_size64 {
                payload.extend_from_slice(&e.size.to_le_bytes()); // uncompressed
                payload.extend_from_slice(&e.size.to_le_bytes()); // compressed
            }
            if need_offset64 {
                payload.extend_from_slice(&e.local_header_offset.to_le_bytes());
            }
            extra.extend_from_slice(&0x0001u16.to_le_bytes()); // ZIP64 tag
            extra.extend_from_slice(&(payload.len() as u16).to_le_bytes());
            extra.extend_from_slice(&payload);
        }

        let version_needed: u16 = if !extra.is_empty() { 45 } else { 20 };
        let size32 = if need_size64 { u32::MAX } else { e.size as u32 };
        let off32 = if need_offset64 {
            u32::MAX
        } else {
            e.local_header_offset as u32
        };

        let mut cdh = Vec::with_capacity(46 + e.name_bytes.len() + extra.len());
        cdh.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        cdh.extend_from_slice(&version_needed.to_le_bytes()); // version made by
        cdh.extend_from_slice(&version_needed.to_le_bytes()); // version needed
        cdh.extend_from_slice(&UTF8_AND_DD_FLAGS.to_le_bytes());
        cdh.extend_from_slice(&0u16.to_le_bytes()); // Stored
        cdh.extend_from_slice(&0u16.to_le_bytes()); // mod time
        cdh.extend_from_slice(&0x5821u16.to_le_bytes()); // mod date
        cdh.extend_from_slice(&e.crc32.to_le_bytes());
        cdh.extend_from_slice(&size32.to_le_bytes());
        cdh.extend_from_slice(&size32.to_le_bytes());
        cdh.extend_from_slice(&(e.name_bytes.len() as u16).to_le_bytes());
        cdh.extend_from_slice(&(extra.len() as u16).to_le_bytes());
        cdh.extend_from_slice(&0u16.to_le_bytes()); // comment len
        cdh.extend_from_slice(&0u16.to_le_bytes()); // disk number
        cdh.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        cdh.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        cdh.extend_from_slice(&off32.to_le_bytes());
        cdh.extend_from_slice(&e.name_bytes);
        cdh.extend_from_slice(&extra);
        w.write_all(&cdh).await?;
        offset += cdh.len() as u64;
    }

    let cd_size = offset - cd_start;
    let count = entries.len() as u64;
    if cd_start >= u32::MAX as u64 || cd_size >= u32::MAX as u64 || count >= u16::MAX as u64 {
        needs_zip64_eocd = true;
    }

    if needs_zip64_eocd {
        let z64_eocd_offset = offset;
        let mut z64 = Vec::with_capacity(56);
        z64.extend_from_slice(&0x0606_4b50u32.to_le_bytes());
        z64.extend_from_slice(&44u64.to_le_bytes());
        z64.extend_from_slice(&45u16.to_le_bytes());
        z64.extend_from_slice(&45u16.to_le_bytes());
        z64.extend_from_slice(&0u32.to_le_bytes());
        z64.extend_from_slice(&0u32.to_le_bytes());
        z64.extend_from_slice(&count.to_le_bytes());
        z64.extend_from_slice(&count.to_le_bytes());
        z64.extend_from_slice(&cd_size.to_le_bytes());
        z64.extend_from_slice(&cd_start.to_le_bytes());
        w.write_all(&z64).await?;

        let mut loc = Vec::with_capacity(20);
        loc.extend_from_slice(&0x0706_4b50u32.to_le_bytes());
        loc.extend_from_slice(&0u32.to_le_bytes());
        loc.extend_from_slice(&z64_eocd_offset.to_le_bytes());
        loc.extend_from_slice(&1u32.to_le_bytes());
        w.write_all(&loc).await?;
    }

    let count16 = if count >= u16::MAX as u64 {
        u16::MAX
    } else {
        count as u16
    };
    let cd_size32 = if cd_size >= u32::MAX as u64 {
        u32::MAX
    } else {
        cd_size as u32
    };
    let cd_start32 = if cd_start >= u32::MAX as u64 {
        u32::MAX
    } else {
        cd_start as u32
    };

    let mut eocd = Vec::with_capacity(22);
    eocd.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&count16.to_le_bytes());
    eocd.extend_from_slice(&count16.to_le_bytes());
    eocd.extend_from_slice(&cd_size32.to_le_bytes());
    eocd.extend_from_slice(&cd_start32.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    w.write_all(&eocd).await?;
    w.flush().await?;
    Ok(())
}

async fn zip_handler(
    AxumPath(token): AxumPath<String>,
    State(state): State<ServerState>,
) -> Response {
    if !state.check_token(&token).await {
        return StatusCode::NOT_FOUND.into_response();
    }

    let files = state.files.read().await.clone();
    if files.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }

    let (client_reader, server_writer) = tokio::io::duplex(128 * 1024);
    tokio::spawn(async move {
        let _ = write_streaming_zip(server_writer, files).await;
    });

    let stream = ReaderStream::with_capacity(client_reader, 64 * 1024);
    let mut resp = Response::new(Body::from_stream(stream));
    *resp.status_mut() = StatusCode::OK;
    let h = resp.headers_mut();
    h.insert(CONTENT_TYPE, HeaderValue::from_static("application/zip"));
    h.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"QRDrop-files.zip\""),
    );
    resp
}

#[derive(Deserialize)]
struct UploadQuery {
    name: Option<String>,
    size: Option<u64>,
    client_id: Option<String>,
}

struct PartCleanupGuard {
    path: PathBuf,
    armed: bool,
}

impl Drop for PartCleanupGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

async fn upload_handler(
    AxumPath(token): AxumPath<String>,
    Query(query): Query<UploadQuery>,
    State(state): State<ServerState>,
    body: Body,
) -> Response {
    if !state.check_token(&token).await {
        return StatusCode::NOT_FOUND.into_response();
    }

    let raw_name = query.name.unwrap_or_else(|| "file".to_string());
    let sanitized = sanitize_filename(&raw_name);
    let total = query.size.unwrap_or(0);
    let client_id = query.client_id.unwrap_or_else(|| "phone".to_string());

    let save_dir = state.save_dir.read().await.clone();
    if tokio::fs::create_dir_all(&save_dir).await.is_err() {
        state.emit_upload(UploadProgressEvent {
            client_id,
            file_name: raw_name,
            saved_name: sanitized,
            received: 0,
            total,
            done: true,
            error: Some("Не удалось создать папку сохранения".to_string()),
        });
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": "cannot create save dir" })),
        )
            .into_response();
    }

    // Reserve unique destination + create .part atomically under dest_lock
    let (final_path, part_path, mut part_file) = {
        let _guard = state.dest_lock.lock().await;
        let dest = unique_dest_path(&save_dir, &sanitized);
        let part = part_path_for(&dest);
        let file = match tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&part)
            .await
        {
            Ok(f) => f,
            Err(e) => {
                state.emit_upload(UploadProgressEvent {
                    client_id,
                    file_name: raw_name,
                    saved_name: sanitized,
                    received: 0,
                    total,
                    done: true,
                    error: Some(format!("Ошибка создания файла: {e}")),
                });
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": "cannot create temp file" })),
                )
                    .into_response();
            }
        };
        (dest, part, file)
    };

    let saved_name = final_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&sanitized)
        .to_string();

    let mut cleanup = PartCleanupGuard {
        path: part_path.clone(),
        armed: true,
    };

    state.emit_upload(UploadProgressEvent {
        client_id: client_id.clone(),
        file_name: raw_name.clone(),
        saved_name: saved_name.clone(),
        received: 0,
        total,
        done: false,
        error: None,
    });

    let mut stream = body.into_data_stream();
    let mut received: u64 = 0;
    let mut last_emit = Instant::now();

    while let Some(chunk_res) = stream.next().await {
        match chunk_res {
            Ok(chunk) => {
                if let Err(e) = part_file.write_all(&chunk).await {
                    let msg = format!("Ошибка записи: {e}");
                    state.emit_upload(UploadProgressEvent {
                        client_id,
                        file_name: raw_name,
                        saved_name,
                        received,
                        total,
                        done: true,
                        error: Some(msg.clone()),
                    });
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({ "error": msg })),
                    )
                        .into_response();
                }
                received += chunk.len() as u64;
                if last_emit.elapsed() >= Duration::from_millis(120) {
                    last_emit = Instant::now();
                    state.emit_upload(UploadProgressEvent {
                        client_id: client_id.clone(),
                        file_name: raw_name.clone(),
                        saved_name: saved_name.clone(),
                        received,
                        total,
                        done: false,
                        error: None,
                    });
                }
            }
            Err(e) => {
                let msg = format!("Передача прервана: {e}");
                state.emit_upload(UploadProgressEvent {
                    client_id,
                    file_name: raw_name,
                    saved_name,
                    received,
                    total,
                    done: true,
                    error: Some(msg.clone()),
                });
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": msg })),
                )
                    .into_response();
            }
        }
    }

    if let Err(e) = part_file.flush().await {
        let msg = format!("Ошибка финализации: {e}");
        state.emit_upload(UploadProgressEvent {
            client_id,
            file_name: raw_name,
            saved_name,
            received,
            total,
            done: true,
            error: Some(msg.clone()),
        });
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": msg })),
        )
            .into_response();
    }
    drop(part_file);

    if let Err(e) = tokio::fs::rename(&part_path, &final_path).await {
        let msg = format!("Ошибка сохранения файла: {e}");
        state.emit_upload(UploadProgressEvent {
            client_id,
            file_name: raw_name,
            saved_name,
            received,
            total,
            done: true,
            error: Some(msg.clone()),
        });
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": msg })),
        )
            .into_response();
    }

    cleanup.armed = false;

    state.emit_upload(UploadProgressEvent {
        client_id,
        file_name: raw_name,
        saved_name: saved_name.clone(),
        received,
        total: total.max(received),
        done: true,
        error: None,
    });

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "ok": true,
            "savedName": saved_name,
            "bytes": received
        })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn streaming_zip_contains_valid_headers_and_data() {
        let dir = std::env::temp_dir().join(format!("qrdrop_zip_{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let f1 = dir.join("hello.txt");
        let f2 = dir.join("привет.txt");
        std::fs::write(&f1, b"Hello QRDrop!").unwrap();
        std::fs::write(&f2, "Привет мир".as_bytes()).unwrap();

        let files = vec![
            SharedFile {
                id: "1".into(),
                name: "hello.txt".into(),
                path: f1.to_string_lossy().into(),
                size: 13,
                kind: "other".into(),
                mime: "text/plain".into(),
                is_temp: false,
            },
            SharedFile {
                id: "2".into(),
                name: "привет.txt".into(),
                path: f2.to_string_lossy().into(),
                size: "Привет мир".len() as u64,
                kind: "other".into(),
                mime: "text/plain".into(),
                is_temp: false,
            },
        ];

        let mut out = Vec::new();
        write_streaming_zip(&mut out, files).await.unwrap();
        // Starts with PK\x03\x04 local file header, ends with EOCD PK\x05\x06
        assert_eq!(&out[0..4], b"PK\x03\x04");
        assert!(out.windows(4).any(|w| w == b"PK\x01\x02"));
        assert!(out.windows(4).any(|w| w == b"PK\x07\x08"));
        assert_eq!(&out[out.len() - 22..out.len() - 18], b"PK\x05\x06");
        assert!(out.windows(13).any(|w| w == b"Hello QRDrop!"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn server_rejects_invalid_token() {
        let state = ServerState::new("secret-token".into(), std::env::temp_dir(), None);
        assert!(state.check_token("secret-token").await);
        assert!(!state.check_token("wrong-token").await);
        assert!(!state.check_token("").await);
    }

    async fn raw_http_request(addr: SocketAddr, req: &[u8]) -> (String, Vec<u8>) {
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        stream.write_all(req).await.unwrap();
        let mut resp = Vec::new();
        stream.read_to_end(&mut resp).await.unwrap();
        let split = resp
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .unwrap();
        let head = String::from_utf8_lossy(&resp[..split]).to_string();
        let body = resp[split + 4..].to_vec();
        (head, body)
    }

    fn decode_chunked(mut data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        while !data.is_empty() {
            let Some(pos) = data.windows(2).position(|w| w == b"\r\n") else {
                break;
            };
            let len_str = std::str::from_utf8(&data[..pos]).unwrap().trim();
            let Ok(chunk_len) = usize::from_str_radix(len_str, 16) else {
                break;
            };
            data = &data[pos + 2..];
            if chunk_len == 0 {
                break;
            }
            out.extend_from_slice(&data[..chunk_len]);
            data = &data[chunk_len + 2..];
        }
        out
    }

    #[tokio::test]
    async fn http_end_to_end_range_zip_and_upload() {
        let base_dir =
            std::env::temp_dir().join(format!("qrdrop_e2e_{}", uuid::Uuid::new_v4().simple()));
        let save_dir = base_dir.join("received");
        std::fs::create_dir_all(&base_dir).unwrap();
        let src_file = base_dir.join("sample.mp4");
        std::fs::write(&src_file, b"0123456789ABCDEF").unwrap();

        let state = ServerState::new("tok123".into(), save_dir.clone(), None);
        state.files.write().await.push(SharedFile {
            id: "f1".into(),
            name: "sample.mp4".into(),
            path: src_file.to_string_lossy().into(),
            size: 16,
            kind: "video".into(),
            mime: "video/mp4".into(),
            is_temp: false,
        });

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = build_router(state);
        let srv = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        // 1. Invalid token -> 404
        let (h, _) = raw_http_request(
            addr,
            b"GET /s/bad/api/info HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 404"));

        // 2. Valid mobile page -> 200 HTML
        let (h, body) = raw_http_request(
            addr,
            b"GET /s/tok123 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200"));
        assert!(String::from_utf8_lossy(&body).contains("QRDrop"));

        // 3. Range request -> 206 Partial Content
        let (h, body) = raw_http_request(
            addr,
            b"GET /s/tok123/file/f1 HTTP/1.1\r\nHost: localhost\r\nRange: bytes=4-9\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 206"));
        assert!(h.to_lowercase().contains("content-range: bytes 4-9/16"));
        assert_eq!(body, b"456789");

        // 4. Out-of-bounds Range -> 416
        let (h, _) = raw_http_request(
            addr,
            b"GET /s/tok123/file/f1 HTTP/1.1\r\nHost: localhost\r\nRange: bytes=99-120\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 416"));

        // 5. Upload with path traversal attempt -> sanitized inside save_dir
        let payload = b"IMGDATA";
        let req1 = format!(
            "POST /s/tok123/upload?name=..%2F..%2Fphoto.jpg&size={}&client_id=t HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len(),
            payload.len()
        );
        let mut full1 = req1.into_bytes();
        full1.extend_from_slice(payload);
        let (h, _) = raw_http_request(addr, &full1).await;
        assert!(h.starts_with("HTTP/1.1 200"));
        assert_eq!(std::fs::read(save_dir.join("photo.jpg")).unwrap(), payload);

        // 6. Duplicate upload -> saved as "photo (1).jpg" without overwrite
        let payload2 = b"SECOND";
        let req2 = format!(
            "POST /s/tok123/upload?name=photo.jpg&size={}&client_id=t HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload2.len(),
            payload2.len()
        );
        let mut full2 = req2.into_bytes();
        full2.extend_from_slice(payload2);
        let (h, _) = raw_http_request(addr, &full2).await;
        assert!(h.starts_with("HTTP/1.1 200"));
        assert_eq!(std::fs::read(save_dir.join("photo.jpg")).unwrap(), payload);
        assert_eq!(
            std::fs::read(save_dir.join("photo (1).jpg")).unwrap(),
            payload2
        );

        // 7. Streaming ZIP -> 200 application/zip (chunked)
        let (h, raw_body) = raw_http_request(
            addr,
            b"GET /s/tok123/zip HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200"));
        assert!(h.to_lowercase().contains("content-type: application/zip"));
        let body = if h.to_lowercase().contains("transfer-encoding: chunked") {
            decode_chunked(&raw_body)
        } else {
            raw_body
        };
        assert_eq!(&body[0..4], b"PK\x03\x04");
        assert_eq!(&body[body.len() - 22..body.len() - 18], b"PK\x05\x06");
        assert!(body.windows(16).any(|w| w == b"0123456789ABCDEF"));

        srv.abort();
        let _ = std::fs::remove_dir_all(&base_dir);
    }
}

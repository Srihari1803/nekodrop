// SPDX-License-Identifier: GPL-2.0-only
use axum::{
    body::Body,
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use futures_util::StreamExt;
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::{
    io,
    net::{Ipv4Addr, TcpListener},
    path::{Path as FsPath, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
    time::Duration,
};
use tokio::{io::AsyncWriteExt, sync::{oneshot, Semaphore}};
use tokio_util::io::ReaderStream;

pub const MAX_FILE: u64 = 512 * 1024 * 1024;
const MAX_SESSION: u64 = 2 * 1024 * 1024 * 1024;
pub const SESSION_MINUTES: u64 = 15;
const IDLE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug)]
pub struct SharedFile {
    pub path: PathBuf,
    pub name: String,
    pub bytes: u64,
}

impl SharedFile {
    pub fn from_path(path: &FsPath) -> io::Result<Self> {
        let path = path.canonicalize()?;
        let meta = path.metadata()?;
        if !meta.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Select a regular file"));
        }
        let name = path.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "No file name")
        })?.to_string_lossy().into_owned();
        Ok(Self { path, name, bytes: meta.len() })
    }
}

#[derive(Debug)]
pub enum Event {
    Activity(String),
    Closed(String),
}

struct Session {
    token: String,
    files: Vec<SharedFile>,
    receive_dir: Option<PathBuf>,
    reserved: AtomicU64,
    uploads: Arc<Semaphore>,
    events: mpsc::Sender<Event>,
}

pub struct Handle {
    pub url: String,
    pub events: mpsc::Receiver<Event>,
    stop: Option<oneshot::Sender<()>>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

pub fn private_addresses() -> Vec<Ipv4Addr> {
    let mut addrs: Vec<_> = if_addrs::get_if_addrs().unwrap_or_default()
        .into_iter().filter_map(|i| match i.ip() {
            std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        }).collect();
    addrs.sort_unstable();
    addrs.dedup();
    addrs
}

fn random_id() -> io::Result<String> {
    let mut key = [0u8; 24];
    OsRng.try_fill_bytes(&mut key).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(key.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn start(address: Ipv4Addr, files: Vec<SharedFile>, receive_dir: Option<PathBuf>) -> io::Result<Handle> {
    if !address.is_private() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Choose a private IPv4 address"));
    }
    if files.is_empty() && receive_dir.is_none() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Select files or enable receiving"));
    }
    let receive_dir = receive_dir.map(|dir| -> io::Result<PathBuf> {
        let dir = dir.canonicalize()?;
        if !dir.is_dir() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Receive folder is not a directory"));
        }
        Ok(dir)
    }).transpose()?;
    let token = random_id()?;
    let listener = TcpListener::bind((address, 0))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let url = format!("http://{address}:{port}/{token}/");
    let (events_tx, events_rx) = mpsc::channel();
    let (stop_tx, stop_rx) = oneshot::channel();
    let state = Arc::new(Session {
        token, files, receive_dir, reserved: AtomicU64::new(0),
        uploads: Arc::new(Semaphore::new(2)), events: events_tx.clone(),
    });
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().worker_threads(2).build()?;
    std::thread::Builder::new().name("luftdrop-lan".into()).spawn(move || {
        let outcome = runtime.block_on(async move {
            let listener = match tokio::net::TcpListener::from_std(listener) {
                Ok(listener) => listener,
                Err(err) => return format!("Server error: {err}"),
            };
            tokio::select! {
                result = async { axum::serve(listener, router(state)).await } => {
                    match result { Ok(()) => "Session ended".into(), Err(e) => format!("Server error: {e}") }
                },
                _ = stop_rx => "Session stopped".into(),
                _ = tokio::time::sleep(Duration::from_secs(SESSION_MINUTES * 60)) => "Session expired".into(),
            }
        });
        // Dropping the runtime cancels outstanding request tasks and closes the sockets.
        drop(runtime);
        let _ = events_tx.send(Event::Closed(outcome));
    })?;
    Ok(Handle { url, events: events_rx, stop: Some(stop_tx) })
}

fn router(state: Arc<Session>) -> Router {
    Router::new()
        .route("/{token}/", get(page))
        .route("/{token}/files", get(files))
        .route("/{token}/download/{index}", get(download))
        .route("/{token}/upload", post(upload))
        .layer(middleware::from_fn(safety_headers))
        .with_state(state)
}

async fn safety_headers(request: Request, next: Next) -> Response {
    let mut res = next.run(request).await;
    let h = res.headers_mut();
    for (name, value) in [
        ("cache-control", "no-store"),
        ("referrer-policy", "no-referrer"),
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("content-security-policy", "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"),
    ] {
        h.insert(header::HeaderName::from_static(name), HeaderValue::from_static(value));
    }
    res
}

fn authorized(state: &Session, token: &str) -> Result<(), StatusCode> {
    if state.token == token { Ok(()) } else { Err(StatusCode::NOT_FOUND) }
}

async fn page(State(state): State<Arc<Session>>, Path(token): Path<String>) -> Result<Html<&'static str>, StatusCode> {
    authorized(&state, &token)?;
    Ok(Html(include_str!("phone.html")))
}

#[derive(Serialize)]
struct PublicFile { name: String, bytes: u64, index: usize }
#[derive(Serialize)]
struct PublicSession { files: Vec<PublicFile>, receiving: bool, max_bytes: u64 }

async fn files(State(state): State<Arc<Session>>, Path(token): Path<String>) -> Result<Json<PublicSession>, StatusCode> {
    authorized(&state, &token)?;
    Ok(Json(PublicSession {
        files: state.files.iter().enumerate().map(|(index, file)| PublicFile {
            name: file.name.clone(), bytes: file.bytes, index,
        }).collect(),
        receiving: state.receive_dir.is_some(),
        max_bytes: MAX_FILE,
    }))
}

fn encoded_filename(name: &str) -> String {
    name.as_bytes().iter().map(|b| {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.') {
            char::from(*b).to_string()
        } else { format!("%{b:02X}") }
    }).collect()
}

async fn download(State(state): State<Arc<Session>>, Path((token, index)): Path<(String, usize)>) -> Result<Response, StatusCode> {
    authorized(&state, &token)?;
    let file = state.files.get(index).ok_or(StatusCode::NOT_FOUND)?;
    let reader = tokio::fs::File::open(&file.path).await.map_err(|_| StatusCode::NOT_FOUND)?;
    let meta = reader.metadata().await.map_err(|_| StatusCode::NOT_FOUND)?;
    if !meta.is_file() || meta.len() != file.bytes {
        return Err(StatusCode::CONFLICT);
    }
    let disposition = format!("attachment; filename=\"luftdrop-file\"; filename*=UTF-8''{}", encoded_filename(&file.name));
    let response = axum::http::Response::builder()
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_LENGTH, file.bytes.to_string())
        .header(header::CONTENT_DISPOSITION, disposition)
        .body(Body::from_stream(ReaderStream::new(reader)))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.events.send(Event::Activity(format!("Download requested: {}", file.name)));
    Ok(response)
}

#[derive(Deserialize)]
struct UploadName { name: String }

fn safe_name(name: &str) -> Option<String> {
    if name.is_empty() || name.len() > 240 || name.chars().any(|c| {
        c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
    }) || name.starts_with('.') || (name.ends_with(' ') || name.ends_with('.')) || name.trim().is_empty() {
        return None;
    }
    let base = name.split('.').next()?.trim_end().to_ascii_uppercase();
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.as_bytes()[3].is_ascii_digit()) {
        return None;
    }
    Some(name.chars().take(80).collect())
}

// Reserve capacity before reading. Clean up an unfinished file and restore quota even if
// a remote client disconnects or the session is stopped mid-upload.
struct Reservation {
    state: Arc<Session>,
    bytes: u64,
    partial: Option<PathBuf>,
    completed: bool,
}
impl Drop for Reservation {
    fn drop(&mut self) {
        if let Some(path) = self.partial.take() { let _ = std::fs::remove_file(path); }
        if !self.completed { self.state.reserved.fetch_sub(self.bytes, Ordering::Relaxed); }
    }
}

async fn upload(
    State(state): State<Arc<Session>>, Path(token): Path<String>, Query(query): Query<UploadName>,
    headers: HeaderMap, body: Body,
) -> Result<(StatusCode, &'static str), StatusCode> {
    authorized(&state, &token)?;
    let directory = state.receive_dir.as_ref().ok_or(StatusCode::FORBIDDEN)?;
    let name = safe_name(&query.name).ok_or(StatusCode::BAD_REQUEST)?;
    let bytes = headers.get(header::CONTENT_LENGTH).and_then(|h| h.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok()).ok_or(StatusCode::LENGTH_REQUIRED)?;
    if bytes > MAX_FILE { return Err(StatusCode::PAYLOAD_TOO_LARGE); }
    let _permit = state.uploads.clone().try_acquire_owned().map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    let id = random_id().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    state.reserved.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
        old.checked_add(bytes).filter(|n| *n <= MAX_SESSION)
    }).map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;

    let destination = directory.join(format!("received-{}-{name}", &id[..16]));
    let temporary = directory.join(format!("luftdrop-{id}.partial"));
    let mut reservation = Reservation { state: state.clone(), bytes, partial: None, completed: false };
    let mut file = tokio::fs::OpenOptions::new().write(true).create_new(true).open(&temporary)
        .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    reservation.partial = Some(temporary.clone());
    let mut stream = body.into_data_stream();
    let mut total = 0u64;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(SESSION_MINUTES * 60);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let next = tokio::time::timeout(IDLE_TIMEOUT.min(remaining), stream.next()).await
            .map_err(|_| StatusCode::REQUEST_TIMEOUT)?;
        let Some(chunk) = next else { break };
        let chunk = chunk.map_err(|_| StatusCode::BAD_REQUEST)?;
        total = total.checked_add(chunk.len() as u64).ok_or(StatusCode::PAYLOAD_TOO_LARGE)?;
        if total > bytes || total > MAX_FILE { return Err(StatusCode::PAYLOAD_TOO_LARGE); }
        file.write_all(&chunk).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    if total != bytes { return Err(StatusCode::BAD_REQUEST); }
    file.flush().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    drop(file);
    // A fresh random prefix avoids clobbering existing user files. The check is also
    // useful on platforms where rename could replace an existing destination.
    if destination.exists() { return Err(StatusCode::CONFLICT); }
    tokio::fs::rename(&temporary, &destination).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    reservation.partial = None;
    reservation.completed = true;
    let _ = state.events.send(Event::Activity(format!("Received: {}", destination.file_name().unwrap_or_default().to_string_lossy())));
    Ok((StatusCode::CREATED, "File received."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use tower::ServiceExt;

    fn test_state(dir: Option<PathBuf>, shared: Vec<SharedFile>) -> Arc<Session> {
        Arc::new(Session {
            token: "secret".to_owned(), files: shared, receive_dir: dir, reserved: AtomicU64::new(0),
            uploads: Arc::new(Semaphore::new(2)), events: mpsc::channel().0,
        })
    }

    fn upload_request(uri: &str, data: &'static str, declared: u64) -> Request {
        axum::http::Request::builder().method("POST").uri(uri)
            .header(header::CONTENT_LENGTH, declared.to_string()).body(Body::from(data)).unwrap()
    }

    #[test]
    fn path_and_windows_device_names_rejected() {
        for name in ["../bad", "a\\b", "C:bad", "NUL.txt", "COM1", "LPT9.txt", "bad.", "bad ", ".", ".hidden", "a\n"] {
            assert!(safe_name(name).is_none(), "{name}");
        }
        assert_eq!(safe_name("photo.jpg").unwrap(), "photo.jpg");
        assert!(safe_name("Urlaub 2026.png").is_some());
    }

    #[tokio::test]
    async fn authentication_and_receiving_disabled() {
        let app = router(test_state(None, vec![]));
        let bad = app.clone().oneshot(axum::http::Request::builder().uri("/wrong/files").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(bad.status(), StatusCode::NOT_FOUND);
        let ok = app.clone().oneshot(axum::http::Request::builder().uri("/secret/files").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(ok.status(), StatusCode::OK);
        let rejected = app.oneshot(upload_request("/secret/upload?name=a.txt", "abc", 3)).await.unwrap();
        assert_eq!(rejected.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn upload_download_and_invalid_size() {
        let dir = tempfile::tempdir().unwrap();
        let original = dir.path().join("test.txt");
        std::fs::write(&original, b"download test").unwrap();
        let state = test_state(Some(dir.path().into()), vec![SharedFile::from_path(&original).unwrap()]);
        let app = router(state.clone());
        let ok = app.clone().oneshot(upload_request("/secret/upload?name=photo.jpg", "abc", 3)).await.unwrap();
        assert_eq!(ok.status(), StatusCode::CREATED);
        let count = || std::fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(count(), 2);
        let bad = app.clone().oneshot(upload_request("/secret/upload?name=bad.txt", "abc", 2)).await.unwrap();
        assert_eq!(bad.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let short = app.clone().oneshot(upload_request("/secret/upload?name=short.txt", "abc", 4)).await.unwrap();
        assert_eq!(short.status(), StatusCode::BAD_REQUEST);
        let huge = app.clone().oneshot(upload_request("/secret/upload?name=huge.txt", "", MAX_FILE + 1)).await.unwrap();
        assert_eq!(huge.status(), StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(count(), 2);
        assert_eq!(state.reserved.load(Ordering::Relaxed), 3);
        let download = app.oneshot(axum::http::Request::builder().uri("/secret/download/0").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(download.status(), StatusCode::OK);
        assert_eq!(to_bytes(download.into_body(), 1024).await.unwrap().as_ref(), b"download test");
        let uploaded = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().path())
            .find(|p| p.file_name().unwrap().to_string_lossy().starts_with("received-")).unwrap();
        assert_eq!(std::fs::read(uploaded).unwrap(), b"abc");
    }
}

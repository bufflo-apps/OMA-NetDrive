//! OMA-NetDrive shell: SMB/NFS network drives split out of
//! BuffloExplorer v29. Connect/disconnect run only from buttons in
//! the window — nothing auto-connects at startup or on a timer.
//!
//! Commands are plain argument arrays (never a shell). The password
//! is handed to `gio mount` on stdin (its User/Domain/Password
//! prompts), is masked out of any output, and is stored only in the
//! bookmark file (mode 0600). It never goes back to the window.

use omanetdrive_core as core;
use serde::Serialize;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Serialize)]
struct StateView {
    settings: core::Settings,
    data_path: String,
    bookmarks_path: String,
    gio_available: bool,
    imported_bookmarks: usize,
}

#[derive(Serialize)]
struct ConnectResult {
    message: String,
    mounts: Vec<core::NetMount>,
}

fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("omanetdrive");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/omanetdrive")
}
fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}
fn bookmarks_path() -> PathBuf {
    data_dir().join("bookmarks.json")
}

fn load_settings() -> core::Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Write the bookmark file owner-only (0600): it may hold passwords.
/// The mode is set on a temp file first, then renamed into place, so
/// the file is never briefly world-readable.
fn save_bookmarks(items: &[core::Bookmark]) -> Result<(), String> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    let tmp = dir.join("bookmarks.json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }
    std::fs::rename(&tmp, bookmarks_path()).map_err(|e| e.to_string())
}

/// Load bookmarks. On first run (no file of ours yet), import the
/// network bookmarks BuffloExplorer saved, name+address only, so the
/// split app starts with the same list. Returns (items, imported).
fn load_bookmarks() -> (Vec<core::Bookmark>, usize) {
    if let Ok(text) = std::fs::read_to_string(bookmarks_path()) {
        return (core::parse_bookmarks(&text), 0);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let explorer_dir = PathBuf::from(home).join(".local/share/buffloexplorer");
    for name in ["bookmarks-net.json", "net-drives.json"] {
        if let Ok(text) = std::fs::read_to_string(explorer_dir.join(name)) {
            let items = core::parse_explorer_bookmarks(&text);
            if !items.is_empty() {
                let n = items.len();
                let _ = save_bookmarks(&items);
                return (items, n);
            }
        }
    }
    (Vec::new(), 0)
}

fn list_mounts() -> Vec<core::NetMount> {
    let content = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    core::parse_proc_mounts(&content)
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.trim().to_string()
    } else {
        let head: String = s.chars().take(max).collect();
        format!("{}\n…(truncated)", head.trim())
    }
}

/// Run a command with optional stdin answers and a hard timeout, so a
/// dead server cannot hang the window forever. Output is masked.
fn run_with_timeout(
    prog: &str,
    args: &[&str],
    stdin_text: &str,
    secret: &str,
    timeout: Duration,
) -> Result<(bool, String), String> {
    let mut child = Command::new(prog)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{prog}: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        // Answers for gio's User / Domain / Password prompts. Closing
        // stdin right after means a prompt we did not expect fails
        // fast instead of waiting forever.
        let _ = stdin.write_all(stdin_text.as_bytes());
    }
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "{prog} did not answer within {}s (server unreachable?)",
                        timeout.as_secs()
                    ));
                }
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(e) => return Err(format!("{prog}: {e}")),
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("{prog}: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok((
        out.status.success(),
        truncate(&core::mask_secret(&text, secret), 1200),
    ))
}

fn connect(url: &str, username: &str, password: &str, anonymous: bool) -> Result<String, String> {
    let full = core::url_with_user(url, username)?;
    let mut args: Vec<&str> = vec!["mount"];
    if anonymous {
        args.push("--anonymous");
    }
    args.push(&full);
    // gio prompts in this order: User [default], Domain [WORKGROUP],
    // Password. Empty lines accept the defaults. NFS normally asks
    // nothing; the answers are then simply unused.
    let answers = if anonymous {
        String::new()
    } else {
        format!("{}\n\n{}\n", username.trim(), password)
    };
    let (ok, text) = run_with_timeout("gio", &args, &answers, password, Duration::from_secs(60))?;
    if ok {
        Ok(if text.is_empty() {
            format!("Connected: {full}")
        } else {
            format!("Connected: {full}\n{text}")
        })
    } else if text.is_empty() {
        Err(format!(
            "Connect failed: {full} (check the address, account and password; SMB/NFS support comes from gvfs)"
        ))
    } else {
        Err(format!("Connect failed: {full}\n{text}"))
    }
}

fn disconnect(mountpoint: &str) -> Result<String, String> {
    let mp = mountpoint.trim();
    // Only unmount what the mount list actually shows.
    if !list_mounts().iter().any(|m| m.mountpoint == mp) {
        return Err(format!("Not in the mounted list: {mp}"));
    }
    // Original Explorer order: gio first, then FUSE/kernel helpers.
    if let Ok((true, text)) =
        run_with_timeout("gio", &["mount", "-u", mp], "", "", Duration::from_secs(30))
    {
        return Ok(if text.is_empty() {
            format!("Disconnected: {mp}")
        } else {
            format!("Disconnected: {mp}\n{text}")
        });
    }
    let mut last = String::new();
    for cmd in ["fusermount3", "fusermount", "umount"] {
        let args: Vec<&str> = if cmd == "umount" {
            vec![mp]
        } else {
            vec!["-u", mp]
        };
        match run_with_timeout(cmd, &args, "", "", Duration::from_secs(30)) {
            Ok((true, _)) => return Ok(format!("Disconnected: {mp}")),
            Ok((false, text)) => last = text,
            Err(e) => last = e,
        }
    }
    Err(format!(
        "Disconnect failed: {mp} (still in use? kernel SMB/NFS mounts may need the system mount tools){}",
        if last.is_empty() {
            String::new()
        } else {
            format!("\n{last}")
        }
    ))
}

#[tauri::command]
fn get_state() -> StateView {
    let (_, imported) = load_bookmarks();
    StateView {
        settings: load_settings(),
        data_path: settings_path().to_string_lossy().to_string(),
        bookmarks_path: bookmarks_path().to_string_lossy().to_string(),
        gio_available: Command::new("gio")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false),
        imported_bookmarks: imported,
    }
}

#[tauri::command]
fn save_settings(settings: core::Settings) -> Result<(), String> {
    std::fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(settings_path(), text).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_mounts() -> Vec<core::NetMount> {
    tauri::async_runtime::spawn_blocking(list_mounts)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn connect_drive(
    url: String,
    username: String,
    password: String,
    anonymous: bool,
) -> Result<ConnectResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let message = connect(&url, &username, &password, anonymous)?;
        Ok(ConnectResult {
            message,
            mounts: list_mounts(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn connect_bookmark(index: usize) -> Result<ConnectResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (items, _) = load_bookmarks();
        let b = items
            .get(index)
            .ok_or_else(|| "bookmark no longer exists".to_string())?;
        // Password goes from the 0600 file straight to gio stdin;
        // it never passes through the window.
        let message = connect(&b.url, &b.username, &b.password, b.anonymous)?;
        Ok(ConnectResult {
            message,
            mounts: list_mounts(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn disconnect_drive(mountpoint: String) -> Result<ConnectResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let message = disconnect(&mountpoint)?;
        Ok(ConnectResult {
            message,
            mounts: list_mounts(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn open_folder(mountpoint: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mp = mountpoint.trim().to_string();
        if !list_mounts().iter().any(|m| m.mountpoint == mp) {
            return Err(format!("Not in the mounted list: {mp}"));
        }
        Command::new("xdg-open")
            .arg(&mp)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("xdg-open: {e}"))?;
        Ok(format!("Opened folder: {mp}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bookmarks_load() -> Vec<core::BookmarkView> {
    load_bookmarks().0.iter().map(|b| b.view()).collect()
}

/// Save one bookmark. `index` < 0 adds a new one. An empty password
/// with `keep_password` keeps the stored one (editing name/address
/// must not force re-typing, and the window never sees the old one).
#[tauri::command]
fn bookmark_save(
    index: i64,
    name: String,
    url: String,
    username: String,
    password: String,
    anonymous: bool,
    keep_password: bool,
) -> Result<Vec<core::BookmarkView>, String> {
    let (mut items, _) = load_bookmarks();
    let mut password = password;
    if password.is_empty() && keep_password && index >= 0 {
        if let Some(old) = items.get(index as usize) {
            password = old.password.clone();
        }
    }
    let item = core::Bookmark {
        name,
        url,
        username,
        password,
        anonymous,
    }
    .sanitized()?;
    if index >= 0 && (index as usize) < items.len() {
        items[index as usize] = item;
    } else {
        items.push(item);
    }
    save_bookmarks(&items)?;
    Ok(items.iter().map(|b| b.view()).collect())
}

#[tauri::command]
fn bookmark_delete(index: usize) -> Result<Vec<core::BookmarkView>, String> {
    let (mut items, _) = load_bookmarks();
    if index >= items.len() {
        return Err("bookmark no longer exists".into());
    }
    items.remove(index);
    save_bookmarks(&items)?;
    Ok(items.iter().map(|b| b.view()).collect())
}

#[tauri::command]
fn quit(app: tauri::AppHandle) {
    app.exit(0);
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_settings,
            get_mounts,
            connect_drive,
            connect_bookmark,
            disconnect_drive,
            open_folder,
            bookmarks_load,
            bookmark_save,
            bookmark_delete,
            quit
        ])
        .run(tauri::generate_context!())
        .expect("error while running OMA-NetDrive");
}

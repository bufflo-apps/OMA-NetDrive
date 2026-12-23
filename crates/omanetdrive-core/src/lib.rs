//! OMA-NetDrive core: the network-drive part split out of
//! BuffloExplorer v29 (`backup_net.rs` + `bookmarks.rs`, kind "net").
//!
//! Original scope, kept as-is:
//! - connect with `gio mount <url>` (Explorer also allowed sftp:// and
//!   ftp://; those belong to the FTP/SSH features and are excluded
//!   here, so only smb:// and nfs:// remain. WebDAV was never in
//!   Explorer and is not added.)
//! - mount list from /proc/mounts: cifs / smb / nfs / fuse.rclone /
//!   fuse.gvfsd only (rclone mounts are listed, not created here)
//! - disconnect: `gio mount -u`, then fusermount3 / fusermount / umount
//! - saved bookmarks: name + address (+ optional account here)
//!
//! Passwords: Explorer stripped them from network bookmarks. Here an
//! optional password may be saved, but only inside the bookmark file
//! (mode 0600, enforced by the shell), never in settings, logs, the
//! zip, or anything sent back to the window (only `has_password`).

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Settings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_lang")]
    pub lang: String,
}
fn default_theme() -> String {
    "caramel".into()
}
fn default_lang() -> String {
    "en".into()
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: default_theme(),
            lang: default_lang(),
        }
    }
}

/// One mounted network drive, as listed from /proc/mounts.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NetMount {
    pub source: String,
    pub mountpoint: String,
    pub fstype: String,
    /// Short kind for display: SMB / NFS / rclone / GVfs.
    pub kind: String,
}

pub fn kind_label(fstype: &str, source: &str) -> &'static str {
    if fstype.contains("cifs") || fstype.contains("smb") {
        "SMB"
    } else if fstype.starts_with("nfs") {
        "NFS"
    } else if fstype.contains("fuse.rclone") || source.contains("rclone") {
        "rclone"
    } else {
        "GVfs"
    }
}

/// Original Explorer filter, unchanged: SMB/NFS/rclone/GVfs mounts only.
pub fn parse_proc_mounts(content: &str) -> Vec<NetMount> {
    content
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 3 {
                return None;
            }
            let (source, mountpoint, fstype) = (parts[0], parts[1], parts[2]);
            let interesting = fstype.contains("cifs")
                || fstype.contains("smb")
                || fstype.starts_with("nfs")
                || fstype.contains("fuse.rclone")
                || fstype.contains("fuse.gvfsd")
                || source.contains("rclone");
            if !interesting {
                return None;
            }
            let source = source.replace("\\040", " ");
            Some(NetMount {
                kind: kind_label(fstype, &source).to_string(),
                source,
                mountpoint: mountpoint.replace("\\040", " "),
                fstype: fstype.to_string(),
            })
        })
        .collect()
}

/// Validate a drive address. Only smb:// and nfs:// (see module docs).
/// A password inside the address (smb://user:pass@host/share) is
/// refused so it can never end up in a log, a preview, or a bookmark;
/// the password field is the one place for it.
pub fn validate_url(raw: &str) -> Result<String, String> {
    let u = raw.trim();
    if u.is_empty() {
        return Err("empty address".into());
    }
    if u.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("address must not contain spaces".into());
    }
    let rest = if let Some(r) = u.strip_prefix("smb://") {
        r
    } else if let Some(r) = u.strip_prefix("nfs://") {
        r
    } else {
        return Err("address must start with smb:// or nfs://".into());
    };
    if rest.is_empty() {
        return Err("address needs a host, e.g. smb://192.168.0.10/share".into());
    }
    let authority = rest.split('/').next().unwrap_or("");
    if authority.is_empty() {
        return Err("address needs a host, e.g. smb://192.168.0.10/share".into());
    }
    if let Some(at) = authority.rfind('@') {
        let userinfo = &authority[..at];
        if userinfo.contains(':') {
            return Err("do not put the password in the address; use the password field".into());
        }
        if userinfo.is_empty() || authority[at + 1..].is_empty() {
            return Err("address needs a host after @".into());
        }
    }
    Ok(u.to_string())
}

/// Insert the account into the address for `gio mount`
/// (smb://user@host/share). The password is never put in the address;
/// it is handed to gio on stdin by the shell.
pub fn url_with_user(url: &str, username: &str) -> Result<String, String> {
    let u = validate_url(url)?;
    let user = username.trim();
    if user.is_empty() {
        return Ok(u);
    }
    if user
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || "@/:".contains(c))
    {
        return Err("account name must not contain spaces or @ / :".into());
    }
    let (scheme, rest) = u.split_once("://").unwrap();
    let authority = rest.split('/').next().unwrap_or("");
    if authority.contains('@') {
        // Address already carries an account; keep it as typed.
        return Ok(u);
    }
    Ok(format!("{scheme}://{user}@{rest}"))
}

/// Replace every occurrence of a secret in text meant for display/log.
pub fn mask_secret(text: &str, secret: &str) -> String {
    if secret.is_empty() {
        text.to_string()
    } else {
        text.replace(secret, "••••")
    }
}

/// A saved network-drive bookmark. `password` exists only in the
/// 0600 bookmark file; the window receives `BookmarkView` instead.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Bookmark {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub password: String,
    #[serde(default)]
    pub anonymous: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct BookmarkView {
    pub name: String,
    pub url: String,
    pub username: String,
    pub has_password: bool,
    pub anonymous: bool,
}

impl Bookmark {
    pub fn view(&self) -> BookmarkView {
        BookmarkView {
            name: self.name.clone(),
            url: self.url.clone(),
            username: self.username.clone(),
            has_password: !self.password.is_empty(),
            anonymous: self.anonymous,
        }
    }
    /// Clean + validate one bookmark coming from the window or a file.
    pub fn sanitized(mut self) -> Result<Bookmark, String> {
        self.url = validate_url(&self.url)?;
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            self.name = self.url.clone();
        }
        self.username = self.username.trim().to_string();
        // Validate the account shape now, not at connect time.
        let _ = url_with_user(&self.url, &self.username)?;
        if self.anonymous {
            self.password.clear();
        }
        Ok(self)
    }
}

/// Parse the bookmark file. Unknown/token/secret fields are dropped by
/// serde (only the known fields above are read), and entries whose
/// address is not smb:// or nfs:// are skipped, not connected.
pub fn parse_bookmarks(text: &str) -> Vec<Bookmark> {
    let raw: Vec<Bookmark> = serde_json::from_str(text).unwrap_or_default();
    raw.into_iter().filter_map(|b| b.sanitized().ok()).collect()
}

/// Explorer's old saved list was plain URL strings
/// (~/.local/share/buffloexplorer/net-drives.json); its bookmark file
/// was [{name,url}]. Both shapes import as name+address bookmarks.
pub fn parse_explorer_bookmarks(text: &str) -> Vec<Bookmark> {
    if let Ok(urls) = serde_json::from_str::<Vec<String>>(text) {
        return urls
            .into_iter()
            .filter_map(|u| {
                Bookmark {
                    name: u.clone(),
                    url: u,
                    ..Default::default()
                }
                .sanitized()
                .ok()
            })
            .collect();
    }
    parse_bookmarks(text)
}

use omanetdrive_core::*;

const MOUNTS: &str = "\
proc /proc proc rw,nosuid 0 0
//192.168.0.10/share /run/user/1000/gvfs/smb-share:server=192.168.0.10,share=share fuse.gvfsd-fuse rw 0 0
192.168.0.82:/home/z/stock /mnt/stock nfs4 rw,relatime 0 0
//nas/media /mnt/my\\040media cifs rw 0 0
remote:bucket /home/z/rclone-mount fuse.rclone rw 0 0
/dev/sda1 / ext4 rw 0 0
tmpfs /run tmpfs rw 0 0
";

#[test]
fn mounts_keep_only_network_kinds_like_explorer() {
    let m = parse_proc_mounts(MOUNTS);
    assert_eq!(m.len(), 4);
    assert_eq!(m[0].kind, "GVfs");
    assert_eq!(m[1].kind, "NFS");
    assert_eq!(m[1].mountpoint, "/mnt/stock");
    assert_eq!(m[2].kind, "SMB");
    assert_eq!(m[2].mountpoint, "/mnt/my media"); // \040 unescaped
    assert_eq!(m[3].kind, "rclone");
}

#[test]
fn mounts_empty_and_garbage() {
    assert!(parse_proc_mounts("").is_empty());
    assert!(parse_proc_mounts("only two\n").is_empty());
}

#[test]
fn url_accepts_smb_and_nfs() {
    assert_eq!(
        validate_url(" smb://192.168.0.10/share ").unwrap(),
        "smb://192.168.0.10/share"
    );
    assert!(validate_url("nfs://192.168.0.82/home/z/stock").is_ok());
    assert!(validate_url("smb://bufflo@nas/media").is_ok());
}

#[test]
fn url_rejects_other_schemes_and_junk() {
    // sftp/ftp belonged to Explorer's FTP/SSH features: excluded here.
    for bad in [
        "sftp://192.168.0.10/home",
        "ftp://192.168.0.10/pub",
        "dav://example.com/files",
        "https://example.com/files",
        "smb://",
        "smb:///share",
        "192.168.0.10/share",
        "smb://host/my share",
        "",
    ] {
        assert!(validate_url(bad).is_err(), "should reject {bad:?}");
    }
}

#[test]
fn url_rejects_embedded_password() {
    assert!(validate_url("smb://user:secret@nas/media").is_err());
}

#[test]
fn url_with_user_inserts_account_only() {
    assert_eq!(
        url_with_user("smb://nas/media", "bufflo").unwrap(),
        "smb://bufflo@nas/media"
    );
    assert_eq!(
        url_with_user("nfs://nas/export", "").unwrap(),
        "nfs://nas/export"
    );
    // Account already in the address wins.
    assert_eq!(
        url_with_user("smb://other@nas/media", "bufflo").unwrap(),
        "smb://other@nas/media"
    );
    assert!(url_with_user("smb://nas/media", "a b").is_err());
    assert!(url_with_user("smb://nas/media", "a:b").is_err());
}

#[test]
fn mask_secret_hides_password_in_output() {
    assert_eq!(
        mask_secret("login failed for hunter2", "hunter2"),
        "login failed for ••••"
    );
    assert_eq!(mask_secret("plain", ""), "plain");
}

#[test]
fn bookmark_view_never_carries_password() {
    let b = Bookmark {
        name: "NAS".into(),
        url: "smb://nas/media".into(),
        username: "bufflo".into(),
        password: "hunter2".into(),
        anonymous: false,
    };
    let v = serde_json::to_string(&b.view()).unwrap();
    assert!(!v.contains("hunter2"));
    assert!(v.contains("\"has_password\":true"));
}

#[test]
fn parse_bookmarks_drops_bad_and_secret_fields() {
    let text = r#"[
      {"name":"NAS","url":"smb://nas/media","username":"bufflo","password":"hunter2","token":"x"},
      {"name":"old ssh","url":"sftp://host/home"},
      {"name":"","url":"nfs://nas/export"}
    ]"#;
    let items = parse_bookmarks(text);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].password, "hunter2"); // kept for the 0600 file only
    assert_eq!(items[1].name, "nfs://nas/export"); // name falls back to address
    let saved = serde_json::to_string(&items).unwrap();
    assert!(!saved.contains("token"));
}

#[test]
fn anonymous_bookmark_clears_password() {
    let b = Bookmark {
        url: "smb://nas/public".into(),
        password: "hunter2".into(),
        anonymous: true,
        ..Default::default()
    }
    .sanitized()
    .unwrap();
    assert!(b.password.is_empty());
}

#[test]
fn explorer_old_shapes_import() {
    let plain = parse_explorer_bookmarks(r#"["smb://nas/media","sftp://host/home"]"#);
    assert_eq!(plain.len(), 1);
    assert_eq!(plain[0].name, "smb://nas/media");
    let named = parse_explorer_bookmarks(r#"[{"name":"집 NAS","url":"nfs://nas/export"}]"#);
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].name, "집 NAS");
}

# OMA-NetDrive

## v1 (0.2.0) — SMB/NFS network drives, split out of BuffloExplorer

The network-drive feature of BuffloExplorer v29 as its own app.
Explorer connected `smb://`, `nfs://`, `sftp://` and `ftp://` through
`gio mount`; the sftp/ftp schemes belonged to its FTP/SSH features and
are **not** in this app, and WebDAV was never in Explorer, so it is
not added either. What remains is the drive part itself:

- Connect by address: `smb://192.168.0.10/share`,
  `nfs://192.168.0.82/home/z/stock` — through the system gvfs
  (`gio mount`), the same way Explorer did. Optional account,
  optional password, or anonymous/guest. The password is handed to
  gio on stdin (its User/Domain/Password prompts) and masked out of
  any output; it is never put in the address (an address containing
  a password is refused) and never logged.
- **Button only.** Nothing auto-connects at startup or on a timer.
  Connect, disconnect and bookmark delete all show a preview first
  and run only after you confirm, with a progress window and a
  done/failure notice.
- Bookmarks: name, address, account, guest flag, optional password.
  The bookmark file is owner-only (`0600`) and is the only place a
  saved password exists; the window only ever sees "password saved",
  never the password itself. Editing a bookmark with the password
  field empty keeps the saved one. On first run, network bookmarks
  saved by BuffloExplorer (`~/.local/share/buffloexplorer/
  bookmarks-net.json`, older `net-drives.json`) are imported
  name+address only.
- Mounted list: SMB, NFS, rclone and GVfs mounts from the system
  mount list (`/proc/mounts`), with kind, source, folder and
  "Mounted" state. rclone mounts are listed (as Explorer listed
  them) but not created here. **Open folder** opens the mounted
  folder in your file manager; **Copy path** copies it;
  **Disconnect** unmounts only a drive shown in the list
  (`gio mount -u`, then `fusermount3`/`fusermount`/`umount`, the
  original Explorer order). A kernel SMB/NFS mount made outside gvfs
  may refuse to unmount without the system mount tools — the app
  shows that error instead of asking for a root password.
- Needs `gio` + gvfs backends for SMB/NFS (Ubuntu: `gvfs
  gvfs-backends`, Arch: `gvfs gvfs-smb gvfs-nfs`); the app says so
  on screen when gio is missing. `./build-appimage.sh
  --install-deps` installs them.
- Pastel caramel drive-and-network icon (no face-like elements),
  Cafe Caramel theme by default, 10 themes (Black, Dark Green,
  Navy, Dark Gray, Cafe Caramel, Light Gray, Slate Blue, Beige
  Pink, Lavender, Clean White), English by default / Korean saved,
  program name in the title bar only, File/Edit/Tools/Help menu,
  progress status + done/failure notices, version in the footer.
- Settings: `~/.local/share/omanetdrive/settings.json`;
  bookmarks: `~/.local/share/omanetdrive/bookmarks.json` (0600).
- Target: Xubuntu 24.04, KDE, X11 (also builds on Arch).

Check: bottom version `omanetdrive-v2 · v0.2.0`; save a bookmark for
a real share, press Connect, confirm the preview, and check the
drive appears in the mounted list; Open folder should open it in
the file manager; Disconnect should ask first and then remove it
from the list. A wrong address should fail with a notice, not hang.

## Build

```sh
./build-appimage.sh --install-deps --install
```

`--install-deps` also installs `libglib2.0-bin` (`gio`), `gvfs`,
`gvfs-backends` and `fuse3` on Ubuntu; `glib2`, `gvfs`, `gvfs-smb`,
`gvfs-nfs` and `fuse3` on Arch.

## 한국어

BuffloExplorer v29의 네트워크 드라이브 기능만 분리한 앱입니다.
Explorer는 `gio mount`로 `smb://`·`nfs://`·`sftp://`·`ftp://`를
연결했는데, sftp/ftp는 FTP/SSH 기능 소속이라 이 앱에는 없고,
WebDAV는 원래 Explorer에 없어서 넣지 않았습니다.

- 주소로 연결: `smb://192.168.0.10/공유`,
  `nfs://192.168.0.82/home/z/stock` — Explorer와 같은 시스템
  gvfs(`gio mount`) 방식. 계정·비밀번호는 선택, 익명/게스트도
  됩니다. 비밀번호는 gio 입력으로만 전달되고 출력에서 가려지며,
  주소에 비밀번호를 넣으면 거부하고, 로그에 남기지 않습니다.
- **버튼으로만 실행.** 시작할 때나 주기적으로 자동 연결하지
  않습니다. 연결·해제·북마크 삭제는 미리보기를 확인해야 실행되고,
  진행 상태창과 완료·실패 알림이 나옵니다.
- 북마크: 이름·주소·계정·게스트 여부·비밀번호(선택). 북마크
  파일은 본인만 읽는 0600이고, 저장된 비밀번호는 그 파일 안에만
  있습니다. 화면에는 "비밀번호 저장됨"만 보이고 비밀번호 자체는
  돌아오지 않습니다. 수정할 때 비밀번호 칸을 비우면 저장된 것이
  유지됩니다. 처음 실행하면 BuffloExplorer가 저장한 네트워크
  북마크를 이름·주소만 가져옵니다.
- 연결된 드라이브 목록: 시스템 마운트 목록(`/proc/mounts`)에서
  SMB·NFS·rclone·GVfs만 종류·원본·폴더·연결됨 상태로 보여줍니다.
  rclone 마운트는 목록에만 나오고 여기서 만들지는 않습니다.
  **폴더 열기**는 파일 관리자로 열고, **경로 복사**는 복사하고,
  **연결 해제**는 목록에 보이는 드라이브만 해제합니다
  (`gio mount -u` 후 `fusermount3`/`fusermount`/`umount`,
  Explorer 원래 순서). gvfs 밖에서 만든 커널 SMB/NFS 마운트는
  해제가 거부될 수 있는데, 루트 비밀번호를 요구하지 않고 오류를
  그대로 보여줍니다.
- `gio`와 gvfs 백엔드가 필요합니다 (Ubuntu: `gvfs gvfs-backends`,
  Arch: `gvfs gvfs-smb gvfs-nfs`). gio가 없으면 화면에 알려줍니다.
- 파스텔 카라멜 드라이브·네트워크 아이콘(동물 얼굴 요소 없음),
  기본 Cafe Caramel, 테마 10종, 영어 기본/한국어 저장, 이름은
  타이틀바에만, 파일/편집/도구/도움말 메뉴, 진행 상태와
  완료·실패 알림, 하단 버전.
- 설정: `~/.local/share/omanetdrive/settings.json`,
  북마크: `~/.local/share/omanetdrive/bookmarks.json` (0600).

omanetdrive-v2 · v0.2.0

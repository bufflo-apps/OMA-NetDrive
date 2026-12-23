"use strict";
const invoke = window.__TAURI__?.core?.invoke;
const DEMO = !invoke;

const THEMES = ["black","dark-green","navy","dark-gray","caramel","light-gray","slate","beige-pink","lavender","clean-white"];
const THEME_LABELS = {black:"Black","dark-green":"Dark Green",navy:"Navy","dark-gray":"Dark Gray",
  caramel:"Cafe Caramel","light-gray":"Light Gray",slate:"Slate Blue","beige-pink":"Beige Pink",
  lavender:"Lavender","clean-white":"Clean White"};

const I18N = {
  en:{menuFile:"File",menuEdit:"Edit",menuTools:"Tools",menuHelp:"Help",
    refreshMounts:"Refresh mounted drives",quit:"Quit",copyMounts:"Copy mounted list",
    clearForm:"Clear form",settings:"Settings",about:"About",close:"Close",cancel:"Cancel",
    manualOnly:"Button only — never auto-connects",
    connectTitle:"Connect a network drive (SMB · NFS)",
    bmName:"Bookmark name",bmNamePh:"Home NAS",
    address:"Address",addressPh:"smb://192.168.0.10/share or nfs://192.168.0.82/home/z/stock",
    account:"Account (optional)",password:"Password (optional)",
    anonymous:"Anonymous / guest (no account)",
    passHint:"The password is used only to connect, or saved only inside the bookmark file (owner-only, 0600) when you save a bookmark. It is never shown or logged. Leave it empty to keep a saved one while editing.",
    connect:"Connect",saveBookmark:"☆ Save bookmark",cancelEdit:"Cancel edit",
    editing:(name)=>`Editing bookmark “${name}” — Save bookmark writes the change.`,
    bookmarksTitle:"☆ Bookmarks",noBookmarks:"No bookmarks yet. Fill the form above and press ☆ Save bookmark.",
    mountsTitle:"Mounted network drives",refresh:"Refresh",
    mountCount:(n)=>`${n} mounted drive(s)`,
    noMounts:"No network drive is mounted right now.",
    mountsHint:"SMB, NFS, rclone and GVfs mounts from the system mount list. Open folder opens the mounted folder in your file manager. Disconnect asks first, and only unmounts drives shown here.",
    mounted:"● Mounted",openFolder:"Open folder",copyPath:"Copy path",disconnect:"Disconnect",
    edit:"Edit",del:"Delete",hasPassword:"password saved",guest:"guest",
    confirmConnectTitle:"Connect this drive?",
    confirmConnectBody:(url,user,anon,hasPass)=>
      `Address: ${url}\nAccount: ${anon ? "anonymous / guest" : (user || "(system default)")}\nPassword: ${anon ? "none (guest)" : (hasPass ? "entered / saved (hidden)" : "none entered")}\n\nThis runs gio mount for that address only. Nothing else is connected.`,
    confirmDisconnectTitle:"Disconnect this drive?",
    confirmDisconnectBody:(mp,src)=>`Folder: ${mp}\nSource: ${src}\n\nFiles open from this drive may close or fail. The drive itself and its files are not deleted.`,
    confirmDeleteTitle:"Delete this bookmark?",
    confirmDeleteBody:(name,url)=>`Bookmark: ${name}\nAddress: ${url}\n\nOnly the saved bookmark (and its saved password) is removed. A mounted drive stays mounted.`,
    confirmRun:"Run",
    connecting:(url)=>`Connecting ${url}… (up to 60 seconds)`,
    disconnecting:(mp)=>`Disconnecting ${mp}…`,
    opening:(mp)=>`Opening ${mp}…`,
    refreshing:"Refreshing mounted drives…",
    needAddress:"Type an address first, e.g. smb://192.168.0.10/share",
    badAddress:"Address must start with smb:// or nfs:// and contain no spaces. Do not put the password in the address — use the password field.",
    saved:(name)=>`Bookmark saved: ${name}`,
    deleted:(name)=>`Bookmark deleted: ${name}`,
    copied:"Copied",copyFailed:"Copy failed",failed:"Failed",
    imported:(n)=>`Imported ${n} network bookmark(s) from BuffloExplorer.`,
    gioMissing:"gio was not found, so connecting will fail. Install gvfs (Ubuntu: gvfs gvfs-backends, Arch: gvfs gvfs-smb gvfs-nfs) with --install-deps, or your package manager.",
    theme:"Theme",language:"Language",saveClose:"Save & Close",
    settingsSaved:"Settings saved",dataFile:"Settings file: ",bmFile:"Bookmark file (0600): ",
    aboutText:"SMB and NFS network drives for Linux, split out of BuffloExplorer. Connect by address (smb://host/share, nfs://host/path) through the system gvfs, keep bookmarks, see what is mounted, open the folder, disconnect. Nothing connects on its own: every mount and unmount waits for your button and a preview you confirm. Passwords, when saved, live only in the owner-only bookmark file. WebDAV, FTP and SSH are not in this app.",
    demoNote:"Demo preview (not connected to the desktop) — drives are made up"},
  ko:{menuFile:"파일",menuEdit:"편집",menuTools:"도구",menuHelp:"도움말",
    refreshMounts:"연결된 드라이브 새로고침",quit:"종료",copyMounts:"연결 목록 복사",
    clearForm:"입력 지우기",settings:"설정",about:"정보",close:"닫기",cancel:"취소",
    manualOnly:"버튼으로만 — 자동 연결 없음",
    connectTitle:"네트워크 드라이브 연결 (SMB · NFS)",
    bmName:"북마크 이름",bmNamePh:"집 NAS",
    address:"주소",addressPh:"smb://192.168.0.10/공유 또는 nfs://192.168.0.82/home/z/stock",
    account:"계정 (선택)",password:"비밀번호 (선택)",
    anonymous:"익명 / 게스트 (계정 없음)",
    passHint:"비밀번호는 연결할 때만 쓰거나, 북마크를 저장할 때 북마크 파일(본인만 읽기, 0600) 안에만 저장돼요. 화면이나 로그에 나오지 않아요. 수정할 때 비워두면 저장된 비밀번호가 그대로 유지돼요.",
    connect:"연결",saveBookmark:"☆ 북마크 저장",cancelEdit:"수정 취소",
    editing:(name)=>`북마크 “${name}” 수정 중 — 북마크 저장을 누르면 반영돼요.`,
    bookmarksTitle:"☆ 북마크",noBookmarks:"아직 북마크가 없어요. 위에 입력하고 ☆ 북마크 저장을 눌러주세요.",
    mountsTitle:"연결된 네트워크 드라이브",refresh:"새로고침",
    mountCount:(n)=>`연결된 드라이브 ${n}개`,
    noMounts:"지금 연결된 네트워크 드라이브가 없어요.",
    mountsHint:"시스템 마운트 목록에서 SMB·NFS·rclone·GVfs만 보여줘요. 폴더 열기는 파일 관리자로 그 폴더를 열어요. 연결 해제는 먼저 확인하고, 여기 보이는 드라이브만 해제해요.",
    mounted:"● 연결됨",openFolder:"폴더 열기",copyPath:"경로 복사",disconnect:"연결 해제",
    edit:"수정",del:"삭제",hasPassword:"비밀번호 저장됨",guest:"게스트",
    confirmConnectTitle:"이 드라이브를 연결할까요?",
    confirmConnectBody:(url,user,anon,hasPass)=>
      `주소: ${url}\n계정: ${anon ? "익명 / 게스트" : (user || "(시스템 기본값)")}\n비밀번호: ${anon ? "없음 (게스트)" : (hasPass ? "입력/저장됨 (숨김)" : "입력 안 함")}\n\n이 주소만 gio mount로 연결해요. 다른 것은 연결하지 않아요.`,
    confirmDisconnectTitle:"이 드라이브 연결을 해제할까요?",
    confirmDisconnectBody:(mp,src)=>`폴더: ${mp}\n원본: ${src}\n\n이 드라이브에서 열어둔 파일은 닫히거나 오류가 날 수 있어요. 드라이브와 파일 자체는 지워지지 않아요.`,
    confirmDeleteTitle:"이 북마크를 삭제할까요?",
    confirmDeleteBody:(name,url)=>`북마크: ${name}\n주소: ${url}\n\n저장된 북마크(와 저장된 비밀번호)만 지워져요. 연결된 드라이브는 그대로 연결돼 있어요.`,
    confirmRun:"실행",
    connecting:(url)=>`${url} 연결 중… (최대 60초)`,
    disconnecting:(mp)=>`${mp} 연결 해제 중…`,
    opening:(mp)=>`${mp} 여는 중…`,
    refreshing:"연결된 드라이브 새로고침 중…",
    needAddress:"주소를 먼저 입력하세요. 예: smb://192.168.0.10/공유",
    badAddress:"주소는 smb:// 또는 nfs://로 시작하고 공백이 없어야 해요. 비밀번호는 주소에 넣지 말고 비밀번호 칸에 넣으세요.",
    saved:(name)=>`북마크를 저장했어요: ${name}`,
    deleted:(name)=>`북마크를 삭제했어요: ${name}`,
    copied:"복사했어요",copyFailed:"복사에 실패했어요",failed:"실패했어요",
    imported:(n)=>`BuffloExplorer 네트워크 북마크 ${n}개를 가져왔어요.`,
    gioMissing:"gio를 찾지 못해서 연결이 실패해요. gvfs를 설치하세요 (Ubuntu: gvfs gvfs-backends, Arch: gvfs gvfs-smb gvfs-nfs). --install-deps로도 설치돼요.",
    theme:"테마",language:"언어",saveClose:"저장하고 닫기",
    settingsSaved:"설정을 저장했어요",dataFile:"설정 파일: ",bmFile:"북마크 파일 (0600): ",
    aboutText:"리눅스 SMB·NFS 네트워크 드라이브 앱으로, BuffloExplorer에서 분리했어요. 주소(smb://호스트/공유, nfs://호스트/경로)로 시스템 gvfs를 통해 연결하고, 북마크를 저장하고, 연결된 드라이브를 보고, 폴더를 열고, 연결을 해제해요. 저절로 연결되는 것은 없어요: 모든 연결·해제는 버튼과 미리보기 확인을 기다려요. 저장된 비밀번호는 본인만 읽는 북마크 파일 안에만 있어요. WebDAV·FTP·SSH는 이 앱에 없어요.",
    demoNote:"데모 미리보기 (데스크톱과 연결 안 됨) — 드라이브는 가짜예요"}
};

let settings = {theme:"caramel",lang:"en"};
let dataPathStr = "", bmPathStr = "";
let bookmarks = [];
let mounts = [];
let editIndex = -1;
let busy = false;
let confirmAction = null;
const $ = (id) => document.getElementById(id);
const t = () => I18N[settings.lang === "ko" ? "ko" : "en"];

function toast(msg) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(toast._timer);
  toast._timer = setTimeout(() => el.classList.add("hidden"), 3200);
}

// --- common progress status window: task name, current item, indeterminate ---
function progEnsure() {
  if (document.getElementById("progOverlay")) return;
  const d = document.createElement("div");
  d.id = "progOverlay"; d.hidden = true;
  d.innerHTML = '<div class="prog-card" role="status" aria-live="polite">' +
    '<div class="prog-title" id="progTitle"></div>' +
    '<div class="prog-item" id="progItem"></div>' +
    '<div class="prog-track"><div class="prog-fill indet" id="progFill"></div></div>' +
    '<div class="prog-meta"><span id="progPct"></span><span id="progCount"></span></div></div>';
  document.body.appendChild(d);
}
function progShow(title, item) {
  progEnsure();
  document.getElementById("progTitle").textContent = title || "";
  const it = document.getElementById("progItem");
  it.textContent = item || ""; it.title = item || "";
  document.getElementById("progOverlay").hidden = false;
}
function progHide() {
  const d = document.getElementById("progOverlay");
  if (d) d.hidden = true;
}

function showResult(kind, text) {
  const bar = $("resultBar");
  bar.className = "result " + kind;
  $("resultText").textContent = text;
  bar.classList.remove("hidden");
}

async function call(cmd, args) {
  if (DEMO) return null;
  return invoke(cmd, args);
}

// Preview + confirm before anything that mounts, unmounts or deletes.
function askConfirm(title, body, action) {
  $("confirmTitle").textContent = title;
  $("confirmBody").textContent = body;
  confirmAction = action;
  $("confirmPanel").classList.remove("hidden");
}
$("confirmCancel").onclick = () => {
  confirmAction = null;
  $("confirmPanel").classList.add("hidden");
};
$("confirmOk").onclick = async () => {
  const action = confirmAction;
  confirmAction = null;
  $("confirmPanel").classList.add("hidden");
  if (action) await action();
};

function formValues() {
  return {
    name: $("fName").value.trim(),
    url: $("fUrl").value.trim(),
    username: $("fUser").value.trim(),
    password: $("fPass").value,
    anonymous: $("fAnon").checked
  };
}
function validUrl(url) {
  return /^(smb|nfs):\/\/[^\s]+$/.test(url) &&
    !/^(smb|nfs):\/\/[^/@\s]+:[^/@\s]*@/.test(url);
}
function clearForm() {
  $("fName").value = ""; $("fUrl").value = "";
  $("fUser").value = ""; $("fPass").value = "";
  $("fAnon").checked = false;
  editIndex = -1;
  renderEditNote();
}
function renderEditNote() {
  const editing = editIndex >= 0 && bookmarks[editIndex];
  $("editNote").textContent = editing ? t().editing(bookmarks[editIndex].name) : "";
  $("cancelEditBtn").classList.toggle("hidden", !editing);
}

function el(tag, cls, text) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text;
  return e;
}
function actionBtn(label, fn, cls) {
  const b = el("button", cls || "", label);
  b.onclick = fn;
  return b;
}

function renderBookmarks() {
  const list = $("bmList");
  list.innerHTML = "";
  if (!bookmarks.length) {
    list.appendChild(el("div", "empty-note", t().noBookmarks));
    return;
  }
  bookmarks.forEach((b, i) => {
    const card = el("div", "drive-card");
    const head = el("div", "drive-head");
    head.appendChild(el("span", "kind", b.url.startsWith("nfs://") ? "NFS" : "SMB"));
    head.appendChild(el("span", "drive-name", b.name));
    card.appendChild(head);
    const bits = [b.url];
    if (b.anonymous) bits.push(t().guest);
    else if (b.username) bits.push(b.username);
    if (b.has_password) bits.push(t().hasPassword);
    card.appendChild(el("div", "drive-sub", bits.join(" · ")));
    const actions = el("div", "drive-actions");
    actions.appendChild(actionBtn(t().connect, () => askConnectBookmark(i), "primary"));
    actions.appendChild(actionBtn(t().edit, () => editBookmark(i)));
    actions.appendChild(actionBtn(t().del, () => askDeleteBookmark(i)));
    card.appendChild(actions);
    list.appendChild(card);
  });
}

function renderMounts() {
  const list = $("mountList");
  list.innerHTML = "";
  $("mountCount").textContent = t().mountCount(mounts.length);
  if (!mounts.length) {
    list.appendChild(el("div", "empty-note", t().noMounts));
    return;
  }
  mounts.forEach((m) => {
    const card = el("div", "drive-card");
    const head = el("div", "drive-head");
    head.appendChild(el("span", "kind", m.kind));
    head.appendChild(el("span", "drive-name", m.mountpoint));
    head.appendChild(el("span", "state-on", t().mounted));
    card.appendChild(head);
    card.appendChild(el("div", "drive-sub", `${m.source} · ${m.fstype}`));
    const actions = el("div", "drive-actions");
    actions.appendChild(actionBtn(t().openFolder, () => openFolder(m), "primary"));
    actions.appendChild(actionBtn(t().copyPath, async () => {
      try { await navigator.clipboard.writeText(m.mountpoint); toast(t().copied); }
      catch { toast(t().copyFailed); }
    }));
    actions.appendChild(actionBtn(t().disconnect, () => askDisconnect(m)));
    card.appendChild(actions);
    list.appendChild(card);
  });
}

async function refreshMounts(announce) {
  if (busy) return;
  busy = true;
  if (announce) progShow(t().refresh, t().refreshing);
  try {
    mounts = DEMO ? demoMounts() : (await call("get_mounts")) || [];
    renderMounts();
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
  } finally {
    progHide();
    busy = false;
  }
}

function demoMounts() {
  return [
    {source:"//192.168.0.10/media", mountpoint:"/run/user/1000/gvfs/smb-share:server=192.168.0.10,share=media", fstype:"fuse.gvfsd-fuse", kind:"GVfs"},
    {source:"192.168.0.82:/home/z/stock", mountpoint:"/mnt/stock", fstype:"nfs4", kind:"NFS"}
  ];
}
function demoBookmarks() {
  return [
    {name:"Home NAS", url:"smb://192.168.0.10/media", username:"bufflo", has_password:true, anonymous:false},
    {name:"Server stock", url:"nfs://192.168.0.82/home/z/stock", username:"", has_password:false, anonymous:false}
  ];
}

async function runBusy(title, item, fn) {
  if (busy) return;
  busy = true;
  progShow(title, item);
  try {
    const message = await fn();
    if (message) { showResult("ok", message); toast(message.split("\n")[0]); }
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
  } finally {
    progHide();
    busy = false;
  }
}

function askConnectForm() {
  const f = formValues();
  if (!f.url) { showResult("fail", t().needAddress); $("fUrl").focus(); return; }
  if (!validUrl(f.url)) { showResult("fail", t().badAddress); $("fUrl").focus(); return; }
  askConfirm(t().confirmConnectTitle,
    t().confirmConnectBody(f.url, f.username, f.anonymous, !!f.password),
    () => runBusy(t().connect, t().connecting(f.url), async () => {
      if (DEMO) { mounts = demoMounts(); renderMounts(); return `Connected: ${f.url}`; }
      const r = await call("connect_drive", f);
      mounts = r.mounts || [];
      renderMounts();
      $("fPass").value = "";
      return r.message;
    }));
}

function askConnectBookmark(i) {
  const b = bookmarks[i];
  if (!b) return;
  askConfirm(t().confirmConnectTitle,
    t().confirmConnectBody(b.url, b.username, b.anonymous, b.has_password),
    () => runBusy(t().connect, t().connecting(b.url), async () => {
      if (DEMO) { mounts = demoMounts(); renderMounts(); return `Connected: ${b.url}`; }
      const r = await call("connect_bookmark", {index: i});
      mounts = r.mounts || [];
      renderMounts();
      return r.message;
    }));
}

function askDisconnect(m) {
  askConfirm(t().confirmDisconnectTitle,
    t().confirmDisconnectBody(m.mountpoint, m.source),
    () => runBusy(t().disconnect, t().disconnecting(m.mountpoint), async () => {
      if (DEMO) {
        mounts = mounts.filter(x => x.mountpoint !== m.mountpoint);
        renderMounts();
        return `Disconnected: ${m.mountpoint}`;
      }
      const r = await call("disconnect_drive", {mountpoint: m.mountpoint});
      mounts = r.mounts || [];
      renderMounts();
      return r.message;
    }));
}

function openFolder(m) {
  runBusy(t().openFolder, t().opening(m.mountpoint), async () => {
    if (DEMO) return `Opened folder: ${m.mountpoint}`;
    return call("open_folder", {mountpoint: m.mountpoint});
  });
}

function editBookmark(i) {
  const b = bookmarks[i];
  if (!b) return;
  editIndex = i;
  $("fName").value = b.name;
  $("fUrl").value = b.url;
  $("fUser").value = b.username || "";
  $("fPass").value = "";           // saved password never comes back here
  $("fAnon").checked = !!b.anonymous;
  renderEditNote();
  $("fName").focus();
}

function askDeleteBookmark(i) {
  const b = bookmarks[i];
  if (!b) return;
  askConfirm(t().confirmDeleteTitle,
    t().confirmDeleteBody(b.name, b.url),
    () => runBusy(t().del, b.name, async () => {
      if (DEMO) bookmarks.splice(i, 1);
      else bookmarks = await call("bookmark_delete", {index: i});
      if (editIndex === i) clearForm();
      renderBookmarks();
      return t().deleted(b.name);
    }));
}

async function saveBookmark() {
  const f = formValues();
  if (!f.url) { showResult("fail", t().needAddress); $("fUrl").focus(); return; }
  if (!validUrl(f.url)) { showResult("fail", t().badAddress); $("fUrl").focus(); return; }
  await runBusy(t().saveBookmark, f.name || f.url, async () => {
    if (DEMO) {
      const view = {name: f.name || f.url, url: f.url, username: f.username,
        has_password: !!f.password || (editIndex >= 0 && bookmarks[editIndex]?.has_password),
        anonymous: f.anonymous};
      if (editIndex >= 0) bookmarks[editIndex] = view; else bookmarks.push(view);
    } else {
      bookmarks = await call("bookmark_save", {
        index: editIndex, name: f.name, url: f.url, username: f.username,
        password: f.password, anonymous: f.anonymous,
        keepPassword: editIndex >= 0 && !f.password
      });
    }
    const name = f.name || f.url;
    clearForm();
    renderBookmarks();
    return t().saved(name);
  });
}

async function saveSettings(announce) {
  if (DEMO) { if (announce) toast(t().settingsSaved); return; }
  try {
    await call("save_settings", {settings});
    if (announce) { showResult("ok", t().settingsSaved); toast(t().settingsSaved); }
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
  }
}

function applyLangTheme() {
  document.documentElement.dataset.theme = settings.theme || "caramel";
  document.documentElement.lang = settings.lang || "en";
  document.querySelectorAll("[data-i18n]").forEach(elm => {
    const v = t()[elm.dataset.i18n];
    if (typeof v === "string") elm.textContent = v;
  });
  $("fName").placeholder = t().bmNamePh;
  $("fUrl").placeholder = t().addressPh;
  if (dataPathStr) $("dataPath").textContent = t().dataFile + dataPathStr;
  if (bmPathStr) $("bmPath").textContent = t().bmFile + bmPathStr;
  renderBookmarks();
  renderMounts();
  renderEditNote();
}

// --- menus ---
document.querySelectorAll(".menu-btn").forEach(btn => {
  btn.onclick = (e) => {
    e.stopPropagation();
    const list = $("menu-" + btn.dataset.menu);
    const wasHidden = list.classList.contains("hidden");
    document.querySelectorAll(".menu-list").forEach(m => m.classList.add("hidden"));
    document.querySelectorAll(".menu-btn").forEach(b => b.classList.remove("open"));
    if (wasHidden) { list.classList.remove("hidden"); btn.classList.add("open"); }
  };
});
document.addEventListener("click", () => {
  document.querySelectorAll(".menu-list").forEach(m => m.classList.add("hidden"));
  document.querySelectorAll(".menu-btn").forEach(b => b.classList.remove("open"));
});

$("mRefresh").onclick = () => refreshMounts(true);
$("refreshBtn").onclick = () => refreshMounts(true);
$("mQuit").onclick = () => { if (!DEMO) call("quit"); };
$("mClear").onclick = clearForm;
$("mCopy").onclick = async () => {
  const text = mounts.map(m => `${m.kind} ${m.source} -> ${m.mountpoint}`).join("\n");
  try { await navigator.clipboard.writeText(text); toast(t().copied); }
  catch { toast(t().copyFailed); }
};
$("mSettings").onclick = () => {
  $("setTheme").value = settings.theme;
  $("setLang").value = settings.lang;
  $("settingsPanel").classList.remove("hidden");
};
$("mAbout").onclick = () => $("aboutPanel").classList.remove("hidden");
$("aboutClose").onclick = () => $("aboutPanel").classList.add("hidden");
$("settingsClose").onclick = () => {
  settings.theme = $("setTheme").value;
  settings.lang = $("setLang").value;
  $("settingsPanel").classList.add("hidden");
  applyLangTheme();
  saveSettings(true);
};
$("resultClose").onclick = () => $("resultBar").classList.add("hidden");
$("connectBtn").onclick = askConnectForm;
$("saveBtn").onclick = saveBookmark;
$("cancelEditBtn").onclick = clearForm;
$("fUrl").addEventListener("keydown", (e) => { if (e.key === "Enter") askConnectForm(); });

async function init() {
  const themeSel = $("setTheme");
  for (const name of THEMES) {
    const o = document.createElement("option");
    o.value = name;
    o.textContent = THEME_LABELS[name] || name;
    themeSel.appendChild(o);
  }
  if (!DEMO) {
    try {
      const state = await call("get_state");
      if (state?.settings) settings = {...settings, ...state.settings};
      dataPathStr = state?.data_path || "";
      bmPathStr = state?.bookmarks_path || "";
      if (state && state.gio_available === false) $("gioNote").textContent = t().gioMissing;
      bookmarks = (await call("bookmarks_load")) || [];
      if (state?.imported_bookmarks > 0) {
        showResult("ok", t().imported(state.imported_bookmarks));
        toast(t().imported(state.imported_bookmarks));
      }
    } catch (e) {
      $("status").textContent = `${t().failed}: ${e}`;
    }
  } else {
    $("status").textContent = t().demoNote;
    bookmarks = demoBookmarks();
  }
  applyLangTheme();
  // Reading the mount list once at startup is display only.
  // Connecting and disconnecting wait for their buttons, always.
  refreshMounts(false);
}
init();

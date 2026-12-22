pub const MOBILE_HTML: &str = r##"<!doctype html>
<html lang="ru">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta name="color-scheme" content="light dark">
<title>QRDrop</title>
<style>
:root {
  --bg: #f2f2f7;
  --surface: #ffffff;
  --surface-2: rgba(120, 120, 128, 0.12);
  --text: #1c1c1e;
  --muted: #6e6e73;
  --border: rgba(60, 60, 67, 0.12);
  --accent: #007aff;
  --accent-press: #0062cc;
  --ok: #34c759;
  --warn: #ff9f0a;
  --err: #ff3b30;
  --shadow: 0 8px 28px rgba(0,0,0,0.06);
  --radius: 20px;
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #000000;
    --surface: #1c1c1e;
    --surface-2: rgba(118, 118, 128, 0.24);
    --text: #f5f5f7;
    --muted: #98989f;
    --border: rgba(255, 255, 255, 0.1);
    --accent: #0a84ff;
    --accent-press: #409cff;
    --shadow: 0 10px 30px rgba(0,0,0,0.45);
  }
}
* { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
html, body {
  margin: 0; padding: 0;
  background: var(--bg);
  color: var(--text);
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif;
  -webkit-font-smoothing: antialiased;
}
body {
  min-height: 100dvh;
  padding: max(18px, env(safe-area-inset-top)) 16px max(26px, env(safe-area-inset-bottom));
}
.wrap {
  max-width: 520px;
  margin: 0 auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 2px 4px;
}
.brand {
  display: flex;
  align-items: center;
  gap: 9px;
  font-size: 17px;
  font-weight: 700;
  letter-spacing: -0.02em;
}
.brand-dot {
  width: 26px; height: 26px; border-radius: 8px;
  background: linear-gradient(135deg, #1c7eff, #5c44ff);
  display: grid; place-items: center;
  box-shadow: 0 3px 10px rgba(28,126,255,0.35);
}
.brand-dot svg { width: 15px; height: 15px; fill: #fff; }
.seg {
  display: inline-flex;
  background: var(--surface-2);
  padding: 3px;
  border-radius: 11px;
  gap: 2px;
}
.seg button {
  border: 0;
  background: transparent;
  color: var(--muted);
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  padding: 6px 12px;
  border-radius: 8.5px;
  cursor: pointer;
  transition: background .18s ease, color .18s ease, box-shadow .18s ease;
}
.seg button.active {
  background: var(--surface);
  color: var(--text);
  box-shadow: 0 1px 4px rgba(0,0,0,0.12);
}
.card {
  background: var(--surface);
  border-radius: var(--radius);
  border: 1px solid var(--border);
  box-shadow: var(--shadow);
  padding: 18px;
}
.hero-media {
  width: 100%;
  border-radius: 14px;
  overflow: hidden;
  background: #000;
  display: flex;
  align-items: center;
  justify-content: center;
}
.hero-media img {
  width: 100%;
  max-height: 62dvh;
  object-fit: contain;
  display: block;
  background: var(--bg);
}
.hero-media video {
  width: 100%;
  max-height: 58dvh;
  display: block;
  background: #000;
}
.file-meta {
  margin-top: 14px;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.file-name {
  font-size: 15px;
  font-weight: 600;
  word-break: break-word;
}
.file-sub {
  font-size: 13px;
  color: var(--muted);
}
.hint {
  margin-top: 12px;
  padding: 10px 12px;
  border-radius: 12px;
  background: var(--surface-2);
  color: var(--muted);
  font-size: 13px;
  line-height: 1.38;
}
.hint strong { color: var(--text); font-weight: 600; }
.hint.warn {
  background: rgba(255, 159, 10, 0.14);
  color: var(--text);
}
.btn {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  width: 100%;
  border: 0;
  border-radius: 14px;
  padding: 14px 16px;
  font: inherit;
  font-size: 15px;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
  transition: transform .1s ease, background .15s ease, opacity .15s ease;
}
.btn:active { transform: scale(0.985); }
.btn-primary {
  background: var(--accent);
  color: #fff;
  margin-top: 14px;
}
.btn-primary:active { background: var(--accent-press); }
.btn-secondary {
  background: var(--surface-2);
  color: var(--text);
  margin-top: 10px;
}
.btn-ghost {
  background: transparent;
  color: var(--accent);
  padding: 10px;
  font-size: 14px;
}
.grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 10px;
  margin-top: 14px;
}
.tile {
  background: var(--bg);
  border-radius: 14px;
  overflow: hidden;
  border: 1px solid var(--border);
  display: flex;
  flex-direction: column;
}
.tile-thumb {
  aspect-ratio: 1 / 1;
  background: var(--surface-2);
  display: grid;
  place-items: center;
  overflow: hidden;
  position: relative;
  cursor: pointer;
}
.tile-thumb img {
  width: 100%; height: 100%; object-fit: cover; display: block;
}
.badge {
  position: absolute;
  left: 8px; bottom: 8px;
  background: rgba(0,0,0,0.68);
  color: #fff;
  font-size: 11px;
  font-weight: 600;
  padding: 3px 7px;
  border-radius: 6px;
  backdrop-filter: blur(8px);
}
.tile-icon {
  width: 40px; height: 40px; border-radius: 12px;
  background: var(--surface);
  display: grid; place-items: center;
  color: var(--accent);
  font-weight: 700;
  font-size: 12px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.08);
}
.tile-info {
  padding: 8px 10px 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.tile-name {
  font-size: 12.5px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.tile-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 12px;
  color: var(--muted);
}
.tile-dl {
  color: var(--accent);
  font-weight: 600;
  text-decoration: none;
  padding: 2px 4px;
}
.upload-box {
  text-align: center;
  padding: 8px 4px 2px;
}
.upload-icon {
  width: 58px; height: 58px;
  border-radius: 18px;
  background: rgba(10, 132, 255, 0.14);
  color: var(--accent);
  display: grid; place-items: center;
  margin: 0 auto 14px;
}
.upload-icon svg { width: 28px; height: 28px; }
h1 {
  margin: 0 0 6px;
  font-size: 20px;
  letter-spacing: -0.02em;
}
p.lead {
  margin: 0 0 6px;
  font-size: 14px;
  color: var(--muted);
  line-height: 1.4;
}
.q-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 14px;
}
.q-item {
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 13px;
  padding: 11px 12px;
}
.q-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 10px;
  font-size: 13.5px;
}
.q-name {
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.q-stat {
  font-size: 12.5px;
  color: var(--muted);
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.q-stat.ok { color: var(--ok); font-weight: 600; }
.q-stat.err { color: var(--err); font-weight: 600; }
.bar {
  margin-top: 8px;
  height: 5px;
  border-radius: 99px;
  background: var(--surface-2);
  overflow: hidden;
}
.bar > i {
  display: block;
  height: 100%;
  width: 0%;
  border-radius: 99px;
  background: var(--accent);
  transition: width .12s linear;
}
.bar > i.ok { background: var(--ok); }
.bar > i.err { background: var(--err); }
.lightbox {
  position: fixed;
  inset: 0;
  background: rgba(0,0,0,0.92);
  z-index: 50;
  display: none;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: max(20px, env(safe-area-inset-top)) 16px max(24px, env(safe-area-inset-bottom));
  gap: 14px;
}
.lightbox.open { display: flex; }
.lightbox img, .lightbox video {
  max-width: 100%;
  max-height: 70dvh;
  border-radius: 12px;
  object-fit: contain;
}
.lightbox-tip {
  color: rgba(255,255,255,0.82);
  font-size: 13.5px;
  text-align: center;
}
.lightbox-actions {
  display: flex;
  gap: 10px;
  width: 100%;
  max-width: 360px;
}
.lightbox-actions .btn { margin-top: 0; }
.hidden { display: none !important; }
.empty {
  text-align: center;
  padding: 22px 10px;
  color: var(--muted);
  font-size: 14px;
}
.summary {
  margin-top: 14px;
  padding: 12px 14px;
  border-radius: 13px;
  background: rgba(52, 199, 89, 0.14);
  color: var(--text);
  font-size: 14px;
  font-weight: 600;
  text-align: center;
}
.retry-link {
  background: none; border: 0; color: var(--accent);
  font: inherit; font-size: 12.5px; font-weight: 600;
  padding: 4px 0 0; cursor: pointer;
}
</style>
</head>
<body>
<div class="wrap">
  <div class="topbar">
    <div class="brand">
      <div class="brand-dot">
        <svg viewBox="0 0 24 24"><path d="M3 3h8v8H3V3zm2 2v4h4V5H5zm8-2h8v8h-8V3zm2 2v4h4V5h-4zM3 13h8v8H3v-8zm2 2v4h4v-4H5zm10 0h2v2h-2v-2zm4-2h2v4h-2v-4zm-4 6h4v2h-4v-2zm4-2h2v4h-2v-4z"/></svg>
      </div>
      <span>QRDrop</span>
    </div>
    <div class="seg" id="tabs">
      <button type="button" data-tab="receive" id="tab-receive">Получить</button>
      <button type="button" data-tab="upload" id="tab-upload">На ПК</button>
    </div>
  </div>

  <div id="view-receive" class="card hidden"></div>

  <div id="view-upload" class="card hidden">
    <div class="upload-box">
      <div class="upload-icon">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
          <polyline points="17 8 12 3 7 8"/>
          <line x1="12" y1="3" x2="12" y2="15"/>
        </svg>
      </div>
      <h1>Отправить на ПК</h1>
      <p class="lead">Файлы передаются напрямую по Wi-Fi в оригинальном качестве.</p>
    </div>

    <input id="pick-media" type="file" accept="image/*,video/*" multiple class="hidden">
    <input id="pick-any" type="file" multiple class="hidden">

    <button type="button" class="btn btn-primary" id="btn-pick-media">Выбрать фото и видео</button>
    <button type="button" class="btn btn-secondary" id="btn-pick-any">Выбрать любые файлы</button>

    <div class="hint" id="ios-tip">
      <strong>Совет для iPhone:</strong> чтобы отправить HEIC или видео без конвертации, внизу окна выбора фото нажмите <strong>«Параметры» → «Текущий»</strong>.
    </div>

    <div class="hint warn hidden" id="upload-warn">
      <strong>Идёт передача (<span id="progress-counter">0 из 0</span>).</strong> Не закрывайте страницу и не блокируйте экран до завершения.
    </div>

    <div class="summary hidden" id="upload-summary"></div>
    <div class="q-list hidden" id="upload-list"></div>
  </div>
</div>

<div class="lightbox" id="lightbox">
  <div id="lb-media"></div>
  <div class="lightbox-tip" id="lb-tip"></div>
  <div class="lightbox-actions">
    <a class="btn btn-primary" id="lb-dl" href="#">Скачать</a>
    <button type="button" class="btn btn-secondary" id="lb-close">Закрыть</button>
  </div>
</div>

<script>
(() => {
  const basePath = location.pathname.replace(/\/$/, "");
  const isIOS = /iP(hone|ad|od)/.test(navigator.userAgent) ||
    (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
  const clientId = "m_" + Math.random().toString(36).slice(2, 10);

  const tabReceive = document.getElementById("tab-receive");
  const tabUpload = document.getElementById("tab-upload");
  const viewReceive = document.getElementById("view-receive");
  const viewUpload = document.getElementById("view-upload");
  const iosTip = document.getElementById("ios-tip");

  if (!isIOS) iosTip.classList.add("hidden");

  let currentFiles = [];
  let uploading = false;

  function fmtBytes(bytes) {
    if (!bytes) return "0 Б";
    const u = ["Б", "КБ", "МБ", "ГБ", "ТБ"];
    let i = 0, n = bytes;
    while (n >= 1024 && i < u.length - 1) { n /= 1024; i++; }
    return (n < 10 && i > 0 ? n.toFixed(1) : Math.round(n)) + " " + u[i];
  }

  function esc(s) {
    return String(s).replace(/[&<>"']/g, c => ({
      "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
    }[c]));
  }

  function setTab(tab) {
    const isRec = tab === "receive";
    tabReceive.classList.toggle("active", isRec);
    tabUpload.classList.toggle("active", !isRec);
    viewReceive.classList.toggle("hidden", !isRec);
    viewUpload.classList.toggle("hidden", isRec);
  }

  tabReceive.addEventListener("click", () => setTab("receive"));
  tabUpload.addEventListener("click", () => setTab("upload"));

  function openLightbox(file) {
    const lb = document.getElementById("lightbox");
    const media = document.getElementById("lb-media");
    const tip = document.getElementById("lb-tip");
    const dl = document.getElementById("lb-dl");
    const url = `${basePath}/file/${encodeURIComponent(file.id)}`;
    media.innerHTML = "";
    if (file.kind === "image") {
      const img = document.createElement("img");
      img.src = url;
      img.alt = file.name;
      media.appendChild(img);
      tip.textContent = isIOS
        ? "Зажмите фото пальцем → «Сохранить в Фото»"
        : "Нажмите «Скачать», чтобы сохранить оригинал";
    } else if (file.kind === "video") {
      const v = document.createElement("video");
      v.src = url;
      v.controls = true;
      v.playsInline = true;
      v.autoplay = true;
      media.appendChild(v);
      tip.textContent = isIOS
        ? "Нажмите «Скачать», чтобы сохранить видео в «Файлы»"
        : file.name;
    }
    dl.href = `${url}?download=1`;
    dl.setAttribute("download", file.name);
    lb.classList.add("open");
  }

  document.getElementById("lb-close").addEventListener("click", () => {
    const lb = document.getElementById("lightbox");
    document.getElementById("lb-media").innerHTML = "";
    lb.classList.remove("open");
  });

  function renderReceive(files, totalSize) {
    if (!files.length) {
      viewReceive.innerHTML = `
        <div class="empty">
          <p style="margin:0 0 10px;font-weight:600;color:var(--text)">На ПК сейчас нет выбранных файлов</p>
          <p style="margin:0">Перетащите фото или видео в окно QRDrop на компьютере — или отправьте файлы с телефона.</p>
          <button type="button" class="btn btn-primary" id="go-upload-empty">Отправить с телефона на ПК</button>
        </div>`;
      const btn = document.getElementById("go-upload-empty");
      if (btn) btn.addEventListener("click", () => setTab("upload"));
      return;
    }

    if (files.length === 1) {
      const f = files[0];
      const url = `${basePath}/file/${encodeURIComponent(f.id)}`;
      const dlUrl = `${url}?download=1`;
      let mediaHtml = "";
      let hintHtml = "";

      if (f.kind === "image") {
        mediaHtml = `<div class="hero-media"><img src="${url}" alt="${esc(f.name)}"></div>`;
        if (isIOS) {
          hintHtml = `<div class="hint"><strong>iPhone:</strong> зажмите фото пальцем и выберите <strong>«Сохранить в Фото»</strong> — так оно попадёт сразу в галерею.</div>`;
        }
      } else if (f.kind === "video") {
        mediaHtml = `<div class="hero-media"><video src="${url}" controls playsinline preload="metadata"></video></div>`;
        if (isIOS) {
          hintHtml = `<div class="hint">На iPhone видео сохранится в <strong>«Файлы» → «Загрузки»</strong>.</div>`;
        }
      }

      viewReceive.innerHTML = `
        ${mediaHtml}
        <div class="file-meta">
          <div class="file-name">${esc(f.name)}</div>
          <div class="file-sub">${fmtBytes(f.size)}</div>
        </div>
        ${hintHtml}
        <a class="btn btn-primary" href="${dlUrl}" download="${esc(f.name)}">Скачать${f.kind === "video" ? " видео" : " оригинал"}</a>
        <button type="button" class="btn btn-ghost" id="switch-to-upload">Отправить фото с телефона на ПК →</button>`;
      document.getElementById("switch-to-upload").addEventListener("click", () => setTab("upload"));
      return;
    }

    const tiles = files.map((f, idx) => {
      const url = `${basePath}/file/${encodeURIComponent(f.id)}`;
      const dlUrl = `${url}?download=1`;
      let thumb = "";
      if (f.kind === "image") {
        thumb = `<img src="${url}" loading="lazy" alt="${esc(f.name)}">`;
      } else if (f.kind === "video") {
        thumb = `<div class="tile-icon">▶</div><span class="badge">Видео</span>`;
      } else {
        const ext = (f.name.split(".").pop() || "FILE").slice(0, 4).toUpperCase();
        thumb = `<div class="tile-icon">${esc(ext)}</div>`;
      }
      return `
        <div class="tile">
          <div class="tile-thumb" data-idx="${idx}">${thumb}</div>
          <div class="tile-info">
            <div class="tile-name" title="${esc(f.name)}">${esc(f.name)}</div>
            <div class="tile-row">
              <span>${fmtBytes(f.size)}</span>
              <a class="tile-dl" href="${dlUrl}" download="${esc(f.name)}">Скачать</a>
            </div>
          </div>
        </div>`;
    }).join("");

    viewReceive.innerHTML = `
      <h1 style="margin:0 0 4px">${files.length} файлов</h1>
      <p class="lead">Общий размер: ${fmtBytes(totalSize)}</p>
      <a class="btn btn-primary" href="${basePath}/zip" download="QRDrop-files.zip">Скачать всё (ZIP)</a>
      ${isIOS ? `<div class="hint">ZIP сохранится в <strong>«Файлы»</strong> — нажмите по нему, и iPhone сам распакует папку. Любое фото можно открыть выше и зажать для сохранения в «Фото».</div>` : ""}
      <div class="grid">${tiles}</div>
      <button type="button" class="btn btn-ghost" id="switch-to-upload" style="margin-top:8px">Отправить фото с телефона на ПК →</button>`;

    viewReceive.querySelectorAll(".tile-thumb").forEach(el => {
      el.addEventListener("click", () => {
        const f = currentFiles[Number(el.dataset.idx)];
        if (f && (f.kind === "image" || f.kind === "video")) openLightbox(f);
      });
    });
    document.getElementById("switch-to-upload").addEventListener("click", () => setTab("upload"));
  }

  // Sequential upload queue
  const pickMedia = document.getElementById("pick-media");
  const pickAny = document.getElementById("pick-any");
  const uploadWarn = document.getElementById("upload-warn");
  const progressCounter = document.getElementById("progress-counter");
  const uploadList = document.getElementById("upload-list");
  const uploadSummary = document.getElementById("upload-summary");

  document.getElementById("btn-pick-media").addEventListener("click", () => pickMedia.click());
  document.getElementById("btn-pick-any").addEventListener("click", () => pickAny.click());

  let queue = [];
  let doneCount = 0;

  function makeItemRow(item) {
    const row = document.createElement("div");
    row.className = "q-item";
    row.innerHTML = `
      <div class="q-head">
        <span class="q-name">${esc(item.file.name)}</span>
        <span class="q-stat" data-role="stat">Ожидание</span>
      </div>
      <div class="bar"><i data-role="bar"></i></div>
      <button type="button" class="retry-link hidden" data-role="retry">Повторить</button>`;
    item.el = row;
    item.statEl = row.querySelector('[data-role="stat"]');
    item.barEl = row.querySelector('[data-role="bar"]');
    item.retryEl = row.querySelector('[data-role="retry"]');
    item.retryEl.addEventListener("click", () => {
      item.status = "pending";
      item.retryEl.classList.add("hidden");
      item.barEl.className = "";
      item.barEl.style.width = "0%";
      item.statEl.className = "q-stat";
      item.statEl.textContent = "Ожидание";
      if (!uploading) processQueue();
    });
    uploadList.appendChild(row);
  }

  function sendOne(item) {
    return new Promise((resolve) => {
      const f = item.file;
      const url = `${basePath}/upload?name=${encodeURIComponent(f.name)}&size=${encodeURIComponent(f.size)}&client_id=${encodeURIComponent(clientId)}`;
      const xhr = new XMLHttpRequest();
      xhr.open("POST", url, true);
      xhr.setRequestHeader("Content-Type", "application/octet-stream");

      xhr.upload.onprogress = (ev) => {
        if (ev.lengthComputable && ev.total > 0) {
          const pct = Math.min(100, Math.round((ev.loaded / ev.total) * 100));
          item.barEl.style.width = pct + "%";
          item.statEl.textContent = pct + "%";
        }
      };

      xhr.onload = () => {
        if (xhr.status >= 200 && xhr.status < 300) {
          item.status = "done";
          item.barEl.style.width = "100%";
          item.barEl.classList.add("ok");
          item.statEl.className = "q-stat ok";
          item.statEl.textContent = "Готово";
        } else {
          item.status = "error";
          item.barEl.classList.add("err");
          item.statEl.className = "q-stat err";
          item.statEl.textContent = "Ошибка";
          item.retryEl.classList.remove("hidden");
        }
        resolve();
      };

      xhr.onerror = xhr.onabort = () => {
        item.status = "error";
        item.barEl.classList.add("err");
        item.statEl.className = "q-stat err";
        item.statEl.textContent = "Сбой сети";
        item.retryEl.classList.remove("hidden");
        resolve();
      };

      xhr.send(f);
    });
  }

  async function processQueue() {
    if (uploading) return;
    uploading = true;
    uploadSummary.classList.add("hidden");
    uploadList.classList.remove("hidden");

    while (true) {
      const next = queue.find(x => x.status === "pending");
      if (!next) break;
      const finished = queue.filter(x => x.status === "done").length;
      uploadWarn.classList.remove("hidden");
      progressCounter.textContent = `${finished + 1} из ${queue.length}`;
      next.status = "uploading";
      next.statEl.textContent = "Отправка…";
      await sendOne(next);
    }

    uploading = false;
    uploadWarn.classList.add("hidden");
    doneCount = queue.filter(x => x.status === "done").length;
    const errCount = queue.filter(x => x.status === "error").length;
    if (doneCount > 0 && errCount === 0) {
      uploadSummary.textContent = `Готово: загружено ${doneCount} ${doneCount === 1 ? "файл" : doneCount < 5 ? "файла" : "файлов"} на ПК`;
      uploadSummary.classList.remove("hidden");
    }
  }

  function handlePicked(fileList) {
    if (!fileList || !fileList.length) return;
    for (const file of fileList) {
      const item = { file, status: "pending" };
      queue.push(item);
      makeItemRow(item);
    }
    pickMedia.value = "";
    pickAny.value = "";
    processQueue();
  }

  pickMedia.addEventListener("change", () => handlePicked(pickMedia.files));
  pickAny.addEventListener("change", () => handlePicked(pickAny.files));

  async function init() {
    const params = new URLSearchParams(location.search);
    try {
      const res = await fetch(`${basePath}/api/info`, { cache: "no-store" });
      if (!res.ok) throw new Error("expired");
      const data = await res.json();
      currentFiles = data.files || [];
      renderReceive(currentFiles, data.totalSize || 0);
      if (params.get("mode") === "upload" || !currentFiles.length) {
        setTab("upload");
      } else {
        setTab("receive");
      }
    } catch {
      viewReceive.innerHTML = `<div class="empty"><p style="margin:0;color:var(--text);font-weight:600">Ссылка устарела</p><p style="margin:6px 0 0">Отсканируйте новый QR-код на ПК.</p></div>`;
      setTab("receive");
    }
  }

  init();
})();
</script>
</body>
</html>
"##;

(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  const segEl = document.querySelector(".segmented");
  const tabSend = document.getElementById("tab-send");
  const tabReceive = document.getElementById("tab-receive");
  const viewSend = document.getElementById("view-send");
  const viewReceive = document.getElementById("view-receive");

  const dropzone = document.getElementById("dropzone");
  const sendQrState = document.getElementById("send-qr-state");
  const sendQrBox = document.getElementById("send-qr-box");
  const recvQrBox = document.getElementById("recv-qr-box");
  const sendSummary = document.getElementById("send-summary");
  const fileList = document.getElementById("file-list");
  const filesChev = document.getElementById("files-chev");

  const ipSelect = document.getElementById("ip-select");
  const netDot = document.getElementById("net-dot");
  const saveDirPath = document.getElementById("save-dir-path");
  const serverError = document.getElementById("server-error");
  const toastEl = document.getElementById("toast");

  const transferCard = document.getElementById("transfer-card");
  const transferName = document.getElementById("transfer-name");
  const transferPct = document.getElementById("transfer-pct");
  const transferFill = document.getElementById("transfer-fill");
  const transferFoot = document.getElementById("transfer-foot");

  let state = null;
  let filesExpanded = false;
  let toastTimer = null;
  let doneResetTimer = null;
  let sessionReceivedCount = 0;

  function fmtBytes(bytes) {
    if (!bytes) return "0 Б";
    const units = ["Б", "КБ", "МБ", "ГБ", "ТБ"];
    let i = 0, n = bytes;
    while (n >= 1024 && i < units.length - 1) {
      n /= 1024;
      i++;
    }
    return (n < 10 && i > 0 ? n.toFixed(1).replace(".", ",") : Math.round(n)) + " " + units[i];
  }

  function pluralFiles(n) {
    const mod10 = n % 10;
    const mod100 = n % 100;
    if (mod10 === 1 && mod100 !== 11) return `${n} файл`;
    if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return `${n} файла`;
    return `${n} файлов`;
  }

  function showToast(msg) {
    toastEl.textContent = msg;
    toastEl.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toastEl.classList.remove("show"), 1800);
  }

  function esc(str) {
    return String(str).replace(/[&<>"']/g, c => ({
      "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
    }[c]));
  }

  function render(snap) {
    state = snap;
    const isReceive = snap.mode === "receive";

    segEl.classList.toggle("receive", isReceive);
    tabSend.classList.toggle("active", !isReceive);
    tabReceive.classList.toggle("active", isReceive);
    tabSend.setAttribute("aria-selected", String(!isReceive));
    tabReceive.setAttribute("aria-selected", String(isReceive));
    viewSend.classList.toggle("hidden", isReceive);
    viewReceive.classList.toggle("hidden", !isReceive);

    if (snap.serverError) {
      serverError.textContent = snap.serverError;
      serverError.classList.remove("hidden");
    } else {
      serverError.classList.add("hidden");
    }

    // QR SVGs
    sendQrBox.innerHTML = snap.qrSvg || "";
    recvQrBox.innerHTML = snap.qrSvg || "";

    // Send view
    const hasFiles = snap.files && snap.files.length > 0;
    dropzone.classList.toggle("hidden", hasFiles);
    sendQrState.classList.toggle("hidden", !hasFiles);

    if (hasFiles) {
      sendSummary.textContent = `${pluralFiles(snap.files.length)} · ${fmtBytes(snap.totalSize)}`;
      fileList.classList.toggle("hidden", !filesExpanded);
      filesChev.classList.toggle("open", filesExpanded);
      fileList.innerHTML = snap.files.map(f => `
        <div class="chip">
          <span class="chip-name" title="${esc(f.name)}">${esc(f.name)}</span>
          <span class="chip-size">${fmtBytes(f.size)}</span>
          <button type="button" class="chip-del" data-id="${esc(f.id)}" title="Убрать">×</button>
        </div>
      `).join("");
      fileList.querySelectorAll(".chip-del").forEach(btn => {
        btn.addEventListener("click", async () => {
          const next = await invoke("remove_file", { id: btn.dataset.id });
          render(next);
        });
      });
    } else {
      filesExpanded = false;
      fileList.classList.add("hidden");
    }

    // Save dir
    saveDirPath.textContent = snap.saveDir || "";
    saveDirPath.title = snap.saveDir || "";

    // Network interfaces
    const ifaces = snap.interfaces || [];
    if (!ifaces.length) {
      ipSelect.innerHTML = `<option value="127.0.0.1">Нет Wi-Fi / LAN (${snap.selectedIp})</option>`;
      netDot.classList.add("warn");
    } else {
      ipSelect.innerHTML = ifaces.map(i => {
        const tag = i.isVirtual ? " (вирт.)" : "";
        return `<option value="${esc(i.ip)}"${i.ip === snap.selectedIp ? " selected" : ""}>${esc(i.ip)} · ${esc(i.name)}${tag}</option>`;
      }).join("");
      netDot.classList.remove("warn");
    }
  }

  // Titlebar controls
  document.getElementById("btn-close").addEventListener("click", () => invoke("window_close_and_exit"));
  document.getElementById("btn-min").addEventListener("click", () => invoke("window_minimize"));
  document.getElementById("btn-tray").addEventListener("click", () => invoke("window_hide"));

  // Tabs
  tabSend.addEventListener("click", async () => render(await invoke("set_mode", { mode: "send" })));
  tabReceive.addEventListener("click", async () => render(await invoke("set_mode", { mode: "receive" })));

  // Send actions
  document.getElementById("btn-pick").addEventListener("click", async () => render(await invoke("pick_files")));
  document.getElementById("btn-add-more").addEventListener("click", async () => render(await invoke("pick_files")));
  document.getElementById("btn-clear").addEventListener("click", async () => {
    const next = await invoke("clear_files");
    render(next);
    showToast("Сессия очищена");
  });
  document.getElementById("btn-toggle-files").addEventListener("click", () => {
    filesExpanded = !filesExpanded;
    fileList.classList.toggle("hidden", !filesExpanded);
    filesChev.classList.toggle("open", filesExpanded);
  });

  // Receive actions
  document.getElementById("btn-change-dir").addEventListener("click", async () => render(await invoke("pick_save_dir")));
  document.getElementById("btn-open-dir").addEventListener("click", async () => {
    try {
      await invoke("open_save_dir");
    } catch (e) {
      showToast(String(e));
    }
  });

  // Network actions
  ipSelect.addEventListener("change", async () => {
    const next = await invoke("select_ip", { ip: ipSelect.value });
    render(next);
    showToast("QR обновлён");
  });

  document.getElementById("btn-copy-url").addEventListener("click", async () => {
    if (!state || !state.url) return;
    try {
      await navigator.clipboard.writeText(state.url);
      showToast("Ссылка скопирована");
    } catch {
      showToast(state.url);
    }
  });

  document.getElementById("btn-rotate").addEventListener("click", async () => {
    const next = await invoke("rotate_token");
    render(next);
    showToast("Новая ссылка и QR");
  });

  // Ctrl+V paste screenshot / image from clipboard
  window.addEventListener("paste", async (ev) => {
    const items = ev.clipboardData && ev.clipboardData.items;
    if (!items) return;
    for (const item of items) {
      if (item.kind === "file" && item.type.startsWith("image/")) {
        ev.preventDefault();
        const file = item.getAsFile();
        if (!file) continue;
        const buf = await file.arrayBuffer();
        const ext = (file.type.split("/")[1] || "png").replace("jpeg", "jpg");
        const name = file.name && file.name !== "image.png"
          ? file.name
          : `Скриншот_${new Date().toTimeString().slice(0, 8).replace(/:/g, "-")}.${ext}`;
        const next = await invoke("add_pasted_image", {
          bytes: Array.from(new Uint8Array(buf)),
          filename: name,
        });
        render(next);
        showToast("Изображение добавлено");
        return;
      }
    }
  });

  // Events from Rust backend
  listen("state-updated", (event) => {
    if (event.payload) render(event.payload);
  });

  listen("tauri://drag-enter", () => dropzone.classList.add("drag-over"));
  listen("tauri://drag-leave", () => dropzone.classList.remove("drag-over"));
  listen("tauri://drag-drop", () => dropzone.classList.remove("drag-over"));

  // Live upload progress (no persistent history kept)
  listen("upload-progress", (event) => {
    const p = event.payload;
    if (!p) return;
    clearTimeout(doneResetTimer);
    transferCard.classList.remove("hidden");

    const pct = p.total > 0 ? Math.min(100, Math.round((p.received / p.total) * 100)) : (p.done ? 100 : 0);
    transferName.textContent = p.savedName || p.fileName;
    transferPct.textContent = p.error ? "Ошибка" : p.done ? "Готово" : `${pct}%`;
    transferFill.style.width = `${pct}%`;
    transferFill.className = p.error ? "err" : p.done ? "done" : "";

    if (p.error) {
      transferFoot.textContent = p.error;
    } else if (p.done) {
      sessionReceivedCount += 1;
      transferFoot.textContent = `Сохранено (${fmtBytes(p.received)}) · принято за сессию: ${sessionReceivedCount}`;
      // Auto-hide transient progress bar after a short pause so UI stays clean & history-free
      doneResetTimer = setTimeout(() => {
        transferCard.classList.add("hidden");
      }, 4500);
    } else {
      transferFoot.textContent = `${fmtBytes(p.received)} из ${fmtBytes(p.total)}`;
    }
  });

  // Initial load
  invoke("get_state").then(render).catch(err => {
    serverError.textContent = String(err);
    serverError.classList.remove("hidden");
  });
})();

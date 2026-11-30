"use strict";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

/* ---------- Stammdaten ---------- */

const MODES = [
  { key: "COOL", label: "Kühlen", emoji: "❄️", min: 19, max: 30 },
  { key: "HEAT", label: "Heizen", emoji: "🔥", min: 17, max: 28 },
  { key: "AUTO", label: "Auto", emoji: "🔄", min: 19, max: 28 },
  { key: "DRY", label: "Trocknen", emoji: "💧", min: 19, max: 30 },
  { key: "FAN", label: "Lüften", emoji: "🌀", min: null, max: null },
];
const MODE_LABELS = {
  COOL: "Kühlen", HEAT: "Heizen", AUTO: "Automatik", AUTOCOOL: "Auto (Kühlen)",
  AUTOHEAT: "Auto (Heizen)", DRY: "Entfeuchten", FAN: "Lüften",
};
const MODE_COLORS = {
  COOL: "var(--cool)", AUTOCOOL: "var(--cool)", HEAT: "var(--heat)", AUTOHEAT: "var(--heat)",
  AUTO: "var(--auto)", DRY: "var(--dry)", FAN: "var(--fan)",
};
const FANS = [
  { key: "LOW", label: "1", title: "sehr niedrig" },
  { key: "MID1", label: "2", title: "niedrig" },
  { key: "MID2", label: "3", title: "hoch" },
  { key: "HIGH", label: "4", title: "sehr hoch" },
];
const AIRS = [
  { key: "HORIZONTAL", label: "Horiz.", title: "Lamellen horizontal" },
  { key: "MID1", label: "Leicht", title: "leicht geneigt" },
  { key: "MID2", label: "Stark", title: "stark geneigt" },
  { key: "VERTICAL", label: "Vert.", title: "Lamellen vertikal" },
  { key: "SWING", label: "Swing", title: "schwenkend" },
];
const PRESET_EMOJIS = ["⭐", "❄️", "🔥", "🌙", "☀️", "💧", "🌀", "⏻", "🏠", "🛏️", "💼", "🌿"];

/* ---------- Zustand ---------- */

let snap = null;
let tab = "home";
let deviceForm = null;   // Gerät in Bearbeitung
let presetForm = null;   // Preset in Bearbeitung
let testSteps = null;    // Ergebnis Verbindungstest
let testing = false;
let logEntries = [];
let lastRenderedTab = null;
const pending = {};      // deviceId -> { change, sent, timer }
const confirmations = new Set();

const $ = (sel) => document.querySelector(sel);
const esc = (s) =>
  String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const uuid = () =>
  crypto.randomUUID ? crypto.randomUUID() : "xxxxxxxx-xxxx-4xxx-8xxx-xxxxxxxxxxxx".replace(/x/g, () => ((Math.random() * 16) | 0).toString(16));

const fahrenheit = () => snap?.config.settings.temperatureUnit === "F";
const unit = () => (fahrenheit() ? "°F" : "°C");
const toDisplay = (c) => (fahrenheit() ? (c * 9) / 5 + 32 : c);
const fromDisplay = (v) => (fahrenheit() ? ((v - 32) * 5) / 9 : v);
const fmtNum = (v, digits = 1) => (v == null || Number.isNaN(v) ? "–" : v.toFixed(digits).replace(".", ","));
const fmtTemp = (c) => (c == null ? "–" : fmtNum(toDisplay(c)));
const deviceLabel = (d) => (d.name?.trim() ? d.name.trim() : `Gerät ${d.address}`);

/* ---------- Hilfen ---------- */

let toastTimer;
function toast(message, kind = "") {
  const el = $("#toast");
  el.textContent = message;
  el.className = `toast ${kind}`;
  el.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (el.hidden = true), kind === "error" ? 6500 : 2800);
}

async function call(cmd, args, okMessage) {
  try {
    const result = await invoke(cmd, args);
    if (okMessage) toast(typeof okMessage === "function" ? okMessage(result) : okMessage, "ok");
    return result;
  } catch (e) {
    toast(String(e), "error");
    throw e;
  }
}

function setStatus() {
  const el = $("#status");
  if (!snap) return;
  const devices = snap.config.devices.filter((d) => d.enabled);
  const errors = devices.filter((d) => snap.states[d.id]?.error).length;
  const time = snap.lastUpdate ? snap.lastUpdate.split(" ")[1] : null;
  if (!devices.length) el.textContent = "Noch kein Gerät eingerichtet";
  else if (errors) el.textContent = `⚠️ ${errors} von ${devices.length} nicht erreichbar`;
  else el.textContent = time ? `Aktualisiert um ${time}` : "wird abgefragt …";
}

/** Zustand eines Geräts inkl. noch nicht bestätigter lokaler Änderungen. */
function viewState(id) {
  const s = { ...(snap.states[id] || {}) };
  const p = pending[id]?.change;
  if (p) {
    if (p.drive) s.drive = p.drive;
    if (p.mode) s.mode = p.mode;
    if (p.temperature != null) s.setTemp = p.temperature;
    if (p.fan) s.fan = p.fan;
    if (p.air) s.air = p.air;
  }
  return s;
}

function queueChange(deviceId, change, immediate = false) {
  const entry = (pending[deviceId] ||= { change: {}, sent: false, timer: null });
  entry.sent = false;
  Object.assign(entry.change, change);
  clearTimeout(entry.timer);
  render();
  entry.timer = setTimeout(() => sendChange(deviceId), immediate ? 0 : 700);
}

async function sendChange(deviceId) {
  const entry = pending[deviceId];
  if (!entry) return;
  const change = { ...entry.change };
  try {
    await invoke("adjust", { deviceId, change });
    entry.sent = true;
  } catch (e) {
    delete pending[deviceId];
    toast(String(e), "error");
    render();
  }
}

/* ---------- Ansichten ---------- */

function render() {
  if (!snap) return;
  setStatus();
  document.querySelectorAll(".tabs button").forEach((b) => b.classList.toggle("active", b.dataset.tab === tab));
  const view = $("#view");
  const scroll = tab === lastRenderedTab ? view.scrollTop : 0;
  view.innerHTML = { home: renderHome, presets: renderPresets, devices: renderDevices, settings: renderSettings, log: renderLog }[tab]();
  view.scrollTop = scroll;
  lastRenderedTab = tab;
}

function renderHome() {
  const devices = snap.config.devices.filter((d) => d.enabled);
  if (!snap.config.devices.length) {
    return `<div class="card empty">
      <div class="big">👋</div>
      <b>Willkommen bei Climate-Tray</b>
      <p>Richte zuerst dein Klimagerät ein. Du brauchst die Adresse des Mitsubishi-Zentralcontrollers und die M-NET-Adresse des Innengeräts.</p>
      <button class="btn primary" data-action="new-device">➕ Gerät hinzufügen</button>
    </div>`;
  }
  if (!devices.length) {
    return `<div class="card empty"><div class="big">💤</div><p>Alle Geräte sind deaktiviert.</p>
      <button class="btn" data-tab-go="devices">🔧 Zu den Geräten</button></div>`;
  }
  const presets = snap.config.presets;
  const chips = presets.length
    ? `<div class="section-title">Schnellwahl</div>
       <div class="chip-row">${presets
         .map((p) => `<button class="preset-chip" data-action="apply-preset" data-id="${p.id}" title="${esc(describePreset(p))}">
            <span>${esc(p.emoji || "⭐")}</span>${esc(p.name || "Preset")}</button>`)
         .join("")}</div>`
    : "";
  return chips + `<div class="section-title">Geräte</div>` + devices.map(renderDeviceCard).join("");
}

function renderDeviceCard(d) {
  const raw = snap.states[d.id];
  const s = viewState(d.id);
  const on = s.drive === "ON";
  const loaded = raw && (raw.drive || raw.inletTemp != null);
  const modeKey = s.mode === "AUTOCOOL" || s.mode === "AUTOHEAT" ? "AUTO" : s.mode;
  const mode = MODES.find((m) => m.key === modeKey);
  const tempEnabled = on && mode && mode.min != null;
  const color = on ? MODE_COLORS[s.mode] || "var(--accent)" : "var(--off)";
  const meta = raw?.error && !on ? "⚠️ nicht erreichbar" : [
    on ? `<span class="mode-dot" style="background:${color}"></span>${esc(MODE_LABELS[s.mode] || s.mode || "an")}` : "Ausgeschaltet",
    d.model ? esc(d.model) : null,
  ].filter(Boolean).join(" · ");

  if (!loaded && !raw?.error) {
    return `<div class="card"><div class="device-head"><div><div class="device-name">${esc(deviceLabel(d))}</div>
      <div class="device-meta">⏳ wird abgefragt …</div></div></div></div>`;
  }

  const seg = (items, current, field, extraCls = "") =>
    `<div class="seg ${extraCls}">${items
      .map((i) => `<button class="${current === i.key ? "on" : ""}" data-action="set" data-device="${d.id}" data-field="${field}"
          data-value="${i.key}" ${field === "mode" ? `data-mode="${i.key}"` : ""} title="${esc(i.title || i.label)}">
          ${i.emoji ? `<span class="e">${i.emoji}</span>` : ""}${esc(i.label)}</button>`)
      .join("")}</div>`;

  return `<div class="card">
    <div class="device-head">
      <div>
        <div class="device-name">${esc(deviceLabel(d))}</div>
        <div class="device-meta">${meta}</div>
      </div>
      <label class="switch" title="${on ? "Ausschalten" : "Einschalten"}">
        <input type="checkbox" data-action="power" data-device="${d.id}" ${on ? "checked" : ""} ${loaded ? "" : "disabled"} />
        <span class="track"></span>
      </label>
    </div>
    ${loaded ? `
    <div class="temps">
      <div class="temp-box">
        <div class="lbl">🌡️ Raum</div>
        <div class="val">${fmtTemp(s.inletTemp)} <small>${unit()}</small></div>
      </div>
      <div class="temp-box">
        <div class="lbl">🎯 Soll</div>
        <div class="setpoint">
          <button class="step-btn" data-action="temp" data-device="${d.id}" data-delta="-0.5" ${tempEnabled ? "" : "disabled"}>−</button>
          <div class="val">${tempEnabled ? fmtTemp(s.setTemp) : "–"}</div>
          <button class="step-btn" data-action="temp" data-device="${d.id}" data-delta="0.5" ${tempEnabled ? "" : "disabled"}>+</button>
        </div>
      </div>
    </div>
    <div class="group-lbl">Betriebsart</div>
    ${seg(MODES, modeKey, "mode", on ? "" : "disabled")}
    <div class="group-lbl">💨 Lüfterstufe</div>
    ${seg(FANS, s.fan, "fan", on ? "" : "disabled")}
    <div class="group-lbl">↕️ Lamellen</div>
    ${seg(AIRS, s.air, "air", on ? "" : "disabled")}` : ""}
    ${raw?.error ? `<div class="notice">⚠️ <div>${esc(raw.error)}</div></div>` : ""}
  </div>`;
}

function describePreset(p) {
  const parts = [];
  if (p.drive === "OFF") return "ausschalten";
  if (p.drive === "ON") parts.push("einschalten");
  if (p.mode) parts.push(MODE_LABELS[p.mode] || p.mode);
  if (p.temperature != null) parts.push(`${fmtTemp(p.temperature)} ${unit()}`);
  if (p.fan) parts.push(`Lüfter ${FANS.find((f) => f.key === p.fan)?.title || p.fan}`);
  if (p.air) parts.push(`Lamellen ${AIRS.find((a) => a.key === p.air)?.title || p.air}`);
  return parts.length ? parts.join(" · ") : "keine Änderung";
}

function presetTargets(p) {
  if (!p.deviceIds?.length) return "alle aktiven Geräte";
  return p.deviceIds
    .map((id) => snap.config.devices.find((d) => d.id === id))
    .filter(Boolean)
    .map(deviceLabel)
    .join(", ") || "–";
}

function renderPresets() {
  if (presetForm) return renderPresetForm();
  const list = snap.config.presets;
  const items = list.length
    ? list.map((p, i) => `<div class="card list-item">
        <div class="preset-emoji">${esc(p.emoji || "⭐")}</div>
        <div class="grow">
          <div class="title">${esc(p.name || "Preset")}</div>
          <div class="sub">${esc(describePreset(p))}<br/>🎯 ${esc(presetTargets(p))}</div>
          <div class="btn-row" style="margin-top:8px">
            <button class="btn small primary" data-action="apply-preset" data-id="${p.id}">▶️ Anwenden</button>
            <button class="btn small" data-action="edit-preset" data-id="${p.id}">✏️</button>
            <button class="btn small" data-action="move-preset" data-id="${p.id}" data-delta="-1" ${i === 0 ? "disabled" : ""}>↑</button>
            <button class="btn small" data-action="move-preset" data-id="${p.id}" data-delta="1" ${i === list.length - 1 ? "disabled" : ""}>↓</button>
            ${deleteButton("delete-preset", p.id)}
          </div>
        </div>
      </div>`).join("")
    : `<div class="card empty"><div class="big">⭐</div><p>Presets schalten ein oder mehrere Geräte mit einem Klick – auch direkt aus dem Tray-Menü.</p></div>`;
  return `<div class="section-title">Presets <button class="btn small" data-action="new-preset">➕ Neu</button></div>${items}`;
}

function deleteButton(action, id) {
  const key = `${action}:${id}`;
  const armed = confirmations.has(key);
  return `<button class="btn small danger ${armed ? "confirm" : ""}" data-action="${action}" data-id="${id}">${armed ? "Wirklich löschen?" : "🗑️"}</button>`;
}

function option(value, label, current) {
  return `<option value="${esc(value)}" ${String(current ?? "") === String(value) ? "selected" : ""}>${esc(label)}</option>`;
}

function renderPresetForm() {
  const p = presetForm;
  const tempValue = p.temperature != null ? Math.round(toDisplay(p.temperature) * 2) / 2 : "";
  return `<div class="section-title">${snap.config.presets.some((x) => x.id === p.id) ? "Preset bearbeiten" : "Neues Preset"}</div>
  <div class="card form">
    <div class="field"><label>Name</label><input class="input" id="p-name" value="${esc(p.name)}" placeholder="z. B. Büro kühlen" /></div>
    <div class="field"><label>Symbol</label><div class="emoji-pick">${PRESET_EMOJIS.map((e) =>
      `<button class="${p.emoji === e ? "on" : ""}" data-action="pick-emoji" data-value="${e}">${e}</button>`).join("")}</div></div>
    <div class="two">
      <div class="field"><label>Ein / Aus</label><select class="input" id="p-drive">
        ${option("", "unverändert", p.drive)}${option("ON", "einschalten", p.drive)}${option("OFF", "ausschalten", p.drive)}</select></div>
      <div class="field"><label>Betriebsart</label><select class="input" id="p-mode">
        ${option("", "unverändert", p.mode)}${MODES.map((m) => option(m.key, `${m.emoji} ${MODE_LABELS[m.key]}`, p.mode)).join("")}</select></div>
    </div>
    <div class="two">
      <div class="field"><label>Solltemperatur (${unit()})</label>
        <input class="input" id="p-temp" type="number" step="0.5" value="${tempValue}" placeholder="unverändert" /></div>
      <div class="field"><label>Lüfter</label><select class="input" id="p-fan">
        ${option("", "unverändert", p.fan)}${FANS.map((f) => option(f.key, `${f.label} – ${f.title}`, p.fan)).join("")}</select></div>
    </div>
    <div class="field"><label>Lamellen</label><select class="input" id="p-air">
      ${option("", "unverändert", p.air)}${AIRS.map((a) => option(a.key, a.title, p.air)).join("")}</select></div>
    <div class="field"><label>Geräte</label>
      <div class="checks">${snap.config.devices.length ? snap.config.devices.map((d) =>
        `<label><input type="checkbox" class="p-dev" value="${d.id}" ${p.deviceIds.includes(d.id) ? "checked" : ""}/> ${esc(deviceLabel(d))}${d.enabled ? "" : ' <span class="badge off">inaktiv</span>'}</label>`).join("")
        : '<span class="hint">Noch keine Geräte angelegt.</span>'}</div>
      <div class="hint">Nichts angehakt = alle aktiven Geräte.</div></div>
    <div class="btn-row end">
      <button class="btn" data-action="cancel-preset">Abbrechen</button>
      <button class="btn primary" data-action="save-preset">💾 Speichern</button>
    </div>
  </div>`;
}

function renderDevices() {
  if (deviceForm) return renderDeviceForm();
  const list = snap.config.devices;
  const items = list.length
    ? list.map((d) => {
        const s = snap.states[d.id];
        const status = !d.enabled ? '<span class="badge off">inaktiv</span>'
          : s?.error ? '<span class="badge" style="background:var(--err-soft);color:#9b3b3f">⚠️ Fehler</span>'
          : s?.drive ? '<span class="badge" style="background:var(--ok-soft);color:#2e6b4e">✓ verbunden</span>' : "";
        return `<div class="card list-item">
          <div class="preset-emoji">❄️</div>
          <div class="grow">
            <div class="title">${esc(deviceLabel(d))}${status}</div>
            <div class="sub">🖧 ${esc(d.host)} · Adresse ${d.address}${d.ec ? ` · EC ${esc(d.ec)}` : ""}${d.group ? ` · Gruppe ${esc(d.group)}` : ""}${d.model ? `<br/>${esc(d.model)}` : ""}</div>
            <div class="btn-row" style="margin-top:8px">
              <button class="btn small" data-action="edit-device" data-id="${d.id}">✏️ Bearbeiten</button>
              ${deleteButton("delete-device", d.id)}
            </div>
          </div>
        </div>`;
      }).join("")
    : `<div class="card empty"><div class="big">🔧</div><p>Noch keine Geräte eingerichtet.</p></div>`;
  return `<div class="section-title">Klimageräte <button class="btn small" data-action="new-device">➕ Neu</button></div>${items}`;
}

function renderDeviceForm() {
  const d = deviceForm;
  const isNew = !snap.config.devices.some((x) => x.id === d.id);
  const steps = testSteps
    ? `<div class="notice ${testSteps.every((s) => s.ok) ? "ok" : ""}"><div class="steps">${testSteps
        .map((s) => `<div class="step"><span>${s.ok ? "✅" : "❌"}</span><div><span class="t">${esc(s.title)}</span><br/>${esc(s.detail)}</div></div>`)
        .join("")}</div></div>`
    : "";
  return `<div class="section-title">${isNew ? "Neues Gerät" : "Gerät bearbeiten"}</div>
  <div class="card form">
    <div class="field"><label>Name</label><input class="input" id="d-name" value="${esc(d.name)}" placeholder="z. B. Wohnzimmer" /></div>
    <div class="field"><label>Controller-Adresse</label>
      <input class="input" id="d-host" value="${esc(d.host)}" placeholder="192.168.1.50" />
      <div class="hint">IP oder Hostname des Mitsubishi-Zentralcontrollers (z. B. AE-200, AG-150, G-50). Eine vollständige URL ist auch möglich.</div></div>
    <div class="two">
      <div class="field"><label>Geräteadresse (M-NET)</label><input class="input" id="d-address" type="number" min="1" max="250" value="${d.address}" /></div>
      <div class="field"><label>EC</label><select class="input" id="d-ec">
        ${option("", "nicht verwendet", d.ec)}${option("1", "EC #1", d.ec)}${option("2", "EC #2", d.ec)}${option("3", "EC #3", d.ec)}</select></div>
    </div>
    <div class="field"><label>Montage</label><select class="input" id="d-installation">
      ${option("HANGING", "Wand- / Deckengerät (hängend)", d.installation)}${option("STANDING", "Truhengerät (stehend)", d.installation)}</select></div>
    <div class="check-row"><div class="txt">Aktiv<small>Wird abgefragt und kann gesteuert werden</small></div>
      <label class="switch"><input type="checkbox" id="d-enabled" ${d.enabled ? "checked" : ""}/><span class="track"></span></label></div>
    ${steps}
    <div class="btn-row end">
      <button class="btn" data-action="test-device" ${testing ? "disabled" : ""}>${testing ? "⏳ Teste …" : "🔌 Verbindung testen"}</button>
      <button class="btn" data-action="cancel-device">Abbrechen</button>
      <button class="btn primary" data-action="save-device">💾 Speichern</button>
    </div>
  </div>`;
}

function renderSettings() {
  const s = snap.config.settings;
  return `<div class="section-title">Einstellungen</div>
  <div class="card form" id="settings-form">
    <div class="two">
      <div class="field"><label>Aktualisieren alle (Sek.)</label>
        <input class="input" id="s-period" type="number" min="5" max="3600" value="${s.updatePeriodSecs}" /></div>
      <div class="field"><label>Temperatur-Einheit</label><select class="input" id="s-unit">
        ${option("C", "°C – Celsius", s.temperatureUnit)}${option("F", "°F – Fahrenheit", s.temperatureUnit)}</select></div>
    </div>
    <div class="field"><label>Tray-Icon zeigt</label><select class="input" id="s-tray">
      ${option("", "erstes aktives Gerät", s.trayDevice)}${snap.config.devices.map((d) => option(d.id, deviceLabel(d), s.trayDevice)).join("")}</select>
      <div class="hint">Farbe = Betriebsart, Zahl = Soll- (an) bzw. Raumtemperatur (aus).</div></div>
    <div class="check-row"><div class="txt">Mit dem System starten<small>Climate-Tray startet beim Anmelden im Hintergrund</small></div>
      <label class="switch"><input type="checkbox" id="s-autostart" ${snap.autostart ? "checked" : ""}/><span class="track"></span></label></div>
    <div class="check-row"><div class="txt">Bei Fokusverlust ausblenden<small>Fenster schließt, sobald du woanders hinklickst</small></div>
      <label class="switch"><input type="checkbox" id="s-blur" ${s.hideOnBlur ? "checked" : ""}/><span class="track"></span></label></div>
    <div class="btn-row end"><button class="btn primary" data-action="save-settings">💾 Speichern</button></div>
  </div>
  <div class="section-title">Über</div>
  <div class="card about">
    <b>Climate-Tray ${esc(snap.version)}</b> · Tauri-Neuauflage für Windows, macOS und Linux.<br/>
    Basiert auf <b>Climate-Tray 1.2.0</b> © 2015–2018 Manfred Hantschel; 2026 neu implementiert.<br/><br/>
    Dieses Programm ist freie Software: Du kannst es unter den Bedingungen der GNU General Public License,
    Version 3 oder (nach deiner Wahl) jeder späteren Version, weitergeben und/oder verändern.
    Es wird <b>ohne jede Gewährleistung</b> bereitgestellt. Den Lizenztext findest du in der Datei COPYING.
    <div class="btn-row" style="margin-top:12px"><button class="btn small danger" data-action="quit">⏻ Climate-Tray beenden</button></div>
  </div>`;
}

function renderLog() {
  const rows = logEntries.length
    ? logEntries.map((e) => `<div class="log-entry ${e.level}">
        <span>${e.level === "error" ? "❌" : e.level === "warn" ? "⚠️" : "ℹ️"}</span>
        <div><div class="time">${esc(e.time)}</div><div class="msg">${esc(e.message)}</div></div></div>`).join("")
    : `<div class="empty">Keine Einträge.</div>`;
  return `<div class="section-title">Protokoll <button class="btn small" data-action="clear-log">🧹 Leeren</button></div>
    <div class="card" style="padding:4px 12px">${rows}</div>`;
}

/* ---------- Formulare auslesen ---------- */

function readDeviceForm() {
  return {
    ...deviceForm,
    name: $("#d-name").value.trim(),
    host: $("#d-host").value.trim(),
    address: parseInt($("#d-address").value, 10) || 0,
    ec: $("#d-ec").value,
    installation: $("#d-installation").value,
    enabled: $("#d-enabled").checked,
  };
}

function readPresetForm() {
  const t = $("#p-temp").value.trim();
  return {
    ...presetForm,
    name: $("#p-name").value.trim(),
    drive: $("#p-drive").value || null,
    mode: $("#p-mode").value || null,
    temperature: t === "" ? null : Math.round(fromDisplay(parseFloat(t.replace(",", "."))) * 2) / 2,
    fan: $("#p-fan").value || null,
    air: $("#p-air").value || null,
    deviceIds: [...document.querySelectorAll(".p-dev:checked")].map((c) => c.value),
  };
}

/* ---------- Aktionen ---------- */

const actions = {
  async refresh(btn) {
    btn.classList.add("spin");
    await call("refresh");
    setTimeout(() => btn.classList.remove("spin"), 1200);
  },
  hide: () => invoke("hide_window"),
  quit: () => invoke("quit"),

  power(el) {
    queueChange(el.dataset.device, { drive: el.checked ? "ON" : "OFF" }, true);
  },
  set(el) {
    queueChange(el.dataset.device, { [el.dataset.field]: el.dataset.value, ...(el.dataset.field === "mode" ? { drive: "ON" } : {}) });
  },
  temp(el) {
    const id = el.dataset.device;
    const s = viewState(id);
    const modeKey = s.mode === "AUTOCOOL" || s.mode === "AUTOHEAT" ? "AUTO" : s.mode;
    const mode = MODES.find((m) => m.key === modeKey) || { min: 17, max: 30 };
    const next = Math.min(mode.max, Math.max(mode.min, (s.setTemp ?? 22) + parseFloat(el.dataset.delta)));
    queueChange(id, { temperature: next });
  },

  async "apply-preset"(el) {
    await call("apply_preset", { id: el.dataset.id }, (msg) => `✅ ${msg}`);
  },
  "new-preset"() {
    presetForm = { id: uuid(), name: "", emoji: "⭐", drive: "ON", mode: null, temperature: null, fan: null, air: null, deviceIds: [] };
    render();
  },
  "edit-preset"(el) {
    presetForm = structuredClone(snap.config.presets.find((p) => p.id === el.dataset.id));
    render();
  },
  "pick-emoji"(el) {
    presetForm = { ...readPresetForm(), emoji: el.dataset.value };
    render();
  },
  "cancel-preset"() {
    presetForm = null;
    render();
  },
  async "save-preset"() {
    const preset = readPresetForm();
    if (!preset.name) return toast("Bitte einen Namen vergeben.", "error");
    snap = await call("save_preset", { preset }, "💾 Preset gespeichert");
    presetForm = null;
    render();
  },
  async "move-preset"(el) {
    snap = await call("move_preset", { id: el.dataset.id, delta: parseInt(el.dataset.delta, 10) });
    render();
  },
  async "delete-preset"(el) {
    if (!armConfirm(`delete-preset:${el.dataset.id}`)) return;
    snap = await call("delete_preset", { id: el.dataset.id }, "🗑️ Preset gelöscht");
    render();
  },

  "new-device"() {
    tab = "devices";
    testSteps = null;
    const last = snap.config.devices[snap.config.devices.length - 1];
    deviceForm = { id: uuid(), name: "", host: last?.host || "", ec: last?.ec || "", address: 1, installation: "HANGING", enabled: true, group: null, model: null };
    render();
  },
  "edit-device"(el) {
    testSteps = null;
    deviceForm = structuredClone(snap.config.devices.find((d) => d.id === el.dataset.id));
    render();
  },
  "cancel-device"() {
    deviceForm = null;
    testSteps = null;
    render();
  },
  async "test-device"() {
    deviceForm = readDeviceForm();
    testing = true;
    testSteps = null;
    render();
    try {
      testSteps = await call("test_device", { device: deviceForm });
    } finally {
      testing = false;
      render();
    }
  },
  async "save-device"() {
    const device = readDeviceForm();
    snap = await call("save_device", { device }, "💾 Gerät gespeichert");
    deviceForm = null;
    testSteps = null;
    render();
  },
  async "delete-device"(el) {
    if (!armConfirm(`delete-device:${el.dataset.id}`)) return;
    snap = await call("delete_device", { id: el.dataset.id }, "🗑️ Gerät gelöscht");
    render();
  },

  async "save-settings"() {
    const settings = {
      ...snap.config.settings,
      updatePeriodSecs: parseInt($("#s-period").value, 10) || 60,
      temperatureUnit: $("#s-unit").value,
      trayDevice: $("#s-tray").value || null,
      hideOnBlur: $("#s-blur").checked,
    };
    snap = await call("save_settings", { settings, autostart: $("#s-autostart").checked }, "💾 Einstellungen gespeichert");
    render();
  },
  async "clear-log"() {
    await invoke("clear_log");
    logEntries = [];
    render();
  },
};

/** Zwei-Klick-Bestätigung statt Browser-Dialog. */
function armConfirm(key) {
  if (confirmations.has(key)) {
    confirmations.delete(key);
    return true;
  }
  confirmations.clear();
  confirmations.add(key);
  render();
  setTimeout(() => {
    if (confirmations.delete(key)) render();
  }, 3500);
  return false;
}

/* ---------- Events ---------- */

document.addEventListener("click", (ev) => {
  const tabBtn = ev.target.closest("[data-tab], [data-tab-go]");
  if (tabBtn) {
    tab = tabBtn.dataset.tab || tabBtn.dataset.tabGo;
    if (tab === "log") loadLog();
    render();
    return;
  }
  const el = ev.target.closest("[data-action]");
  if (!el || el.tagName === "INPUT") return;
  const fn = actions[el.dataset.action];
  if (fn) Promise.resolve(fn(el)).catch(() => {});
});

document.addEventListener("change", (ev) => {
  const el = ev.target.closest("input[data-action]");
  if (el && actions[el.dataset.action]) actions[el.dataset.action](el);
});

document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape") invoke("hide_window");
});

async function loadLog() {
  logEntries = await invoke("get_log");
  if (tab === "log") render();
}

async function init() {
  snap = await invoke("get_snapshot");
  if (!snap.config.devices.length) tab = "home";
  render();
  await listen("snapshot", (event) => {
    snap = event.payload;
    for (const [id, entry] of Object.entries(pending)) if (entry.sent) delete pending[id];
    // Offene Formulare nicht überschreiben – nur Status aktualisieren.
    if (tab === "home") render();
    else if (tab === "log") loadLog();
    else setStatus();
  });
}

init().catch((e) => {
  document.body.innerHTML = `<pre style="padding:16px;white-space:pre-wrap">Start fehlgeschlagen:\n${esc(e)}</pre>`;
});

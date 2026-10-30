import { cleanTrainingSave } from "./trainer-save.mjs";
const $ = (s) => document.querySelector(s),
  $$ = (s) => [...document.querySelectorAll(s)];
const NAMES = ["Jinx", "Vi", "Ekko", "Caitlyn", "Jayce", "Viktor"];
const DIFFICULTIES = ["WARM-UP", "STANDARD", "EXPERT"];
const PATTERNS = [
  {
    name: "Precision",
    sub: "JINX · ZAP!",
    icon: "⌁",
    text: "Read one narrow skillshot. Practice short clicks and clean sidesteps.",
  },
  {
    name: "Mixed skillshots",
    sub: "JINX · CAITLYN · JAYCE",
    icon: "◇",
    text: "React to four different missiles, widths and windups.",
  },
  {
    name: "Crossfire",
    sub: "TWO CASTERS · EVERY WAVE",
    icon: "✧",
    text: "Find the safe angle between overlapping skillshots.",
  },
];
const SKILLS = [
    [0, 1],
    [3, 0],
    [4, 0],
    [0, 3],
  ],
  KEY = "rift-reflex-v1";
let saved;
try {
  saved = cleanTrainingSave(JSON.parse(localStorage.getItem(KEY) || "{}"));
} catch {
  saved = cleanTrainingSave({});
}
let champions = {},
  state = null,
  ready = false,
  lastMode = "",
  modalType = "",
  commands = [],
  keys = new Set(),
  aim = null,
  target = null,
  rightHeld = false,
  lastSteer = 0,
  menuDrag = null,
  yaw = 0,
  pitch = 0.6,
  recorded = false,
  audio;
const esc = (s) =>
  String(s).replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
const img = (file, cls = "") =>
  `<img class="${cls}" src="assets/${esc(file)}" alt="" draggable="false">`;
const time = (n) =>
  `${String(Math.floor(n / 60)).padStart(2, "0")}:${String(Math.floor(n % 60)).padStart(2, "0")}`;
const accuracy = (d) =>
  d.hits + d.dodged ? Math.round((d.dodged / (d.hits + d.dodged)) * 100) : 100;
function save() {
  try {
    localStorage.setItem(KEY, JSON.stringify(saved));
    $("#saveStatus").textContent = "Personal records saved on this browser";
  } catch {
    $("#saveStatus").textContent = "Browser storage unavailable";
  }
}
function send(cmd, arg = 0) {
  commands.push({ cmd, arg });
  if (commands.length > 10) commands.shift();
}
function resetInput() {
  keys.clear();
  rightHeld = false;
  menuDrag = null;
  target = null;
}
function cue(kind) {
  if (!saved.sound) return;
  try {
    audio ||= new AudioContext();
    if (audio.state === "suspended") audio.resume();
    const o = audio.createOscillator(),
      gain = audio.createGain(),
      t = audio.currentTime;
    o.connect(gain);
    gain.connect(audio.destination);
    o.frequency.value = kind === "hurt" ? 140 : kind === "dodge" ? 850 : 420;
    gain.gain.setValueAtTime(0.025, t);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.1);
    o.start();
    o.stop(t + 0.1);
  } catch {}
}
window.arcaneInput = () => {
  if (
    rightHeld &&
    state?.mode === "play" &&
    !modalType &&
    performance.now() - lastSteer > 75
  ) {
    target = aim;
    lastSteer = performance.now();
  }
  const active = state?.mode === "play" && !modalType;
  const command = commands.shift() || {};
  const value = {
    cmd: "",
    arg: 0,
    champ: saved.champ,
    zone: 5,
    build: 1,
    duration: saved.duration,
    training: true,
    difficulty: saved.difficulty,
    pattern: saved.pattern,
    mx: active
      ? Number(keys.has("ArrowRight")) - Number(keys.has("ArrowLeft"))
      : 0,
    mz: active
      ? Number(keys.has("ArrowDown")) - Number(keys.has("ArrowUp"))
      : 0,
    yaw: state?.mode === "menu" || !state ? yaw : -Math.PI / 2,
    pitch: state?.mode === "menu" || !state ? pitch : 1.02,
    zoom: state?.mode === "menu" || !state ? 15 : saved.zoom,
    aim,
    target,
    auto: false,
    quality: saved.quality,
    aspect: innerWidth / innerHeight,
    ...command,
  };
  target = null;
  return JSON.stringify(value);
};
function renderMenu() {
  if (!champions.Jinx) return;
  const c = champions[NAMES[saved.champ]];
  $("#champions").innerHTML = NAMES.map(
    (n, i) =>
      `<button class="champion-button ${i === saved.champ ? "selected" : ""}" data-champ="${i}" aria-label="Select ${n}" aria-pressed="${i === saved.champ}">${img(champions[n].portrait)}<span><b>${n.toUpperCase()}</b><small>350 MOVE SPEED</small></span></button>`,
  ).join("");
  $("#heroName").textContent = c.name.toUpperCase();
  $("#heroTitle").textContent = c.title.toUpperCase();
  $("#menuSpells").innerHTML = SKILLS.map(([c, s]) => {
    const spell = champions[NAMES[c]].spells[s];
    return `<span class="incoming-icon" title="${esc(NAMES[c] + ": " + spell.name)}">${img(spell.icon)}<kbd>${"QWER"[s]}</kbd></span>`;
  }).join("");
  $("#buildDetail").textContent = [
    "Slower missiles · longer warnings",
    "Normal missile speeds · steady pressure",
    "Shorter gaps · predictive aim",
  ][saved.difficulty];
  $("#builds").innerHTML = DIFFICULTIES.map(
    (n, i) =>
      `<button data-difficulty="${i}" class="${i === saved.difficulty ? "selected" : ""}" aria-pressed="${i === saved.difficulty}">${n}</button>`,
  ).join("");
  $("#locations").innerHTML = PATTERNS.map(
    (p, i) =>
      `<button class="location ${i === saved.pattern ? "selected" : ""}" style="--zone:#49b5bf" data-pattern="${i}" aria-pressed="${i === saved.pattern}"><span class="zone-symbol">${p.icon}</span><span><b>${p.name}</b><small>${p.sub}</small></span></button>`,
  ).join("");
  $("#zoneIntel").innerHTML =
    `<div class="intel"><b>THE DRILL</b><p>${PATTERNS[saved.pattern].text}</p><b>YOUR OBJECTIVE</b><p>Dodge for ${saved.duration} seconds. Five hits end the round.</p></div>`;
  $("#startBtn").innerHTML = "START TRAINING <span>→</span>";
  $("#startBtn").disabled = !ready;
  $("#duration").value = String(saved.duration);
  save();
}
function prepareHUD() {
  const c = champions[NAMES[state.champ]];
  $("#hudPortrait").src = "assets/" + c.portrait;
  $("#hudPortrait").alt = c.name;
  $("#level").textContent = "◈";
  $("#zoneName").textContent = "RIFT REFLEX";
  $("#mapName").textContent = "MID LANE · TRAINING";
  $("#abilities").innerHTML =
    `<span class="incoming-label">INCOMING</span>` +
    SKILLS.map(
      ([n, i]) =>
        `<span class="ability incoming-skill" title="${esc(NAMES[n] + ": " + champions[NAMES[n]].spells[i].name)}">${img(champions[NAMES[n]].spells[i].icon)}<kbd>${"QWER"[i]}</kbd></span>`,
    ).join("") +
    `<button class="ability summoner" id="flashBtn" aria-label="Cast Flash">${img("SummonerFlash.png")}<div class="cooldown" hidden></div><kbd>F</kbd></button>`;
  $("#flashBtn").onclick = () => send("cast", 5);
  $("#runHint").innerHTML =
    "<b>RIGHT-CLICK</b> move · hold to steer<br><b>S</b> stop · <b>F</b> Flash · <b>Esc</b> pause<br>Wheel zoom · fixed camera";
  $("#questTracker").hidden = false;
  $("#bossBar").hidden = true;
}
function updateHUD() {
  const d = state.drill;
  if (!d) return;
  $("#kills").textContent = d.score;
  $("#timer").textContent = time(Math.max(0, state.duration - state.time));
  $("#hpText").textContent = `${5 - d.hits} / 5 HITS REMAINING`;
  $("#hpFill").style.width = `${(5 - d.hits) * 20}%`;
  $("#manaText").textContent = `${accuracy(d)}% DODGE RATE`;
  $("#manaFill").style.width = accuracy(d) + "%";
  $("#xpFill").style.width =
    Math.min(100, (state.time / state.duration) * 100) + "%";
  $("#bossCountdown").textContent =
    PATTERNS[d.pattern].name + " · " + DIFFICULTIES[d.difficulty];
  $("#champStats").innerHTML =
    `<span>MOVE SPEED <b>350</b></span><span>DODGED <b>${d.dodged}</b></span><span>STREAK <b>${d.streak}</b></span><span>BEST <b>${d.best}</b></span>`;
  $("#questTracker").innerHTML =
    `<p>SESSION</p><div class="drill-metrics"><span><b>${d.dodged}</b><small>DODGED</small></span><span><b>${d.hits}</b><small>HITS</small></span><span><b>${d.streak}</b><small>STREAK</small></span></div><div class="last-cast">${esc(d.last)}</div><small class="muted">F: Flash · ${d.flashUses} used</small>`;
  const cooldown = $("#flashBtn .cooldown");
  if (cooldown) {
    cooldown.hidden = state.cooldowns[5] < 0.1;
    cooldown.textContent = Math.ceil(state.cooldowns[5]);
  }
  document.body.classList.toggle(
    "low-health",
    d.hits === 4 && state.mode === "play",
  );
  drawMap();
}
window.arcaneState = (raw) => {
  try {
    state = JSON.parse(raw);
    document.body.dataset.mode = state.mode;
    if (state.modelReady && !ready) {
      ready = true;
      $("#boot").hidden = true;
      renderMenu();
    }
    $("#menu").hidden = state.mode !== "menu";
    $("#hud").hidden = state.mode === "menu";
    document.body.classList.toggle("playing", state.mode !== "menu");
    $("#modelStatus").textContent = state.modelReady
      ? "ORIGINAL CHAMPIONS · LEAGUE-STYLE MOVEMENT"
      : "Loading original champion assets…";
    if (lastMode !== state.mode) {
      if (state.mode === "play") {
        if (["menu", "win", "dead", ""].includes(lastMode)) {
          recorded = false;
          prepareHUD();
        }
        if (["pause", "settings"].includes(modalType)) closeModal();
      }
      if (state.mode === "paused" && !modalType) showPause();
      if (["win", "dead"].includes(state.mode) && state.drill) {
        if (!recorded) {
          const d = state.drill;
          saved.records.unshift({
            champ: state.champ,
            pattern: d.pattern,
            difficulty: d.difficulty,
            score: d.score,
            hits: d.hits,
            dodged: d.dodged,
            best: d.best,
            time: state.time,
            date: new Date().toISOString().slice(0, 10),
          });
          saved.records = saved.records.slice(0, 40);
          save();
          recorded = true;
        }
        showResult();
      }
      if (state.mode === "menu") {
        closeModal();
        renderMenu();
      }
      lastMode = state.mode;
    }
    if (state.drill) updateHUD();
    for (const event of state.events || [])
      if (["hurt", "dodge", "start", "cast5"].includes(event)) cue(event);
  } catch (error) {
    console.error("Trainer UI:", error);
  }
};
const mapImage = new Image();
mapImage.src = "assets/rift/minimap.png";
function drawMap() {
  const ctx = $("#map").getContext("2d");
  ctx.clearRect(0, 0, 180, 180);
  if (mapImage.complete && mapImage.naturalWidth)
    ctx.drawImage(mapImage, 0, 0, 180, 180);
  const x = ((state.pos[0] + 75) / 148) * 180,
    y = (1 - (state.pos[1] + 75) / 148) * 180;
  ctx.strokeStyle = "#42e3cf";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.arc(91, 89, 10, 0, Math.PI * 2);
  ctx.stroke();
  ctx.fillStyle = "#fff4b6";
  ctx.beginPath();
  ctx.arc(x, y, 3, 0, Math.PI * 2);
  ctx.fill();
}
function modal(type, title, body) {
  resetInput();
  modalType = type;
  $("#modalCard").className = "";
  $("#modalCard").innerHTML =
    `<button class="close-modal" data-action="close" aria-label="Close dialog">×</button><h2 id="modalTitle">${title}</h2>${body}`;
  $("#modal").hidden = false;
  $("#modalCard button")?.focus();
}
function closeModal() {
  modalType = "";
  $("#modal").hidden = true;
  resetInput();
  $("#game").focus({ preventScroll: true });
}
function showPause() {
  modal(
    "pause",
    "TRAINING PAUSED",
    '<p class="dialog-intro">Take a breath. The timer and missiles are paused.</p><div class="dialog-actions"><button class="primary" data-action="resume">RESUME</button><button data-action="retry">RESTART DRILL</button><button data-action="settings">SETTINGS</button><button data-action="menu">TRAINING MENU</button></div>',
  );
}
function showResult() {
  const d = state.drill;
  modal(
    "result",
    state.mode === "win" ? "DRILL COMPLETE" : "FIVE HITS. GO AGAIN.",
    `<p class="dialog-intro">${NAMES[state.champ]} · ${PATTERNS[d.pattern].name} · ${DIFFICULTIES[d.difficulty]} · ${time(state.time)}</p><div class="score-grid"><div><b>${d.score}</b><span>SCORE</span></div><div><b>${accuracy(d)}%</b><span>DODGE RATE</span></div><div><b>${d.best}</b><span>BEST STREAK</span></div><div><b>${d.hits}</b><span>HITS TAKEN</span></div></div><p class="dialog-intro">${d.dodged} skillshots avoided · ${d.flashUses} Flashes used</p><div class="dialog-actions"><button class="primary" data-action="retry">TRY AGAIN</button><button data-action="menu">CHANGE DRILL</button></div>`,
  );
}
function showSettings() {
  if (state?.mode === "play") send("pause");
  modal(
    "settings",
    "TRAINING OPTIONS",
    `<label class="setting"><span>Graphics<small>Lower anti-aliasing for faster response.</small></span><select id="quality"><option value="1" ${saved.quality ? "selected" : ""}>High</option><option value="0" ${!saved.quality ? "selected" : ""}>Performance</option></select></label><label class="setting"><span>Sound cues</span><input id="sound" type="checkbox" ${saved.sound ? "checked" : ""}></label><p class="dialog-intro">Right-click issues a move immediately. Hold it to steer. S stops movement. F flashes toward your cursor (15-second training cooldown). The camera stays fixed during the drill; scroll to zoom.</p><div class="dialog-actions"><button class="primary" data-action="close">DONE</button></div>`,
  );
}
function showRecords() {
  modal(
    "records",
    "PERSONAL RECORDS",
    `<p class="dialog-intro">Your last ${saved.records.length} drills · saved on this browser.</p>${saved.records.map((r) => `<div class="record">${img(champions[NAMES[r.champ]].portrait)}<div><strong>${NAMES[r.champ]} · ${PATTERNS[r.pattern].name}</strong><br><span>${DIFFICULTIES[r.difficulty]} · ${r.date}</span></div><span class="record-score">${r.score} pts · ${accuracy(r)}% · ${r.best} streak</span></div>`).join("") || '<p class="dialog-intro">Complete a drill to set your first record.</p>'}`,
  );
}
function showHelp() {
  modal(
    "help",
    "READ. SIDESTEP. REPEAT.",
    '<p class="dialog-intro">Choose your champion, drill and difficulty. Enemy champions cast toward your position. The orange ground warning shows the locked direction; move aside before the missile arrives. Stay inside the training circle.</p><div class="setting"><span>Move / steer</span><b>Right-click / hold right mouse</b></div><div class="setting"><span>Stop / Flash</span><b>S / F</b></div><div class="setting"><span>Pause / zoom</span><b>Esc / mouse wheel</b></div><p class="dialog-intro">Five hits end the drill. Every avoided skillshot earns100 points, with a streak bonus. Flash has a15-second training cooldown and does not grant invulnerability. There are no automatic attacks, item purchases or survivor waves.</p><div class="dialog-actions"><button class="primary" data-action="close">START PRACTICING</button></div>',
  );
}
function action(a) {
  if (a === "resume") {
    closeModal();
    if (state?.mode === "paused") send("pause");
  } else if (a === "retry") {
    closeModal();
    send("start");
  } else if (a === "menu") {
    closeModal();
    send("menu");
  } else if (a === "close") {
    if (state?.mode === "paused") showPause();
    else if (["dead", "win"].includes(state?.mode)) action("menu");
    else closeModal();
  } else if (a === "settings") showSettings();
}
document.addEventListener("click", (e) => {
  const b = e.target.closest("button");
  if (!b) return;
  for (const key of ["champ", "pattern", "difficulty"])
    if (b.dataset[key] !== undefined) {
      saved[key] = +b.dataset[key];
      renderMenu();
      if (key === "champ") send("select");
      return;
    }
  if (b.dataset.action) action(b.dataset.action);
});
$("#duration").onchange = (e) => {
  saved.duration = +e.target.value;
  renderMenu();
};
$("#startBtn").onclick = () => {
  cue("start");
  closeModal();
  send("start");
};
$("#pauseBtn").onclick = () => send("pause");
$("#settingsBtn").onclick = showSettings;
$("#recordsBtn").onclick = showRecords;
$("#helpBtn").onclick = showHelp;
$("#playTab").onclick = closeModal;
$("#retryBoot").onclick = () => location.reload();
$("#creditsBtn").onclick = () =>
  modal(
    "credits",
    "A LEAGUE FAN TRAINER",
    '<p class="dialog-intro">An unofficial, noncommercial browser prototype. League of Legends, champion models, animations, fonts, map and spell assets belong to Riot Games. Not affiliated with or endorsed by Riot Games.</p><p class="dialog-intro">Original assets with an adapted training simulation: speeds, hitboxes and cooldowns are not a substitute for the live League client. Six player champions; four incoming skillshots.</p>',
  );
$("#fullscreenBtn").onclick = () =>
  document.fullscreenElement
    ? document.exitFullscreen()
    : document.documentElement.requestFullscreen().catch(() => {});
$("#modalCard").addEventListener("change", (e) => {
  if (e.target.id === "quality") saved.quality = +e.target.value;
  if (e.target.id === "sound") saved.sound = e.target.checked;
  save();
});
document.addEventListener("keydown", (e) => {
  if (e.target.closest("input,select,textarea")) return;
  if (
    ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Space"].includes(
      e.code,
    )
  )
    e.preventDefault();
  if (e.repeat) return;
  if (e.code === "Escape") {
    e.preventDefault();
    if (state?.mode === "play") send("pause");
    else if (state?.mode === "paused") action("resume");
    else if (["dead", "win"].includes(state?.mode)) action("menu");
    else closeModal();
    return;
  }
  if (modalType || state?.mode !== "play") return;
  keys.add(e.code);
  if (e.code === "KeyF") send("cast", 5);
  if (e.code === "KeyS") {
    rightHeld = false;
    target = null;
    send("stop");
  }
  if (e.code === "Space") {
    saved.zoom = 23;
    save();
  }
});
document.addEventListener("keyup", (e) => keys.delete(e.code));
window.addEventListener("blur", () => {
  resetInput();
  if (state?.mode === "play") send("pause");
});
document.addEventListener("visibilitychange", () => {
  if (document.hidden) {
    resetInput();
    if (state?.mode === "play") send("pause");
  }
});
const ui = (e) =>
  !!e.target.closest(
    "button,input,select,label,a,#modal,.panel,.hero-card,header,footer,#joystick,.minimap",
  );
const cursor = (e) => [
  (e.clientX / innerWidth) * 2 - 1,
  1 - (e.clientY / innerHeight) * 2,
];
document.addEventListener("contextmenu", (e) => {
  if (!ui(e)) e.preventDefault();
});
document.addEventListener("pointerdown", (e) => {
  if (ui(e) || modalType) return;
  aim = cursor(e);
  $("#game").focus();
  if (state?.mode === "play" && e.button === 2) {
    e.preventDefault();
    rightHeld = true;
    target = aim;
    lastSteer = performance.now();
    $("#game").setPointerCapture(e.pointerId);
  } else if (state?.mode === "menu" && e.button === 0) {
    menuDrag = { x: e.clientX, y: e.clientY };
    $("#game").setPointerCapture(e.pointerId);
  }
});
document.addEventListener("pointermove", (e) => {
  if (!ui(e) || rightHeld) aim = cursor(e);
  if (menuDrag) {
    yaw -= (e.clientX - menuDrag.x) * 0.004;
    pitch = Math.max(
      0.3,
      Math.min(1, pitch + (e.clientY - menuDrag.y) * 0.004),
    );
    menuDrag = { x: e.clientX, y: e.clientY };
  }
});
document.addEventListener("pointerup", (e) => {
  if (e.button === 2) rightHeld = false;
  menuDrag = null;
  if ($("#game").hasPointerCapture(e.pointerId))
    $("#game").releasePointerCapture(e.pointerId);
});
document.addEventListener("pointercancel", resetInput);
document.addEventListener(
  "wheel",
  (e) => {
    if (ui(e) || modalType || state?.mode !== "play") return;
    e.preventDefault();
    saved.zoom = Math.max(18, Math.min(30, saved.zoom + e.deltaY * 0.008));
    save();
  },
  { passive: false },
);
$("#touchFlash").onclick = () => send("cast", 5);
async function boot() {
  try {
    if (!navigator.gpu)
      throw Error(
        "WebGPU is required. Open in a current Chrome or Edge browser.",
      );
    champions = await fetch("assets/champions.json").then((r) => r.json());
    renderMenu();
    $("#bootText").textContent = "Loading the training engine…";
    const r = await fetch("pkg/arcane_survivors_bg.wasm.gz");
    if (!r.ok) throw Error("Engine download failed. Please reload.");
    const bytes = await r.arrayBuffer();
    $("#bootProgress").style.width = "75%";
    $("#bootText").textContent = "Preparing original Rift and champion assets…";
    const expanded = await new Response(
      new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip")),
    ).arrayBuffer();
    const { default: init } = await import("./pkg/arcane_survivors.js");
    await init({ module_or_path: expanded });
    send("select");
  } catch (e) {
    console.error(e);
    $("#bootText").textContent = e.message;
    $("#retryBoot").hidden = false;
  }
}
boot();

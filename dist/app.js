import { DEFAULTS, validateSave } from "./save.mjs";
const $ = (s) => document.querySelector(s),
  $$ = (s) => [...document.querySelectorAll(s)];
if (new URLSearchParams(location.search).has("qa"))
  document.title = "QA check — Arcane Survivors";
const NAMES = ["Jinx", "Vi", "Ekko", "Caitlyn", "Jayce", "Viktor"];
const ROLES = [
  "MARKSMAN",
  "FIGHTER",
  "ASSASSIN",
  "MARKSMAN",
  "FIGHTER",
  "MAGE",
];
const BUILDS = ["AP", "AD", "LETHALITY", "TANK"];
const BUILD_DETAIL = [
  "+25 ability power",
  "+12 attack damage · +10% attack speed",
  "+15 lethality · +8 attack damage",
  "+180 health · +18 armor & MR",
];
const ZONES = [
  {
    name: "Piltover",
    sub: "THE CITY OF PROGRESS",
    symbol: "♜",
    color: "#51462e",
    enemies: "Enforcer sentries · rifle squads",
    boss: "Enforcer Captain",
    intro: "Golden avenues, hextech lanterns and fortified courtyards.",
  },
  {
    name: "The Lanes",
    sub: "ZAUN UNDERCITY",
    symbol: "◈",
    color: "#164f44",
    enemies: "Chem-thugs · chem-gunners · Shimmer brutes",
    boss: "Chem-baron Enforcer",
    intro: "Hold the industrial crossroads beneath Zaun’s suspended walkways.",
  },
  {
    name: "Shimmer Refinery",
    sub: "THE DEEP SUMP",
    symbol: "⬡",
    color: "#482454",
    enemies: "Shimmer brutes · chem-gunners · mutant hounds",
    boss: "Shimmer Abomination",
    intro: "Weave around volatile Shimmer vats and heavy refinery pipes.",
  },
  {
    name: "Firelight Sanctuary",
    sub: "THE HIDDEN TREE",
    symbol: "❧",
    color: "#284e34",
    enemies: "Chem-raiders · mutant hounds",
    boss: "Shimmer Alpha",
    intro: "Defend the tree-lined sanctuary from raiders of the undercity.",
  },
  {
    name: "Hexgates",
    sub: "THE FINAL FRONT",
    symbol: "⌘",
    color: "#20395b",
    enemies: "Armored legionaries · ranged sentries",
    boss: "Noxian Commander",
    intro: "Survive a siege among Piltover’s luminous hextech pylons.",
  },
  {
    name: "Summoner’s Rift",
    sub: "THE RIFT • OPEN WORLD",
    symbol: "♜",
    color: "#2c6545",
    enemies: "Melee minions · caster minions · roaming monsters",
    boss: "Rift Hunt",
    intro:
      "Explore the original Rift: winding jungle paths, the river, lanes and ancient bases.",
  },
];
// Explicit survivor-mode values. These are the numbers used by the Rust engine.
const ITEMS = {
  3089: ["AP", 300, "100 AP. Total ability power increased by 30%."],
  4645: [
    "AP",
    220,
    "75 AP, 15 magic penetration. +20% magic damage to enemies below 40% health.",
  ],
  3157: [
    "AP",
    220,
    "65 AP and 40 armor. A defensive mage stat item in this edition.",
  ],
  3031: ["AD", 300, "65 AD, 25% crit. Critical hits deal 210% damage."],
  3072: ["AD", 250, "65 AD and 15% lifesteal on physical damage."],
  3036: ["AD", 220, "35 AD, 25% crit. Ignore 35% enemy armor."],
  3142: ["LETHALITY", 220, "45 AD, 22 lethality and +0.25 movement speed."],
  6692: [
    "LETHALITY",
    220,
    "50 AD, 15 haste. Casting grants a shield scaling with AD.",
  ],
  6694: [
    "LETHALITY",
    220,
    "40 AD, 20 haste, 10 lethality. Ignore 35% armor and slow damaged enemies.",
  ],
  3083: [
    "TANK",
    250,
    "650 health. Regenerate 1.8% max health per second after 4 seconds without damage.",
  ],
  3075: [
    "TANK",
    220,
    "300 health, 65 armor. Reflect melee damage based on your armor.",
  ],
  3068: [
    "TANK",
    220,
    "400 health, 45 armor. Burn nearby enemies every half second.",
  ],
  3047: ["BOOTS", 100, "30 armor and +0.45 movement speed."],
  3006: ["BOOTS", 100, "35% attack speed and +0.45 movement speed."],
  3020: ["BOOTS", 100, "15 magic penetration and +0.45 movement speed."],
  3111: ["BOOTS", 100, "30 magic resistance and +0.45 movement speed."],
};
const BONUS = [
  ["Hextech Focus", "+22 ability power", "item-3089.png"],
  ["Sharpened Arsenal", "+10 attack damage", "item-3031.png"],
  ["Shimmer Vitality", "+130 maximum health", "item-3083.png"],
  [
    "Reinforced Defenses",
    "+15 armor and +12 magic resistance",
    "item-3075.png",
  ],
  ["Accelerated Hextech", "+12 ability haste", "item-6692.png"],
  ["Exploit Weakness", "+12 lethality", "item-3142.png"],
  ["Deadeye", "+12% critical strike chance", "item-3036.png"],
];
const ADAPTED = {
  Jinx: [
    "Toggle Pow-Pow’s faster shots and Fishbones’ explosive rockets. Rockets cost mana.",
    "Fire a piercing electric shot with AD scaling and a brief stun.",
    "Lay three Chompers. They deal magic damage scaling with AP and root enemies.",
    "Launch an explosive rocket with heavy AD scaling. Unlocks at level 6.",
  ],
  Vi: [
    "Dash into the nearest enemy and strike an area, briefly stunning.",
    "Every third hit shreds armor and deals bonus maximum-health damage. Always active.",
    "Punch through nearby enemies and empower the next attack. AD and AP scaling.",
    "Rush the nearest enemy and knock up a surrounding group. Unlocks at level 6.",
  ],
  Ekko: [
    "Throw a piercing, returning Timewinder. Both passes deal AP-scaling magic damage.",
    "Create a delayed stunning field and gain an AP-scaling shield.",
    "Dash forward and empower the next attack with magic damage.",
    "Return to your position roughly four seconds ago, heal and detonate an AP-scaling blast. Unlocks at level 6.",
  ],
  Caitlyn: [
    "Fire a penetrating rifle shot with strong AD scaling.",
    "Place three traps that root enemies and enable enhanced Headshots.",
    "Fire a slowing net and recoil backwards. The net scales with AP.",
    "Snipe the nearest enemy with a heavy AD-scaling shot. Unlocks at level 6.",
  ],
  Jayce: [
    "Cannon: explosive Shock Blast. Hammer: leap into a damaging slam.",
    "Cannon: Hyper Charge accelerates attacks. Hammer: a lightning field follows you.",
    "Cannon: gain speed and an empowered shot. Hammer: knock enemies away.",
    "Switch between Mercury Cannon and Hammer, refreshing basic abilities. Available from level 1.",
  ],
  Viktor: [
    "Siphon power from an enemy, gain a shield and empower your next attack.",
    "Create a gravity field that repeatedly slows and stuns enemies.",
    "Fire a piercing Hextech Ray with strong AP scaling.",
    "Create an Arcane Storm that follows enemies and deals repeated magic damage. Unlocks at level 6.",
  ],
};
const PASSIVES = [
  "Kills trigger Get Excited: movement and attack speed increase briefly.",
  "Casts grant a shield. Denting Blows rewards repeated hits.",
  "Every third hit triggers bonus AP-scaling magic damage and movement speed.",
  "Every sixth basic attack, and attacks against trapped targets, become Headshots.",
  "Changing forms briefly increases movement speed.",
  "Every 20 kills grants permanent ability power and restores mana.",
];
const STORAGE_KEY = new URLSearchParams(location.search).has("qa")
  ? "arcane-survivors-qa"
  : "arcane-survivors-v1";
let saved = {
  version: 1,
  settings: { ...DEFAULTS },
  records: [],
  characters: {},
  selection: { champ: 0, zone: 5, build: 1 },
};
let storageOK = true;
try {
  const raw = localStorage.getItem(STORAGE_KEY);
  if (raw) saved = validateSave(JSON.parse(raw));
} catch {
  storageOK = false;
}
try {
  if (!localStorage.getItem(STORAGE_KEY + "-rift-v3")) {
    saved.settings.movement = "league";
    saved.selection.zone = 5;
    saved.settings.auto = false;
    localStorage.setItem(STORAGE_KEY + "-rift-v3", "1");
  }
} catch {}
let settings = saved.settings,
  selection = saved.selection,
  state = null,
  champions = {},
  items = [],
  ready = false,
  modalType = "",
  settingsTab = "controls",
  shopFilter = "ALL",
  lastMode = "",
  recorded = false,
  tooltipTimer = 0;
let commands = [],
  keys = new Set(),
  yaw = 0,
  pitch = 0.6,
  aim = null,
  stick = { x: 0, z: 0 },
  target = null,
  mapTarget = null,
  drag = null;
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
function save() {
  saved.settings = settings;
  saved.selection = selection;
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(saved));
    storageOK = true;
  } catch {
    storageOK = false;
  }
  $("#saveStatus").textContent = storageOK
    ? "Champions & records saved on this browser"
    : "Storage unavailable · export your records";
}
function send(cmd, arg = 0) {
  commands.push({ cmd, arg });
  if (commands.length > 30) commands.shift();
}
window.arcaneInput = () => {
  const command = commands.shift() || {};
  let mx = 0,
    mz = 0;
  if (!modalType && state?.mode === "play") {
    mx = Number(keys.has("ArrowRight")) - Number(keys.has("ArrowLeft"));
    mz = Number(keys.has("ArrowDown")) - Number(keys.has("ArrowUp"));
    if (settings.movement === "wasd") {
      mx += Number(keys.has("KeyD")) - Number(keys.has("KeyA"));
      mz += Number(keys.has("KeyS")) - Number(keys.has("KeyW"));
    }
    mx += stick.x;
    mz += stick.z;
  }
  const value = {
    ...selection,
    progress: saved.characters?.[selection.champ] || null,
    duration: Number($("#duration").value),
    mx,
    mz,
    yaw,
    pitch,
    aim,
    zoom: settings.zoom,
    auto: settings.auto,
    aspect: innerWidth / innerHeight,
    quality: settings.quality,
    target,
    world_target: mapTarget,
    ...command,
  };
  target = null;
  mapTarget = null;
  return JSON.stringify(value);
};
function applySettings() {
  document.documentElement.style.setProperty("--hud-scale", settings.hud);
  $("#game").style.filter = `brightness(${settings.brightness})`;
  $("#autoBtn").textContent = settings.auto ? "AUTO ON" : "AUTO OFF";
  if (audioBus) audioBus.gain.value = settings.master;
  if (droneBus) droneBus.gain.value = settings.music * 0.06;
  save();
}
let ctx,
  audioBus,
  droneBus,
  lastSound = 0;
function soundStart() {
  if (!ctx) {
    try {
      ctx = new AudioContext();
      audioBus = ctx.createGain();
      audioBus.gain.value = settings.master;
      audioBus.connect(ctx.destination);
      droneBus = ctx.createGain();
      droneBus.gain.value = settings.music * 0.06;
      droneBus.connect(audioBus);
      for (const f of [55, 82.4, 110]) {
        const o = ctx.createOscillator();
        o.type = "sine";
        o.frequency.value = f;
        o.connect(droneBus);
        o.start();
      }
    } catch {}
  }
  if (ctx?.state === "suspended") ctx.resume();
}
function tone(kind) {
  if (!ctx || ctx.state !== "running" || !settings.sfx) return;
  const now = ctx.currentTime;
  if (kind.startsWith("cast") && now - lastSound < 0.09) return;
  lastSound = now;
  const osc = ctx.createOscillator(),
    gain = ctx.createGain();
  osc.connect(gain);
  gain.connect(audioBus);
  const freq =
    kind === "level"
      ? 660
      : kind === "victory"
        ? 880
        : kind === "death"
          ? 120
          : kind === "hurt"
            ? 95
            : kind === "buy"
              ? 740
              : kind.startsWith("cast")
                ? 350
                : 480;
  osc.type = kind.startsWith("cast") ? "triangle" : "sine";
  osc.frequency.setValueAtTime(freq, now);
  osc.frequency.exponentialRampToValueAtTime(
    freq * (kind === "level" ? 1.5 : 0.65),
    now + 0.16,
  );
  gain.gain.setValueAtTime(settings.sfx * 0.1, now);
  gain.gain.exponentialRampToValueAtTime(0.001, now + 0.22);
  osc.start();
  osc.stop(now + 0.23);
}
const timeText = (t) =>
  `${String(Math.floor(t / 60)).padStart(2, "0")}:${String(Math.floor(t % 60)).padStart(2, "0")}`;
function renderMenu() {
  const c = champions[NAMES[selection.champ]];
  if (!c) return;
  $("#champions").innerHTML = NAMES.map(
    (n, i) =>
      `<button class="champion-button ${i === selection.champ ? "selected" : ""}" data-champ="${i}" aria-label="Select ${n}" aria-pressed="${i === selection.champ}">${img(champions[n].portrait)}<span><b>${n.toUpperCase()}</b><small>${ROLES[i]}</small></span></button>`,
  ).join("");
  $("#heroName").textContent = c.name.toUpperCase();
  $("#heroTitle").textContent = c.title.toUpperCase();
  $("#menuSpells").innerHTML = c.spells
    .map(
      (s, i) =>
        `<button data-tip="spell-${i}" aria-label="${esc(s.name)}">${img(s.icon)}<kbd>${"QWER"[i]}</kbd></button>`,
    )
    .join("");
  $("#buildDetail").textContent = BUILD_DETAIL[selection.build];
  $("#builds").innerHTML = BUILDS.map(
    (b, i) =>
      `<button data-build="${i}" class="${i === selection.build ? "selected" : ""}" aria-pressed="${i === selection.build}">${b}</button>`,
  ).join("");
  $("#locations").innerHTML = ZONES.map(
    (z, i) =>
      `<button style="--zone:${z.color}" class="location ${i === selection.zone ? "selected" : ""}" data-zone="${i}" aria-label="Select ${z.name}" aria-pressed="${i === selection.zone}"><span class="zone-symbol">${z.symbol}</span><span><b>${z.name}</b><small>${z.sub}</small></span></button>`,
  ).join("");
  const z = ZONES[selection.zone];
  $("#zoneIntel").innerHTML =
    `<div class="intel"><b>ENEMIES</b><p>${z.enemies}</p><b>DISTRICT BOSS</b><p>${z.boss}</p></div>`;
  $("#startBtn").innerHTML = `ENTER ${z.name.toUpperCase()} <span>→</span>`;
  $("#startBtn").disabled = !ready;
  $('#duration option[value="0"]').disabled = selection.zone !== 5;
  if (selection.zone !== 5 && $("#duration").value === "0")
    $("#duration").value = "180";
  save();
}
function selectPart(key, value) {
  selection[key] = value;
  send("select");
  renderMenu();
  tone("click");
}
function prepareHUD() {
  const c = champions[NAMES[state.champ]];
  $("#hudPortrait").src = "assets/" + c.portrait;
  $("#hudPortrait").alt = c.name;
  $("#zoneName").textContent = ZONES[state.zone].name.toUpperCase();
  $("#mapName").textContent = ZONES[state.zone].name.toUpperCase();
  $("#bossName").textContent = ZONES[state.zone].boss;
  $("#abilities").innerHTML =
    `<button class="ability passive" data-tip="passive" aria-label="${esc(c.passive.name)}">${img(c.passive.icon)}</button>` +
    c.spells
      .map(
        (s, i) =>
          `<button class="ability" data-cast="${i}" data-tip="spell-${i}" aria-label="Cast ${esc(s.name)}">${img(s.icon)}<div class="ranks">${Array(5).fill("<i></i>").join("")}</div><div class="cooldown" hidden></div><kbd>${"QWER"[i]}${settings.movement === "wasd" ? `·${i + 1}` : ""}</kbd></button>`,
      )
      .join("") +
    `<button class="ability summoner" data-cast="4" data-tip="heal" aria-label="Cast Heal">${img("SummonerHeal.png")}<div class="cooldown" hidden></div><kbd>${settings.movement === "wasd" ? "C" : "D"}</kbd></button><button class="ability summoner" data-cast="5" data-tip="flash" aria-label="Cast Flash">${img("SummonerFlash.png")}<div class="cooldown" hidden></div><kbd>F</kbd></button>`;
  $("#runHint").innerHTML =
    settings.movement === "wasd"
      ? "WASD / arrows · move<br>1–4 · abilities &nbsp; C · heal &nbsp; F · flash<br>Mouse wheel · zoom &nbsp; Drag mouse · rotate & tilt<br>B · shop &nbsp; Esc · pause"
      : "Right-click / arrows · move<br>Q W E R · abilities &nbsp; D · heal &nbsp; F · flash<br>Drag mouse · rotate & tilt &nbsp; Wheel · zoom<br>B · shop<br>Esc · pause";
}
window.arcaneState = (raw) => {
  try {
    const next = JSON.parse(raw);
    state = next;
    document.body.dataset.mode = state.mode;
    document.body.dataset.champion = NAMES[state.champ];
    document.body.dataset.level = state.level;
    document.body.dataset.kills = state.kills;
    if (!ready) {
      ready = true;
      $("#bootProgress").style.width = "100%";
      $("#bootText").textContent = "Preparing your champion…";
      renderMenu();
    }
    if (state.modelReady) {
      $("#boot").hidden = true;
      $("#modelStatus").textContent = "DRAG TO ROTATE & TILT · WHEEL TO ZOOM";
    } else $("#modelStatus").textContent = "Loading original champion model…";
    $("#menu").hidden = state.mode !== "menu";
    $("#hud").hidden = state.mode === "menu";
    document.body.classList.toggle("playing", state.mode !== "menu");
    document.body.classList.toggle(
      "low-health",
      state.hp / state.maxhp < 0.25 && state.mode === "play",
    );
    if (lastMode !== state.mode) {
      if (state.mode === "play") {
        if (["menu", "dead", "win"].includes(lastMode) || !lastMode) {
          recorded = false;
          prepareHUD();
          notify(
            state.expedition
              ? "Explore the Rift. Click the minimap to travel; your champion progress is saved."
              : "Survive the district. Collect blue crystals to level up.",
          );
        }
        if (modalType === "pause" || modalType === "upgrade") closeModal();
      }
      if (state.mode === "upgrade") showUpgrade();
      if (state.mode === "paused" && !modalType) showPause();
      if (state.mode === "dead" || state.mode === "win") {
        if (!recorded) {
          saved.records.unshift({
            champ: state.champ,
            zone: state.zone,
            win: state.mode === "win",
            time: state.time,
            kills: state.kills,
            level: state.level,
            date: new Date().toISOString().slice(0, 10),
          });
          saved.records = saved.records.slice(0, 50);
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
    if (state.mode !== "menu") updateHUD();
    if (modalType === "shop") updateShopAffordability();
    for (const e of state.events) {
      tone(e);
      if (e === "boss") notify("DISTRICT BOSS: " + ZONES[state.zone].boss);
      if (["discovery", "hunt"].includes(e)) notify(state.message);
      if (e === "level" && state.level === 6) notify("ULTIMATE UNLOCKED");
    }
  } catch (e) {
    console.error("HUD update failed", e);
  }
};
let lastProgressSave = "";
function updateHUD() {
  for (const [id, text] of Object.entries({
    kills: state.kills,
    timer: timeText(state.time),
    level: state.level,
    hpText: `${Math.ceil(state.hp)} / ${Math.round(state.maxhp)}${state.shield > 1 ? " + " + Math.round(state.shield) + " shield" : ""}`,
    manaText: `${Math.round(state.mana)} / 400`,
    gold: state.gold,
  }))
    $("#" + id).textContent = text;
  $("#hpFill").style.width = `${(state.hp / state.maxhp) * 100}%`;
  $("#manaFill").style.width = state.mana / 4 + "%";
  $("#xpFill").style.width = (state.xp / state.need) * 100 + "%";
  $("#questTracker").hidden = !state.expedition;
  if (state.expedition) {
    $("#questTracker").innerHTML =
      `<p>QUEST JOURNAL</p><b>Explore the Rift</b><span>${["Blue Sanctuary", "Mid Lane", "River Crossing", "Red Citadel"].map((x, i) => `<small class="${state.explored & (1 << i) ? "done" : ""}">${state.explored & (1 << i) ? "✓" : "◇"} ${x}</small>`).join("")}</span><em>75 gold per discovery</em><button data-action="recall">RETURN TO SANCTUARY</button>`;
    const progress = {
      level: state.level,
      xp: state.xp,
      gold: state.gold,
      kills: state.kills,
      items: state.items,
      ranks: state.ranks,
      bonuses: state.bonuses,
      explored: state.explored,
    };
    const progressKey = state.champ + JSON.stringify(progress);
    if (progressKey !== lastProgressSave) {
      lastProgressSave = progressKey;
      saved.characters ||= {};
      saved.characters[state.champ] = progress;
      save();
    }
  }
  $("#bossCountdown").textContent = state.expedition
    ? state.boss
      ? "Rift hunt • defeat the roaming boss"
      : "Open-world expedition • champion saved locally"
    : state.boss
      ? "Defeat the boss to escape"
      : `District boss in ${timeText(Math.max(0, state.duration - state.time))}`;
  $("#bossBar").hidden = !state.boss;
  if (state.boss)
    $("#bossBar i").style.width = (state.boss.hp / state.boss.max) * 100 + "%";
  const s = state.stats;
  $("#champStats").innerHTML =
    `<span class="stance">${state.champ === 4 ? (state.hammer ? "HAMMER" : "CANNON") : state.champ === 0 ? (state.rocket ? "FISHBONES" : "POW-POW") : ""}</span><span>AD <b>${Math.round(s.ad)}</b></span><span>AP <b>${Math.round(s.ap)}</b></span><span>ARM <b>${Math.round(s.armor)}</b></span><span>MR <b>${Math.round(s.mr)}</b></span><span>LETH <b>${Math.round(s.lethality)}</b></span><span>CRIT <b>${Math.round(s.crit * 100)}%</b></span>`;
  $$("#abilities [data-cast]").forEach((el) => {
    const i = Number(el.dataset.cast),
      cd = state.cooldowns[i],
      box = el.querySelector(".cooldown");
    const locked = i < 4 && state.ranks[i] === 0;
    box.hidden = !locked && cd < 0.1;
    box.textContent = locked ? "Lv6" : cd >= 1 ? Math.ceil(cd) : cd.toFixed(1);
    el.querySelectorAll(".ranks i").forEach((dot, n) =>
      dot.classList.toggle("on", n < state.ranks[i]),
    );
  });
  const key = state.items.join(",");
  if ($("#itemSlots").dataset.items !== key) {
    $("#itemSlots").dataset.items = key;
    $("#itemSlots").innerHTML = Array.from({ length: 6 }, (_, i) =>
      state.items[i]
        ? `<button data-tip="item-${state.items[i]}" aria-label="${esc(items.find((x) => x.id === state.items[i])?.name || "Item")}">${img("item-" + state.items[i] + ".png")}</button>`
        : '<button aria-label="Empty item slot" disabled></button>',
    ).join("");
  }
  const ratio = innerWidth / innerHeight;
  $("#floatLayer").innerHTML =
    (settings.bars
      ? state.bars
          .map(
            (p) =>
              `<div class="enemy-hp ${p[3] ? "boss" : ""}" style="left:${(p[0] / ratio + 1) * 50}%;top:${(1 - p[1]) * 50}%"><i style="width:${Math.max(0, p[2]) * 100}%"></i></div>`,
          )
          .join("")
      : "") +
    (settings.numbers
      ? state.numbers
          .map(
            (p) =>
              `<span class="damage-number ${p[3] ? "magic" : ""}" style="left:${(p[0] / ratio + 1) * 50}%;top:${(1 - p[1]) * 50}%;opacity:${Math.min(1, p[4] * 2)}">${p[2]}</span>`,
          )
          .join("")
      : "");
  drawMap();
}
const riftMinimap = new Image();
riftMinimap.src = "assets/rift/minimap.png";
function drawMap() {
  const c = $("#map").getContext("2d"),
    n = 180;
  c.fillStyle = "#081b23";
  c.fillRect(0, 0, n, n);
  if (state.zone === 5) {
    if (riftMinimap.complete && riftMinimap.naturalWidth)
      c.drawImage(riftMinimap, 0, 0, n, n);
    const point = (x, z) => [((x + 75) / 148) * n, n - ((z + 75) / 148) * n];
    for (const e of state.enemies) {
      const p = point(e[0], e[1]);
      c.fillStyle = e[4] ? "#ffcc66" : "#df4650";
      c.beginPath();
      c.arc(...p, e[4] ? 3 : 1.5, 0, Math.PI * 2);
      c.fill();
    }
    const p = point(...state.pos);
    c.strokeStyle = "#fff1b1";
    c.lineWidth = 1.5;
    c.fillStyle = "#00dddb";
    c.beginPath();
    c.arc(...p, 3.8, 0, Math.PI * 2);
    c.fill();
    c.stroke();
    return;
  }
  c.strokeStyle = "#243b43";
  c.lineWidth = 12;
  c.beginPath();
  c.moveTo(90, 8);
  c.lineTo(90, 172);
  c.moveTo(8, 90);
  c.lineTo(172, 90);
  c.stroke();
  c.strokeStyle = "#8b764b";
  c.lineWidth = 1;
  c.strokeRect(8, 8, 164, 164);
  for (const [x, z] of [
    [-11, -10],
    [11, -10],
    [-11, 10],
    [11, 10],
    [-23, 0],
    [23, 0],
  ]) {
    c.fillStyle = ZONES[state.zone].color;
    c.fillRect(90 + x * 2.3 - 5, 90 + z * 2.3 - 5, 10, 10);
  }
  for (const e of state.enemies) {
    c.fillStyle = e[4] ? "#ffbe54" : "#ed5264";
    c.beginPath();
    c.arc(90 + e[0] * 2.3, 90 + e[1] * 2.3, e[4] ? 4 : 2, 0, Math.PI * 2);
    c.fill();
  }
  c.fillStyle = "#6bf7ed";
  c.beginPath();
  c.arc(90 + state.pos[0] * 2.3, 90 + state.pos[1] * 2.3, 3.5, 0, Math.PI * 2);
  c.fill();
}
let notifyTimer;
function notify(t) {
  $("#notification").textContent = t;
  $("#notification").style.opacity = 1;
  clearTimeout(notifyTimer);
  notifyTimer = setTimeout(() => ($("#notification").style.opacity = 0), 4200);
}
function modal(type, title, body, cls = "") {
  modalType = type;
  keys.clear();
  $("#modal").hidden = false;
  $("#modalCard").className = cls;
  $("#modalCard").innerHTML =
    `${["upgrade", "result"].includes(type) ? "" : `<button class="close" aria-label="Close dialog" data-action="close">×</button>`}<p class="eyebrow">ARCANE SURVIVORS</p><h2 id="modalTitle">${title}</h2>${body}`;
  $("#tooltip").hidden = true;
  $("#modalCard button")?.focus({ preventScroll: true });
}
function closeModal() {
  modalType = "";
  $("#modal").hidden = true;
  keys.clear();
  $("#game").focus({ preventScroll: true });
}
function showPause() {
  modal(
    "pause",
    "THE RIFT CAN WAIT",
    `<p class="dialog-intro">Your run is paused. Refine your build or return to the fight.</p><div class="dialog-actions"><button class="primary" data-action="resume">RESUME</button><button data-action="shop">ITEM SHOP</button><button data-action="settings">SETTINGS</button><button data-action="end">END RUN</button></div>`,
  );
}
function showUpgrade() {
  const c = champions[NAMES[state.champ]];
  modal(
    "upgrade",
    "CHOOSE YOUR UPGRADE",
    `<p class="dialog-intro">Level ${state.level} · Choose one. Your champion’s identity stays yours.</p><div class="choice-grid">${state.choices
      .map((choice, i) => {
        const spell = choice < 4,
          cfg = spell
            ? [
                c.spells[choice].name,
                ADAPTED[c.name][choice],
                c.spells[choice].icon,
              ]
            : BONUS[choice - 4];
        return `<button class="choice" data-pick="${i}"><kbd>${i + 1}</kbd>${img(cfg[2])}<small>${spell ? `RANK ${state.ranks[choice]} → ${state.ranks[choice] + 1}` : "STAT UPGRADE"}</small><b>${esc(cfg[0])}</b><p>${spell ? `More power. ${esc(cfg[1])}` : cfg[1]}</p></button>`;
      })
      .join(
        "",
      )}</div><p class="small muted" style="margin-top:18px">Pick with 1, 2, or 3. Restore 12% health and 70 mana after choosing.</p>`,
  );
}
function showResult() {
  modal(
    "result",
    state.mode === "win" ? "DISTRICT SURVIVED" : "YOUR LEGEND CONTINUES",
    `<p class="dialog-intro">${NAMES[state.champ]} · ${ZONES[state.zone].name} · ${BUILDS[state.build]} start</p><div class="score-grid"><div><b>${timeText(state.time)}</b><span>SURVIVED</span></div><div><b>${state.kills}</b><span>ENEMIES DEFEATED</span></div><div><b>${state.level}</b><span>LEVEL REACHED</span></div></div><div class="dialog-actions"><button class="primary" data-action="retry">${state.expedition ? "RETURN TO SANCTUARY" : "PLAY AGAIN"}</button><button data-action="menu">CHOOSE CHAMPION</button></div>`,
  );
}
let selectedShopItem = 3031,
  shopTab = "ALL ITEMS";
function showShop() {
  if (state?.mode === "play") send("pause");
  const item =
    items.find((x) => x.id == selectedShopItem) ||
    items.find((x) => ITEMS[x.id]);
  if (item) selectedShopItem = +item.id;
  const filtered = items.filter(
    (it) =>
      ITEMS[it.id] &&
      (shopFilter === "ALL" || ITEMS[it.id][0] === shopFilter) &&
      (shopTab !== "RECOMMENDED" ||
        ITEMS[it.id][0] === BUILDS[selection.build] ||
        ITEMS[it.id][0] === "BOOTS"),
  );
  const detail = item ? ITEMS[item.id] : null;
  modal(
    "shop",
    "ITEM SHOP",
    `<div class="league-shop-tabs">${["RECOMMENDED", "ALL ITEMS"].map((x) => `<button data-shoptab="${x}" class="${shopTab === x ? "selected" : ""}">${x}</button>`).join("")}</div>
    <div class="league-shop-body"><aside class="league-shop-bag"><p>INVENTORY</p><div class="inventory-list" id="shopInventory"></div><small>Select an owned item to sell.</small><b class="shop-wallet">◉ <span id="shopGold">${state?.gold || 0}</span></b></aside>
    <section class="league-shop-catalog"><input id="itemSearch" placeholder="Click Here to Search" aria-label="Search items"><div class="filters">${["ALL", ...BUILDS, "BOOTS"].map((x) => `<button class="${x === shopFilter ? "selected" : ""}" data-filter="${x}">${x}</button>`).join("")}</div><p class="shop-tier">LEGENDARY & BOOTS</p><div class="shop-grid">${filtered.map((it) => `<button class="shop-icon ${+it.id === selectedShopItem ? "selected" : ""}" data-itemselect="${it.id}" data-search="${esc(it.name.toLowerCase())}" data-tip="item-${it.id}" aria-label="Select ${esc(it.name)}">${img(it.icon)}<small>${ITEMS[it.id][1]}</small></button>`).join("")}</div><p class="shop-mode-note">Survivor equipment • 6 inventory slots • 1 pair of boots</p></section>
    <aside class="league-shop-detail">${item ? `<div class="shop-item-title">${img(item.icon)}<div><b>${esc(item.name)}</b><span>${ITEMS[item.id][0]}</span></div></div><p>${detail[2]}</p><div class="shop-price">◉ ${detail[1]}</div><button class="primary" data-buy="${item.id}">PURCHASE</button>` : ""}<button data-action="resume" class="shop-return">RETURN TO WORLD</button></aside></div>`,
    "league-shop",
  );
  updateShopAffordability();
}
function updateShopAffordability() {
  if (!state) return;
  $("#shopGold").textContent = state.gold;
  $$("[data-buy]").forEach((b) => {
    const id = +b.dataset.buy;
    const boots =
      ITEMS[id][0] === "BOOTS" &&
      state.items.some((x) => ITEMS[x][0] === "BOOTS");
    b.disabled =
      state.items.length >= 6 ||
      state.items.includes(id) ||
      state.gold < ITEMS[id][1] ||
      boots;
  });
  const el = $("#shopInventory");
  const key = state.items.join(",");
  if (el.dataset.items !== key) {
    el.dataset.items = key;
    el.innerHTML =
      state.items
        .map(
          (id, i) =>
            `<button data-sell="${i}">${img("item-" + id + ".png")} Sell · ${Math.floor(ITEMS[id][1] * 0.6)}</button>`,
        )
        .join("") ||
      '<span class="small muted">No items yet. Start with boots or save for a power spike.</span>';
  }
}
function showSettings(tab = settingsTab) {
  settingsTab = tab;
  if (state?.mode === "play") send("pause");
  const check = (key, label, desc = "") =>
    `<label class="setting"><span>${label}<small>${desc}</small></span><input type="checkbox" data-setting="${key}" ${settings[key] ? "checked" : ""}></label>`;
  const slider = (key, label, min, max, step) =>
    `<label class="setting"><span>${label} <small data-value="${key}">${Math.round(settings[key] * 100)}%</small></span><input type="range" data-setting="${key}" min="${min}" max="${max}" step="${step}" value="${settings[key]}"></label>`;
  let content = "";
  if (tab === "controls")
    content = `<label class="setting"><span>Control scheme<small>Aim skillshots with your cursor. Targeted attacks select the nearest enemy.</small></span><select data-setting="movement"><option value="wasd" ${settings.movement === "wasd" ? "selected" : ""}>WASD + 1–4 spells / C heal / F flash</option><option value="league" ${settings.movement === "league" ? "selected" : ""}>Right-click + QWER / D heal / F flash</option></select></label>${check("auto", "Automatically cast champion spells", "Basic attacks always fire automatically. Toggle with the HUD AUTO button.")}${slider("sensitivity", "Camera sensitivity", 0.2, 3, 0.1)}${check("invertX", "Invert horizontal mouse")}${check("invertY", "Invert vertical mouse")}<p class="dialog-intro" style="margin-top:18px">Drag the mouse: rotate and tilt. Mouse wheel: zoom. Home: reset camera. Right-click without dragging: move in League mode. Arrow keys: movement in either scheme. B: shop. Esc: pause. On touch screens use the joystick and tap ability icons.</p>`;
  if (tab === "graphics")
    content = `<label class="setting"><span>Antialiasing<small>Off uses less GPU power.</small></span><select data-setting="quality"><option value="1" ${settings.quality ? "selected" : ""}>4× multisampling</option><option value="0" ${!settings.quality ? "selected" : ""}>Off</option></select></label>${slider("brightness", "Brightness", 0.6, 1.5, 0.05)}${slider("hud", "HUD size", 0.7, 1.3, 0.05)}${check("numbers", "Floating damage numbers")}${check("bars", "Enemy health bars")}<label class="setting"><span>Camera distance</span><input type="range" data-setting="zoom" min="7" max="30" step="1" value="${settings.zoom}"></label>`;
  if (tab === "audio")
    content =
      slider("master", "Master volume", 0, 1, 0.05) +
      slider("sfx", "Effects volume", 0, 1, 0.05) +
      slider("music", "Ambient synth", 0, 1, 0.05) +
      '<p class="dialog-intro" style="margin-top:18px">Original synthesized effects and ambience. Audio starts after your first interaction.</p>';
  if (tab === "save")
    content = `<p class="dialog-intro">Settings, champion selection and your last 50 completed runs are stored in this browser. Active runs are not saved across reloads. Export a backup to move your records.</p><div class="dialog-actions"><button data-action="export">EXPORT BACKUP</button><button data-action="import">IMPORT BACKUP</button><button data-action="defaults">RESET SETTINGS</button></div><p id="importMessage" class="small muted" style="margin-top:18px">${storageOK ? "Browser storage is available." : "Browser storage is unavailable. Use Export Backup."}</p>`;
  modal(
    "settings",
    "SETTINGS",
    `<div class="settings-tabs">${["controls", "graphics", "audio", "save"].map((t) => `<button data-tab="${t}" class="${t === tab ? "selected" : ""}">${t.toUpperCase()}</button>`).join("")}</div>${content}<div class="dialog-actions"><button class="primary" data-action="close">DONE</button></div>`,
  );
}
function showRecords() {
  modal(
    "records",
    "YOUR LEGACY",
    `<p class="dialog-intro">${saved.records.filter((r) => r.win).length} district victories · ${saved.records.length} completed runs recorded locally.</p>${saved.records.length ? saved.records.map((r) => `<div class="record">${img(champions[NAMES[r.champ]].portrait)}<div><strong>${NAMES[r.champ]}</strong><br><span>${ZONES[r.zone].name} · ${r.win ? "VICTORY" : "DEFEATED"} · ${r.date}</span></div><span class="record-score">${r.kills} kills · ${timeText(r.time)}</span></div>`).join("") : '<p class="dialog-intro">Your story starts with your first run.</p>'}`,
  );
}
function showHelp() {
  modal(
    "help",
    "ONE CHAMPION. YOUR BUILD.",
    `<p class="dialog-intro">Pick a champion, location and starting build. Your champion’s basic attacks fire automatically. Survive the waves, collect blue crystals, choose upgrades, and defeat the district boss.</p><div class="setting"><span>Move</span><b>${settings.movement === "wasd" ? "WASD / arrows" : "Right-click / arrows"}</b></div><div class="setting"><span>Champion abilities</span><b>${settings.movement === "wasd" ? "1 / 2 / 3 / 4" : "Q / W / E / R"}</b></div><div class="setting"><span>Heal / Flash</span><b>${settings.movement === "wasd" ? "C / F" : "D / F"}</b></div><div class="setting"><span>Shop / Pause</span><b>B / Esc</b></div><p class="dialog-intro" style="margin-top:18px">Q/W/E start available. R unlocks at level 6; Jayce can switch forms from level 1. Jinx’s Q toggles weapons; Vi’s W is passive. AP scales magic abilities; AD powers attacks and physical abilities; lethality counters armor; tank stats help survive. The shop uses survivor-mode balance, shown on each item.</p><div class="dialog-actions"><button class="primary" data-action="close">UNDERSTOOD</button></div>`,
  );
}
function tooltip(id, x, y) {
  let title = "",
    desc = "",
    foot = "";
  const c =
    champions[
      NAMES[
        state?.mode === "menu"
          ? selection.champ
          : (state?.champ ?? selection.champ)
      ]
    ];
  if (id.startsWith("spell-")) {
    const i = +id.slice(6);
    title = c.spells[i].name;
    desc = ADAPTED[c.name][i];
    foot =
      "Survivor adaptation · " +
      (i === 3 ? "Unlocks at level 6" : "Champion-specific ability");
  } else if (id === "passive") {
    title = c.passive.name;
    desc = PASSIVES[NAMES.indexOf(c.name)];
  } else if (id.startsWith("item-")) {
    const it = items.find((t) => t.id === +id.slice(5));
    title = it?.name || "Item";
    desc = ITEMS[it?.id]?.[2] || "";
  } else {
    title = id === "heal" ? "Heal" : "Flash";
    desc =
      id === "heal"
        ? "Restore 28% maximum health plus 50. Base cooldown: 30 seconds."
        : "Blink toward the nearest enemy or your facing direction. Briefly avoids damage. Base cooldown: 12 seconds.";
  }
  $("#tooltip").innerHTML =
    `<b>${esc(title)}</b>${esc(desc)}<small>${esc(foot)}</small>`;
  $("#tooltip").hidden = false;
  $("#tooltip").style.left =
    Math.max(10, Math.min(innerWidth - 285, x - 120)) + "px";
  $("#tooltip").style.top =
    Math.max(10, Math.min(innerHeight - 170, y - 170)) + "px";
}
document.addEventListener("pointerover", (e) => {
  const b = e.target.closest("[data-tip]");
  if (b) tooltip(b.dataset.tip, e.clientX, e.clientY);
});
document.addEventListener("pointerout", (e) => {
  if (e.target.closest("[data-tip]")) $("#tooltip").hidden = true;
});
document.addEventListener("click", (e) => {
  const b = e.target.closest("button");
  if (!b || b.disabled) return;
  soundStart();
  if (b.dataset.champ !== undefined) selectPart("champ", +b.dataset.champ);
  else if (b.dataset.zone !== undefined) selectPart("zone", +b.dataset.zone);
  else if (b.dataset.build !== undefined) selectPart("build", +b.dataset.build);
  else if (b.dataset.cast !== undefined && state?.mode === "play")
    send("cast", +b.dataset.cast);
  else if (b.dataset.pick !== undefined) send("pick", +b.dataset.pick);
  else if (b.dataset.itemselect) {
    selectedShopItem = +b.dataset.itemselect;
    showShop();
  } else if (b.dataset.shoptab) {
    shopTab = b.dataset.shoptab;
    showShop();
  } else if (b.dataset.buy) send("buy", +b.dataset.buy);
  else if (b.dataset.sell !== undefined) send("sell", +b.dataset.sell);
  else if (b.dataset.filter) {
    shopFilter = b.dataset.filter;
    showShop();
  } else if (b.dataset.tab) showSettings(b.dataset.tab);
  else if (b.dataset.action) action(b.dataset.action);
});
function action(a) {
  switch (a) {
    case "resume":
      closeModal();
      if (state?.mode === "paused") send("pause");
      break;
    case "close":
      if (state?.mode === "paused") {
        showPause();
      } else closeModal();
      break;
    case "shop":
      showShop();
      break;
    case "settings":
      showSettings();
      break;
    case "end":
      modal(
        "confirm",
        "LEAVE THIS RUN?",
        `<p class="dialog-intro">Your expedition progress is saved on this browser. Survivor runs end when you leave.</p><div class="dialog-actions"><button data-action="menu">END RUN</button><button class="primary" data-action="backpause">KEEP PLAYING</button></div>`,
      );
      break;
    case "backpause":
      showPause();
      break;
    case "menu":
      closeModal();
      send("menu");
      break;
    case "recall":
      closeModal();
      send("recall");
      break;
    case "retry":
      closeModal();
      send(state?.expedition ? "respawn" : "start");
      break;
    case "export": {
      const blob = new Blob([JSON.stringify(saved, null, 2)], {
          type: "application/json",
        }),
        url = URL.createObjectURL(blob),
        a = document.createElement("a");
      a.href = url;
      a.download = "Arcane-Survivors-Backup.json";
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      break;
    }
    case "import":
      $("#importSave").click();
      break;
    case "defaults":
      settings = { ...DEFAULTS };
      applySettings();
      showSettings();
      break;
  }
}
$("#importSave").addEventListener("change", async (e) => {
  const f = e.target.files[0];
  if (!f) return;
  try {
    if (f.size > 128000) throw Error("Backup is too large.");
    saved = validateSave(JSON.parse(await f.text()));
    settings = saved.settings;
    selection = saved.selection;
    applySettings();
    renderMenu();
    if (state?.mode === "menu") send("select");
    $("#importMessage").textContent = "Backup imported successfully.";
  } catch (err) {
    $("#importMessage").textContent = err.message;
  }
  e.target.value = "";
});
$("#modalCard").addEventListener("input", (e) => {
  const k = e.target.dataset.setting;
  if (!k) return;
  const v =
    e.target.type === "checkbox"
      ? e.target.checked
      : e.target.tagName === "SELECT" && k === "movement"
        ? e.target.value
        : Number(e.target.value);
  settings[k] = v;
  applySettings();
  const label = $(`[data-value="${k}"]`);
  if (label) label.textContent = Math.round(v * 100) + "%";
  if (state && state.mode !== "menu") prepareHUD();
});
$("#startBtn").onclick = () => {
  soundStart();
  closeModal();
  send("start");
};
$("#settingsBtn").onclick = () => showSettings();
$("#recordsBtn").onclick = () => showRecords();
$("#helpBtn").onclick = () => showHelp();
$("#playTab").onclick = () => closeModal();
$("#pauseBtn").onclick = () => send("pause");
$("#shopBtn").onclick = () => showShop();
$("#autoBtn").onclick = () => {
  settings.auto = !settings.auto;
  applySettings();
};
$("#fullscreenBtn").onclick = async () => {
  try {
    if (document.fullscreenElement) await document.exitFullscreen();
    else await document.documentElement.requestFullscreen();
  } catch {
    notify("Fullscreen is unavailable in this browser view.");
  }
};
$("#creditsBtn").onclick = () =>
  modal(
    "credits",
    "BUILT FOR THE RIFT",
    `<p class="dialog-intro">A noncommercial fan prototype. League of Legends, Arcane, their champions and original game assets belong to Riot Games. Not affiliated with or endorsed by Riot Games.</p><p class="dialog-intro">Built with Rust, Bevy 0.18.1, WebAssembly and WebGPU—the same underlying engine family as the inspected Azeroth Survivors reference. Original champion models and animations were converted from the user’s authorized local League installation. UI icons use Riot Data Dragon 16.21.1. Arenas and survivor-mode gameplay are original implementations.</p><p class="small muted">This first edition contains six champions and five arenas. Balance and some item effects are adapted for solo survival; tooltips describe what is implemented.</p>`,
  );
$("#retryBoot").onclick = () => location.reload();
document.addEventListener("keydown", (e) => {
  if (e.target.matches("input,select,textarea")) return;
  if (
    [
      "ArrowUp",
      "ArrowDown",
      "ArrowLeft",
      "ArrowRight",
      "Space",
      "Tab",
    ].includes(e.code) &&
    state?.mode === "play"
  )
    e.preventDefault();
  if (e.repeat) {
    keys.add(e.code);
    return;
  }
  soundStart();
  if (e.code === "Escape") {
    e.preventDefault();
    if (modalType === "upgrade") return;
    if (state?.mode === "play") send("pause");
    else if (modalType) {
      if (state?.mode === "paused") {
        if (modalType === "pause") action("resume");
        else showPause();
      } else closeModal();
    }
    return;
  }
  if (
    state?.mode === "upgrade" &&
    ["Digit1", "Digit2", "Digit3"].includes(e.code)
  ) {
    send("pick", Number(e.code.slice(-1)) - 1);
    return;
  }
  if (e.code === "KeyB" && ["play", "paused"].includes(state?.mode)) {
    if (modalType === "shop") action("resume");
    else showShop();
    return;
  }
  if (modalType) return;
  keys.add(e.code);
  if (state?.mode === "play") {
    const ability =
      settings.movement === "wasd"
        ? ["Digit1", "Digit2", "Digit3", "Digit4", "KeyC", "KeyF"]
        : ["KeyQ", "KeyW", "KeyE", "KeyR", "KeyD", "KeyF"];
    const index = ability.indexOf(e.code);
    if (index >= 0) {
      e.preventDefault();
      send("cast", index);
    }
    if (e.code === "Space") {
      e.preventDefault();
      send("cast", 5);
    }
  }
});
document.addEventListener("keyup", (e) => keys.delete(e.code));
window.addEventListener("blur", () => {
  keys.clear();
  if (state?.mode === "play") send("pause");
});
document.addEventListener("visibilitychange", () => {
  if (document.hidden && state?.mode === "play") send("pause");
});
window.addEventListener("beforeunload", (e) => {
  if (["play", "paused", "upgrade"].includes(state?.mode)) {
    e.preventDefault();
    e.returnValue = "";
  }
});
const sceneCanvas = $("#game");
const overUI = (e) =>
  !!e.target.closest(
    "button,input,select,label,a,#modal,.panel,.hero-card,header,footer,#joystick",
  );
document.addEventListener("contextmenu", (e) => {
  if (!overUI(e)) e.preventDefault();
});
document.addEventListener("pointerdown", (e) => {
  if (overUI(e) || modalType || e.pointerType === "touch") return;
  if (![0, 1, 2].includes(e.button)) return;
  e.preventDefault();
  soundStart();
  sceneCanvas.focus();
  drag = {
    x: e.clientX,
    y: e.clientY,
    startX: e.clientX,
    startY: e.clientY,
    button: e.button,
    moved: false,
    id: e.pointerId,
  };
  sceneCanvas.setPointerCapture(e.pointerId);
  document.body.classList.add("orbiting");
});
document.addEventListener("pointermove", (e) => {
  if (!overUI(e))
    aim = [(e.clientX / innerWidth) * 2 - 1, 1 - (e.clientY / innerHeight) * 2];
  if (!drag) return;
  const dx = e.clientX - drag.x,
    dy = e.clientY - drag.y;
  if (Math.hypot(e.clientX - drag.startX, e.clientY - drag.startY) > 4)
    drag.moved = true;
  if (drag.moved) {
    yaw -= dx * 0.004 * settings.sensitivity * (settings.invertX ? -1 : 1);
    pitch = Math.max(
      0.16,
      Math.min(
        1.32,
        pitch + dy * 0.004 * settings.sensitivity * (settings.invertY ? -1 : 1),
      ),
    );
  }
  drag.x = e.clientX;
  drag.y = e.clientY;
});
function finishOrbit(e) {
  if (!drag) return;
  if (
    !drag.moved &&
    drag.button === 2 &&
    settings.movement === "league" &&
    state?.mode === "play"
  )
    target = [
      (e.clientX / innerWidth) * 2 - 1,
      1 - (e.clientY / innerHeight) * 2,
    ];
  if (sceneCanvas.hasPointerCapture(drag.id))
    sceneCanvas.releasePointerCapture(drag.id);
  drag = null;
  document.body.classList.remove("orbiting");
}
document.addEventListener("pointerup", finishOrbit);
document.addEventListener("pointercancel", () => {
  drag = null;
  document.body.classList.remove("orbiting");
});
document.addEventListener(
  "wheel",
  (e) => {
    if (overUI(e) || modalType) return;
    e.preventDefault();
    settings.zoom = Math.max(5, Math.min(30, settings.zoom + e.deltaY * 0.012));
  },
  { passive: false },
);
document.addEventListener("keydown", (e) => {
  if (e.code === "Home") {
    yaw = 0;
    pitch = 0.6;
    settings.zoom = 15;
  }
});
$("#joystick").addEventListener("pointerdown", (e) => {
  $("#joystick").setPointerCapture(e.pointerId);
  stickMove(e);
});
$("#joystick").addEventListener("pointermove", (e) => {
  if (e.buttons) stickMove(e);
});
for (const event of ["pointerup", "pointercancel"])
  $("#joystick").addEventListener(event, () => {
    stick = { x: 0, z: 0 };
    $("#joystick i").style.transform = "";
  });
function stickMove(e) {
  const r = $("#joystick").getBoundingClientRect();
  let x = (e.clientX - r.left - r.width / 2) / 35,
    z = (e.clientY - r.top - r.height / 2) / 35;
  const len = Math.max(1, Math.hypot(x, z));
  stick = { x: x / len, z: z / len };
  $("#joystick i").style.transform =
    `translate(${stick.x * 30}px,${stick.z * 30}px)`;
}
$("#touchFlash").onclick = () => send("cast", 5);
async function boot() {
  try {
    if (!navigator.gpu)
      throw Error(
        "This game needs WebGPU. Open it in a current Chrome or Edge with hardware acceleration enabled.",
      );
    const [cs, it] = await Promise.all([
      fetch("assets/champions.json").then((r) => r.json()),
      fetch("assets/items.json").then((r) => r.json()),
    ]);
    champions = cs;
    items = it;
    renderMenu();
    applySettings();
    $("#bootText").textContent = "Downloading the 3D engine…";
    const response = await fetch("pkg/arcane_survivors_bg.wasm.gz");
    if (!response.ok)
      throw Error("The game engine could not be loaded. Please reload.");
    const total = +response.headers.get("content-length") || 26000000,
      reader = response.body.getReader();
    let chunks = [],
      count = 0;
    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      chunks.push(value);
      count += value.length;
      $("#bootProgress").style.width = Math.min(85, (count / total) * 85) + "%";
      $("#bootDetail").textContent =
        `${(count / 1048576).toFixed(1)} MB · compressed engine · champion assets load next`;
    }
    const wasm = new Uint8Array(count);
    let offset = 0;
    for (const chunk of chunks) {
      wasm.set(chunk, offset);
      offset += chunk.length;
    }
    $("#bootText").textContent = "Starting WebGPU and preparing the district…";
    $("#bootProgress").style.width = "90%";
    const { default: init } = await import("./pkg/arcane_survivors.js");
    const expanded = await new Response(
      new Blob([wasm]).stream().pipeThrough(new DecompressionStream("gzip")),
    ).arrayBuffer();
    await init({ module_or_path: expanded });
    send("select");
  } catch (e) {
    console.error(e);
    $("#bootText").textContent = e.message;
    $("#bootDetail").textContent = "The game did not start.";
    $("#retryBoot").hidden = false;
  }
}
boot();

document.addEventListener("input", (e) => {
  if (e.target.id === "itemSearch") {
    const query = e.target.value.trim().toLowerCase();
    $$("[data-search]").forEach(
      (b) => (b.hidden = !b.dataset.search.includes(query)),
    );
  }
});

$("#map").addEventListener("pointerdown", (e) => {
  e.stopPropagation();
  if (state?.zone !== 5 || state.mode !== "play") return;
  e.preventDefault();
  const box = e.currentTarget.getBoundingClientRect();
  mapTarget = [
    ((e.clientX - box.left) / box.width) * 148 - 75,
    (1 - (e.clientY - box.top) / box.height) * 148 - 75,
  ];
});
$("#map").addEventListener("contextmenu", (e) => e.preventDefault());

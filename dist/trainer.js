import {moveButton,viewButton,buttonHeld,moveLabel,keyLabel,spellSlot} from './controls.mjs';
import {browserStorage} from './browser-storage.mjs';
import {arenaSlots,arenaResult} from './arena-mode.mjs';
import {TIERS} from './progression.mjs';
import {createBootScreen} from './boot-screen.mjs';
const bootScreen=createBootScreen();
import {championDifficulty,difficultyStars} from './champion-difficulty.mjs';
import {resultRankMarkup,resultActionMarkup} from './result-rank.mjs';
import {mountVfxReview} from './vfx-review.mjs';
import {mountResponsive} from './responsive.mjs';
import {frameMarkup} from './frame.mjs';
import {createDiagnostics} from './diagnostics.mjs';
const diagnostics=createDiagnostics();
import { mountTrainer } from "./trainer-shell.mjs";
import { OriginalAudio, requiredAudio } from "./threat-audio.mjs";
import { installAssetPacks } from "./asset-packs.mjs";
import { cleanTrainingSave } from "./trainer-save.mjs";
const $ = (s) => document.querySelector(s),
  $$ = (s) => [...document.querySelectorAll(s)];
const REVIEW_SPEED = new URLSearchParams(location.search).has('particle-preview') ? 0.25 : 1;
const NAMES = [
  "Jinx",
  "Vi",
  "Ekko",
  "Caitlyn",
  "Jayce",
  "Viktor",
  "Riven",
  "Ahri",
  "Nidalee",
  "Sylas",
  "Yasuo",
  "Ezreal",
];
const KITS = {
  11: { slots: [2], text: "E: Arcane Shift · blink toward the cursor" },
  1: { slots: [0], text: "Q: hold to charge · release to dash" },
  3: { slots: [2], text: "E: fire net · recoil backward" },
  2: { slots: [2, 3], text: "E: roll + target blink · R: rewind" },
  6: { slots: [0, 2], text: "Q: three casts · E: dash" },
  7: { slots: [3], text: "R: three Spirit Rush dashes" },
  8: { slots: [1, 3], text: "W: cougar Pounce · R: transform" },
  9: { slots: [1, 2], text: "E: dash + chain · W: target dash" },
  10: { slots: [0, 1, 2], text: "Q: tornado · E: champion dash · W: wall" },
};
const MAPS = ["Summoner’s Rift", "Howling Abyss", "Magma Bridge (custom)"];
// Reference lobby order; stable engine IDs and all playable champions are preserved.
const ORDER = [10,6,8,2,7,11,3,1,0,9,4,5];
const DIFFICULTIES = ["NEWBIE", "STANDARD", "EXPERT", "MASTER"];
const PATTERNS = [
  {
    name: "Precision",
    sub: "JINX · ZAP!",
    icon: "⌁",
    text: "Read one narrow skillshot. Practice short clicks and clean sidesteps.",
  },
  {
    name: "Mixed",
    sub: "JINX · CAITLYN · JAYCE · LUX · MORGANA · ASHE",
    icon: "◇",
    text: "Read seven original spell families with committed aim.",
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
  saved = cleanTrainingSave(JSON.parse(browserStorage.getItem(KEY) || "{}"));
} catch {
  saved = cleanTrainingSave({});
}
let features;
const originalAudio=new OriginalAudio();
function soundClips(ahead=1/60){
 const selection={...features?.selection(),...vfxReview?.input()};
 const d=state?.mode==='play'?state.drill:null;
 return requiredAudio({mode:d?.runMode||selection.run_mode,tier:d?.enraged?10:d?.tier??selection.tier??0,seconds:(d?.encounterTime||0)+ahead,champion:saved.champ,spell:selection.review_spell});
}
let soundRequest='';
let assetInstall,queuedStart=false,sessionWaitAt=0;
const sessionLoading=document.createElement('div');sessionLoading.id='sessionLoading';sessionLoading.hidden=true;sessionLoading.setAttribute('role','status');sessionLoading.innerHTML='<strong>Preparing your arena</strong><span>Your timer starts when the scene and attacks are ready.</span>';
sessionLoading.style.cssText='position:fixed;inset:0;z-index:120;background:#06121eef;place-content:center;text-align:center;color:#f0e6ce;pointer-events:none';
const loadingStyle=document.createElement('style');loadingStyle.textContent='#sessionLoading:not([hidden]){display:grid;gap:16px}#sessionLoading strong{font:32px Beaufort,serif;color:#e2c17b}#sessionLoading span{font:15px Spiegel,sans-serif}';document.head.append(loadingStyle);document.body.append(sessionLoading);
let assetWaitStarted=0,assetWaitSelection='',assetWaitReported=false,lastAssetProgress=0;
function prepareUpcomingAudio(){
 if(!saved.sound||state?.mode!=='play')return;
 const clips=soundClips(10),key=clips.join('|');if(key===soundRequest)return;soundRequest=key;
 originalAudio.unlock(()=>{},clips).catch(error=>{soundRequest='';send('pause');modal('audio','SOUND COULD NOT LOAD','<p>'+esc(error.message)+'</p><button id="continueMuted">CONTINUE WITHOUT SOUND</button>');$('#continueMuted').onclick=()=>{saved.sound=false;save();closeModal();send('pause');};});
}
let champions = {},
  state = null,
  ready = false,
  startPending = false,
  lastMode = "",
  modalType = "",
  commands = [],
  keys = new Set(),
  aim = null,
  target = null,
  moveHeld = false,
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
    browserStorage.setItem(KEY, JSON.stringify(saved));
    $("#saveStatus").textContent = "Personal records saved on this browser";
  } catch {
    $("#saveStatus").textContent = "Browser storage unavailable";
  }
}
function send(cmd, arg = 0) {
  if(cmd==='start' && features && !features.canLaunch())return;
  if(cmd==='start'){$('#notification').textContent='';resetInput();features?.onLaunch();}
  commands.push({ cmd, arg });
  if (commands.length > 10) commands.shift();
}
function resetInput() {
  keys.clear();
  moveHeld = false;
  touchSteer = null;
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
const vfxReview=mountVfxReview(send,()=>showResult({...state,mode:'win',drill:{...state.drill,runMode:'release',tier:0,tierName:'Copper',pattern:1,hits:2,dodged:24,best:16,reason:'All three locations cleared',encounterTime:60,score:2800,completedLocations:3}}),()=>originalAudio.status(),()=>{const d=diagnostics.snapshot();return {...d,inputEvents:d.inputEvents.length};},()=>{closeModal();return originalAudio.unlock();});
const responsive=mountResponsive();
let touchSteer=null;
window.arcaneInput = () => {
  if (
    moveHeld &&
    state?.mode === "play" &&
    !modalType &&
    performance.now() - lastSteer > (features?.profile.settings.steerMs||75)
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
    // Explicit visual QA URL only; normal training always runs at real time.
    review_speed: REVIEW_SPEED,
    difficulty: saved.difficulty,
    pattern: saved.pattern,
    champion_level: saved.championLevel,
    progression: saved.progression,
    arena: saved.arena,
    mx: active
      ? Number(keys.has("ArrowRight")) - Number(keys.has("ArrowLeft"))
      : 0,
    mz: active
      ? Number(keys.has("ArrowDown")) - Number(keys.has("ArrowUp"))
      : 0,
    yaw: state?.mode === "menu" || !state ? yaw : Math.PI,
    pitch: state?.mode === "menu" || !state ? pitch : 1.02,
    zoom: state?.mode === "menu" || !state ? responsive.preview().zoom : saved.zoom,
    preview_center:responsive.preview().preview_center,
    aim,
    target,
    auto: false,
    audio_ready:!saved.sound||originalAudio.hasClips(soundClips()),
    quality: saved.quality,
    aspect: innerWidth / innerHeight,
    ...(features?.input(keys)||{}),
    ...(responsive.touch()?{camera_locked:true,camera_pan:[0,0]}:{}),
    ...(vfxReview?.input()||{}),
    ...command,
  };
  target = null;
  diagnostics.input(value,state?.time||0);return JSON.stringify(value);
};
function renderMenu() {
  if (!champions.Jinx) return;
  const c = champions[NAMES[saved.champ]];
  $("#champions").innerHTML = ORDER.map((i) => {
    const n = NAMES[i];
    return `<button class="champion-button ${i === saved.champ ? "selected" : ""}" data-champ="${i}" title="${n} · ${championDifficulty(n).stars}/5 — ${championDifficulty(n).label}" aria-label="Select ${n}, ${championDifficulty(n).stars} of 5 difficulty stars, ${championDifficulty(n).label}" aria-pressed="${i === saved.champ}"><span class="champion-portrait">${img(champions[n].portrait)}${difficultyStars(n)}</span><span><b>${n.toUpperCase()}</b></span></button>`;
  }).join("");
  $("#heroName").textContent = c.name.toUpperCase();
  $("#heroTitle").textContent = c.title.replace(/^./, c => c.toUpperCase());
  const rating=championDifficulty(NAMES[saved.champ]);
  $("#championDifficulty").innerHTML=`<div class="dodge-rating-heading"><span>DODGE DIFFICULTY</span>${difficultyStars(NAMES[saved.champ])}<strong>${rating.label}</strong></div><p>${rating.reason}</p>`;
  $("#menuSpells").innerHTML =
    c.spells
      .map(
        (spell, i) =>
          '<span class="incoming-icon ' +
          (KITS[saved.champ]?.slots.includes(i)
            ? "active-mobility"
            : "inactive-mobility") +
          '" title="' +
          esc(spell.name) +
          '">' +
          img(spell.icon) +
          "<kbd>" +
          "QWER"[i] +
          "</kbd></span>",
      )
      .join("") +
    '<p class="kit-description">' +
    esc(
      KITS[saved.champ]?.text ||
        "Practice " + moveLabel(features?.profile.settings).toLowerCase() + " movement with Flash and Ghost",
    ) +
    "</p>";
  $("#buildDetail").textContent = [
    "Red guides · spaced casts",
    "No guides · cast animation + sound",
    "No guides · crossfire + predictive aim",
    "No guides · maximum pressure",
  ][saved.difficulty];
  $("#builds").innerHTML = DIFFICULTIES.map(
    (n, i) =>
      `<button data-difficulty="${i}" class="${i === saved.difficulty ? "selected" : ""}" aria-pressed="${i === saved.difficulty}">${n}</button>`,
  ).join("");
  $("#locations").innerHTML = PATTERNS.map(
    (p, i) =>
      `<button class="location ${i === saved.pattern ? "selected" : ""}" style="--zone:#49b5bf" data-pattern="${i}" aria-pressed="${i === saved.pattern}"><span class="zone-symbol">${'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+["M12 2v5 M12 17v5 M2 12h5 M17 12h5 M19 12a7 7 0 1 1-14 0 7 7 0 1 1 14 0 M12 10v4 M10 12h4","m4 20 15-15 M13 5h6v6 M5 5l14 14 M5 11V5h6 M13 19h6v-6","M10 5a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M2 19a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M16 19a3 3 0 1 0 6 0 3 3 0 1 0-6 0 M7 16l4-8 M15 8l3 8 M8 19h8"][i]+'"></path></svg>'}</span><span><b>${p.name}</b><small>${p.sub}</small></span></button>`,
  ).join("");
  $("#zoneIntel").innerHTML =
    `<div class="intel"><b>THE DRILL</b><p>${PATTERNS[saved.pattern].text}</p><b>${esc(MAPS[saved.arena])}</b><p>Stages become harder every 10 seconds. Five hits end the round. ${saved.champ === 10 ? "Build Q on enemy champions, chain E through fresh targets, block missiles with W." : "Aim your mobility spells with the cursor."}</p></div>`;
  $("#startBtn").innerHTML = "START TRAINING <span>»</span>";
  $("#startBtn").disabled = startPending || queuedStart;
  $("#duration").value = String(saved.duration);
  $("#arena").value = String(saved.arena);
  $("#championLevel").innerHTML = Array.from(
    { length: 18 },
    (_, i) =>
      `<option value="${i + 1}" ${saved.championLevel === i + 1 ? "selected" : ""}>Level ${i + 1}</option>`,
  ).join("");
  $("#progression").checked = saved.progression;
  save();
  features?.render();
}
function prepareHUD() {
  const c = champions[NAMES[state.champ]];
  $("#hudPortrait").src = "assets/" + c.portrait;
  $("#hudPortrait").alt = c.name;
  $("#level").textContent = state.level;
  $("#zoneName").textContent = "REFLEX DIFF";
  $("#mapName").textContent = MAPS[saved.arena];
  $("#abilities").innerHTML =
    c.spells
      .map(
        (spell, i) =>
          '<button class="ability" data-slot="' +
          i +
          '" title="' +
          esc(spell.name) +
          '">' +
          img(spell.icon) +
          '<div class="cooldown" hidden></div><kbd>' +
          "QWER"[i] +
          '</kbd><small class="spell-rank"></small></button>',
      )
      .join("") +
    [4, 5]
      .map(
        (i) =>
          '<button class="ability summoner" data-slot="' +
          i +
          '" aria-label="Cast ' +
          (i === 4 ? "Ghost" : "Flash") +
          '">' +
          img(i === 4 ? "SummonerHaste.png" : "SummonerFlash.png") +
          '<div class="cooldown" hidden></div><kbd>' +
          keyLabel(features?.profile.settings[i === 4 ? "ghostKey" : "flashKey"] || (i === 4 ? "KeyD" : "KeyF")) +
          "</kbd></button>",
      )
      .join("");
  $$("#abilities [data-slot]").forEach(b=>{
    const charge=+b.dataset.slot===0&&state?.champ===1;
    b.onclick=()=>{if(!charge)send('cast',+b.dataset.slot);};
    if(charge){
      let held=false;
      b.onpointerdown=e=>{if(b.disabled)return;e.preventDefault();held=true;b.setPointerCapture(e.pointerId);send('cast',0);};
      const release=()=>{if(held){held=false;send('release_charge');}};
      b.onpointerup=release;b.onpointercancel=release;b.onlostpointercapture=release;
    }
  });
  $("#runHint").innerHTML =
    "<b>RIGHT-CLICK</b> move · hold to steer<br><b>Q W E R</b> champion · <b>D</b> Ghost · <b>F</b> Flash<br><b>S</b> stop · <b>Esc</b> pause · Wheel zoom";
  $("#questTracker").hidden = false;
  $("#bossBar").hidden = true;
}
// The simulation keeps publishing at 60 Hz; unchanged HUD markup need not be
// destroyed and rebuilt on every tick (especially the full spell/target panel).
const hudMarkup = new WeakMap();
function setHudMarkup(element, markup) {
  if (hudMarkup.get(element) === markup) return;
  element.innerHTML = markup;
  hudMarkup.set(element, markup);
}
let lastMapDraw = 0;
function updateHUD() {
  const d = state.drill;
  if (!d) return;
  const combat=d.combat;
  $("#kills").textContent = d.score;
  $("#timer").textContent = (combat||d.runMode==='infinite')?time(d.encounterTime):d.phase===0&&d.tier===0?'GET READY':time(Math.max(0,d.remaining));
  $("#hpText").textContent = combat?`${combat.hp} / ${combat.maxHp} HEALTH · ${combat.kills} KILLS`:`${d.hits} / ${d.hitLimit} HITS · FAIL ON ${d.hitLimit+1}`;
  $("#hpFill").style.width = `${combat?combat.hp/combat.maxHp*100:Math.max(0,100-d.hits/(d.hitLimit+1)*100)}%`;
  $("#manaText").textContent = `${accuracy(d)}% DODGE RATE`;
  $("#manaFill").style.width = accuracy(d) + "%";
  $("#xpFill").style.width =
    Math.min(100, (state.time / state.duration) * 100) + "%";
  $("#bossCountdown").textContent =
    (combat?'ARENA · '+(combat.hard?'HARD':'EASY')+' · WAVE '+combat.wave+' · ×'+combat.multiplier.toFixed(2):d.runMode==='infinite'?'INFINITE · WAVE '+d.wave+' · '+(TIERS[d.tier]||d.tierName).toUpperCase():d.runMode==="practice" ? "ASSISTED PRACTICE" : (TIERS[d.tier]||d.tierName).toUpperCase()+" · LOCATION "+(d.challengeStage+1)+" / 3") + (d.guides?" · GUIDES ON":"");
  setHudMarkup($("#champStats"),
    `<span>MOVE SPEED <b>${Math.round(state.stats.speed * 100)}</b></span><span>DODGED <b>${d.dodged}</b></span><span>STREAK <b>${d.streak}</b></span><span>BEST <b>${d.best}</b></span>`);
  setHudMarkup($("#questTracker"),
    `<p>${combat?'ARENA · ':''}${NAMES[state.champ].toUpperCase()} · LEVEL ${state.level}</p><div class="drill-metrics"><span><b>${d.dodged}</b><small>DODGED</small></span><span><b>${d.hits}</b><small>HITS</small></span><span><b>${d.streak}</b><small>STREAK</small></span></div><div class="last-cast">${esc(d.last)}</div><small class="muted">${esc(combat?moveLabel(features?.profile.settings)+" a caster to attack · S to stop":KITS[state.champ]?.text || "Footwork drill")}</small><p class="mobility-status">${state.champ === 10 ? `Q ${state.mobility.qStacks}/2 · ${state.mobility.qWindow.toFixed(1)}s<br>Wind Wall blocked: ${state.mobility.blocked}` : state.mobility.remaining ? `${state.mobility.remaining} recasts · ${state.mobility.window.toFixed(1)}s` : state.champ === 8 ? (state.mobility.cougar ? "COUGAR FORM" : "HUMAN FORM") : ""}</p><div class="target-locks">${state.champ === 10 ? state.mobility.targetLocks.map((t, i) => `<span class="${t > 0 ? "locked" : ""}" title="E target ${i + 1}">${i + 1}: ${t > 0 ? t.toFixed(1) : "✓"}</span>`).join("") : ""}</div>`);
  $("#level").textContent = state.level;
  $$("#abilities [data-slot]").forEach((b) => {
    const i = +b.dataset.slot,
      m = state.mobility;
    let remaining = state.cooldowns[i];
    let learned =
      i >= 4 || ((KITS[state.champ]?.slots.includes(i)||combat&&arenaSlots(state.champ).includes(i)) && state.ranks[i] > 0);
    if (state.champ === 8 && i === 1 && !m.cougar) learned = false;
    const recast =
      (((state.champ === 6 && i === 0) ||
        (state.champ === 7 && i === 3) ||
        (state.champ === 2 && i === 2)) &&
        m.remaining > 0 &&
        m.window > 0) ||
      (state.champ === 9 && i === 2 && m.sylasRecast && m.window > 0);
    if (recast) remaining = m.recast;
    if(state.champ===1&&i===0&&m.viCharging)remaining=0;
    const c = b.querySelector(".cooldown");
    c.hidden = learned && remaining < 0.05 && !(state.champ===1&&i===0&&m.viCharging);
    c.textContent = state.champ===1&&i===0&&m.viCharging ? Math.round(m.viChargeFraction*100)+"%" : !learned
      ? i === 3 && state.level < 6
        ? "LV6"
        : "—"
      : remaining >= 10
        ? Math.ceil(remaining)
        : remaining.toFixed(1);
    b.disabled = !learned || remaining > 0.05 || !!state.mobility.control?.blockedSlots?.[i];
    b.classList.toggle("recast", !!recast);
    const r = b.querySelector(".spell-rank");
    if (r) r.textContent = state.ranks[i] ? "•".repeat(state.ranks[i]) : "";
  });
  if (state.message) $("#notification").textContent = state.message;
  document.body.classList.toggle(
    "low-health",
    (combat?combat.hp===1:d.hits > 0 && d.hits === d.hitLimit) && state.mode === "play",
  );
  const now = performance.now();
  if (now-lastMapDraw >= 1000/30) { drawMap(); lastMapDraw=now; }
}
window.arcaneState = (raw) => {
  try {
    const previousMode=state?.mode;
    state = JSON.parse(raw);diagnostics.state(state);
    bootScreen.readiness(state.trainingReady&&(state.mode!=='play'||!saved.sound||originalAudio.hasClips(soundClips())));
    if(queuedStart&&state.mode==='menu'){queuedStart=false;startPending=false;send('start');}
    if(state.mode==='play'&&(!state.trainingReady||saved.sound&&!originalAudio.hasClips(soundClips()))){sessionWaitAt ||= performance.now();sessionLoading.hidden=performance.now()-sessionWaitAt<250;}
    else{sessionWaitAt=0;sessionLoading.hidden=true;}
    const loadSelection=[saved.champ,features?.selection().run_mode,features?.selection().tier].join(':');
    if(state.trainingReady){assetWaitStarted=0;assetWaitReported=false;}
    else {
      if(!assetWaitStarted||loadSelection!==assetWaitSelection){assetWaitStarted=performance.now();assetWaitSelection=loadSelection;assetWaitReported=false;}
      if(!assetWaitReported&&performance.now()-Math.max(assetWaitStarted,lastAssetProgress)>90000){assetWaitReported=true;bootScreen.fail('Training assets could not finish loading','Check your connection, then retry. Your saved progress is kept.');}
    }
    prepareUpcomingAudio();
    document.body.dataset.mode = state.mode;
    $("#startBtn").title=state.trainingReady?"":"Start now to prioritize your selected encounter";
    if (state.mode === "menu") $("#startBtn").disabled = startPending || queuedStart;
    if (state.modelReady && !ready) {
      ready = true;
      bootScreen.finish();
      renderMenu();
    }
    $("#menu").hidden = state.mode !== "menu";
    $("#hud").hidden = state.mode === "menu";
    document.body.classList.toggle("playing", state.mode !== "menu");
    const previewLoading=!state.modelReady||state.champ!==saved.champ;
    $("#modelStatus").hidden=!previewLoading;
    $("#modelStatus").textContent = `Loading ${NAMES[saved.champ]}…`;
    if (lastMode !== state.mode) {
      if (state.mode === "play") {
        if (["menu", "win", "dead", ""].includes(lastMode)) {
          recorded = false;$("#notification").textContent="";
          prepareHUD();
        }
        if (["pause", "settings"].includes(modalType)) closeModal();
      }
      if (state.mode === "paused" && !modalType && !vfxReview) showPause();
      if (["win", "dead"].includes(state.mode) && state.drill) {
        if (!recorded && !state.drill.visualReview && !state.drill.combat) {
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
    if (state.drill && state.mode !== 'menu') updateHUD();
    features?.onState(state);
    vfxReview?.state({...state,arena:saved.arena});
    originalAudio.setVolume(features?.profile.settings||{});
    if(previousMode==="play" && (state.mode!=="play" || state.resume>0)) originalAudio.stopAll();
    if(saved.sound) for(const event of state.events||[])originalAudio.event(event);

  } catch (error) {
    console.error("Trainer UI:", error);
  }
};
const mapImage = new Image();
function mapSource() {
  mapImage.src = [
    "assets/rift/minimap.png",
    "assets/maps/howling-abyss/minimap.png",
    "assets/maps/butchers-bridge/minimap.png",
  ][saved.arena];
}
mapSource();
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
  ctx.rect(((state.camera[0]+75)/148)*180-12,(1-(state.camera[1]+75)/148)*180-8,24,16);
  ctx.stroke();
  ctx.fillStyle='#e15e62';for(const p of state.drill?.casters||[]){ctx.beginPath();ctx.arc((p[0]+75)/148*180,(1-(p[1]+75)/148)*180,2,0,Math.PI*2);ctx.fill();}
  ctx.fillStyle = "#fff4b6";
  ctx.beginPath();
  ctx.arc(x, y, 3, 0, Math.PI * 2);
  ctx.fill();
  if(state.drill?.objective&&!['practice','infinite','arena'].includes(state.drill.runMode)){const p=state.drill.objective;ctx.strokeStyle="#f9c758";ctx.lineWidth=2;ctx.beginPath();ctx.arc((p[0]+75)/148*180,(1-(p[1]+75)/148)*180,5,0,Math.PI*2);ctx.stroke();}
}
function modal(type, title, body) {
  resetInput();
  modalType = type;
  const section=({result:"records",records:"records",achievements:"achievements",catalogue:"champions",settings:"settings"})[type]||"home";
  document.querySelectorAll(".home-rail button").forEach(b=>b.classList.toggle("active",b.dataset.shell===section));
  const scrollable = !["result", "achievements"].includes(type);
  $("#modalCard").className = `dialog-${type}${scrollable ? " scroll-dialog" : ""}`;
  const content = `<h2 id="modalTitle">${title}</h2>${body}`;
  $("#modalCard").innerHTML =
    `<button class="close-modal" data-action="close" aria-label="Close dialog">×</button>${scrollable ? `<div class="dialog-scroll" tabindex="0" aria-label="Dialog content">${content}</div>` : content}`;
  $("#modalCard").insertAdjacentHTML("beforeend",frameMarkup);
  $("#modal").hidden = false;
  $("#modalCard button")?.focus();
}
function closeModal() {
  modalType = "";
  document.querySelectorAll(".home-rail button").forEach(b=>b.classList.toggle("active",b.dataset.shell==="home"));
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
function showResult(result=state) {
  if(result.drill?.combat){modal('result','ARENA COMPLETE',arenaResult(result,NAMES[result.champ]));return;}
  const d=result.drill,won=result.mode==='win',practice=d.runMode==='practice',infinite=d.runMode==='infinite',rate=d.hits+d.dodged?accuracy(d):0;
  modal('result',infinite?'RUN COMPLETE':won?'STAGE COMPLETE':'STAGE NOT PASSED',
    '<p class="result-subtitle">'+NAMES[state.champ]+' <i>•</i> '+esc(TIERS[d.tier]||d.tierName)+' <i>•</i> '+esc(PATTERNS[d.pattern].name)+(infinite?' Infinite':practice?' Practice':' Footwork')+'</p>'+
    '<div class="result-reason '+(won?'passed':'')+'"><span aria-hidden="true">'+(won?'◇':'⚠')+'</span>'+esc(d.reason||(won?'Training complete':'Dodge goal not reached'))+'</div>'+
    '<div class="result-metrics">'+["<svg viewBox=\"0 0 32 32\" aria-hidden=\"true\"><path d=\"m17 3 8 3-5 12 7 5-3 5H8l-2-4 10-8Z M7 24h16 M11 8l-5 2 M9 14l-5 3\"/></svg>","<svg viewBox=\"0 0 32 32\" aria-hidden=\"true\"><path d=\"M18 2c3 8-5 10-2 15 2-1 4-4 4-7 7 5 9 11 5 16-5 7-17 4-18-3-1-6 3-9 5-12-1 7 1 9 3 8-5-7 0-10 3-17Z\"/></svg>","<svg viewBox=\"0 0 32 32\" aria-hidden=\"true\"><path d=\"m5 3 10 10-3 3L3 6Z M19 16l10 10-3 3-10-10 M29 3 19 13l-3-3L26 1Z M13 19 3 29l-2-3 10-10 M8 19l5 5 M18 13l6 5\"/></svg>"].map((icon,i)=>[icon,[rate+'%',d.best,d.hits][i],['Dodge rate','Best streak','Hits taken'][i]]).map(([icon,value,label])=>'<div><span class="metric-symbol" aria-hidden="true">'+icon+'</span><b>'+value+'</b><small>'+label+'</small></div>').join('')+'</div>'+
    '<div class="result-tip"><span aria-hidden="true"><svg viewBox="0 0 32 32" aria-hidden="true"><path d="M11 23h10 M12 27h8 M13 30h6 M11 20C1 8 9 2 16 2s15 6 5 18v3H11Z"/></svg></span>'+(won?'Keep your clicks controlled as the pressure rises.':'Try shorter sidesteps against straight skillshots.')+'</div>'+
    '<div class="dialog-actions">'+resultActionMarkup(d,won,result!==state||d.visualReview)+'<button data-action="menu">CHANGE DRILL</button></div>'+
    '<div class="result-earned">'+resultRankMarkup(d,won,features.profile.rank)+'</div>'+
    '<div class="result-extra"><span>'+time(d.encounterTime)+' · '+d.score.toLocaleString()+' score'+(infinite?' · Wave '+d.wave:practice?' · Practice':' · '+d.completedLocations+'/3 locations cleared')+'</span></div>');
}
function showSettings() {
  if (state?.mode === "play") send("pause");
  modal(
    "settings",
    "TRAINING OPTIONS",
    `${features?.controlsHtml()||""}<label class="setting"><span>Graphics<small>Lower anti-aliasing for faster response.</small></span><select id="quality"><option value="1" ${saved.quality ? "selected" : ""}>High</option><option value="0" ${!saved.quality ? "selected" : ""}>Performance</option></select></label><label class="setting"><span>Sound cues</span><input id="sound" type="checkbox" ${saved.sound ? "checked" : ""}></label><p class="dialog-intro"><span data-control-help>${features?.controlHelp()||""}</span></p>${features?.settingsHtml()||""}<div class="dialog-actions"><button class="primary" data-action="close">DONE</button></div>`,
  );
}
function showRecords() {
  if(features){features.records();return;}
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
    '<p class="dialog-intro">Choose your champion, drill and difficulty. Enemy champions cast toward your position. Only Newbie displays red direction guides. Standard, Expert and Master use original cast animation and sound. Incoming spells commit their aim before launch. Explore the navigable map. Follow the minimap marker during challenges.</p><div class="setting"><span>Move / steer</span><b>'+moveLabel(features?.profile.settings)+' / hold to steer</b></div><div class="setting"><span>Stop / Flash</span><b>S / '+keyLabel(features?.profile.settings.flashKey||'KeyF')+'</b></div><div class="setting"><span>Pause / zoom</span><b>Esc / mouse wheel</b></div><p class="dialog-intro">The stage ends if hits exceed its allowance. Only qualified threatening shots count as dodges. Flash has a 300-second cooldown and does not grant invulnerability. In ARAM Arena, '+moveLabel(features?.profile.settings).toLowerCase()+' a caster to autoattack. Defeating a caster restores one health. There are no item purchases.</p><div class="dialog-actions"><button class="primary" data-action="close">START PRACTICING</button></div>',
  );
}
function action(a) {
  if (a === "resume") {
    closeModal();
    if (state?.mode === "paused") send("resume");
  } else if (a === "next-tier") {
    if(!features.advanceTier(state))return;
    closeModal();
    send("start");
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
// The selected game mode owns the arena; no independent map selector.
$("#arena").disabled = true;
$("#championLevel").onchange = (e) => {
  saved.championLevel = +e.target.value;
  renderMenu();
};
$("#progression").onchange = (e) => {
  saved.progression = e.target.checked;
  save();
};
$("#duration").onchange = (e) => {
  saved.duration = +e.target.value;
  renderMenu();
};
$("#startBtn").onclick = async () => {
  if(startPending)return;
  startPending=true;const button=$("#startBtn"),label=button.innerHTML;
  button.disabled=true;button.setAttribute('aria-busy','true');button.textContent='PREPARING SOUND…';
  try{if(saved.sound)void originalAudio.prime().catch(()=>{});await assetInstall;if(saved.sound)await originalAudio.unlock((loaded,total)=>{button.textContent=`PREPARING SOUND ${loaded}/${total}`;},soundClips());closeModal();if(state){send('start');startPending=false;}else{queuedStart=true;button.textContent='PREPARING ENGINE…';}}
  catch(error){
    modal("audio","SOUND COULD NOT LOAD",'<p>'+esc(error.message)+'</p><div class="dialog-actions"><button data-action="close">RETRY FROM MENU</button><button id="startMuted">START WITHOUT SOUND</button></div>');
    $('#startMuted').onclick=()=>{saved.sound=false;save();closeModal();send('start');};
  }
  finally{if(!queuedStart){startPending=false;button.removeAttribute('aria-busy');button.innerHTML=label;}button.disabled=startPending||queuedStart;}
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
    '<p class="dialog-intro">An unofficial, noncommercial browser prototype. League of Legends, champion models, animations, fonts, map and spell assets belong to Riot Games. Not affiliated with or endorsed by Riot Games.</p><p class="dialog-intro">Original assets with an adapted training simulation: speeds, hitboxes and cooldowns are not a substitute for the live League client. Twelve player models, with mobility kits for Vi, Caitlyn, Riven, Ahri, Nidalee, Sylas, Ekko and Yasuo. Yasuo Q/E and targeted mobility use enemy champions; no minions are spawned. ARAM Arena adds caster combat, selected offensive spells, Ezreal Q/W/E/R, health recovery and separate mastery rewards. Eleven incoming spell variants, including Ezreal Q, Yasuo Q3, Briar R and Sion R. Briar’s follow-up hunt and Sion’s steering are not simulated. Some script-only dash timings are approximations.</p>',
  );
$("#fullscreenBtn").onclick = () =>
  document.fullscreenElement
    ? document.exitFullscreen()
    : document.documentElement.requestFullscreen().catch(() => {});
$("#modalCard").addEventListener("change", (e) => {
  if (e.target.id === "quality") saved.quality = +e.target.value;
  if (e.target.id === "sound") {saved.sound = e.target.checked;if(!saved.sound)originalAudio.stopAll();else soundRequest='';}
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
  if (e.code === "Escape" || e.code === "KeyP") {
    e.preventDefault();
    if (state?.mode === "play") send("pause");
    else if (state?.mode === "paused") action("resume");
    else if (["dead", "win"].includes(state?.mode)) action("menu");
    else closeModal();
    return;
  }
  if (modalType || state?.mode !== "play") return;
  keys.add(e.code);
  const spellKey = spellSlot(e.code, features.profile.settings);
  if (spellKey >= 0) {
    e.preventDefault();
    send("cast", spellKey);
  }
  if (e.code === "KeyS") {
    moveHeld = false;
    target = null;
    send("stop");
  }

});
document.addEventListener("keyup", (e) => {
  const held=keys.has(e.code);keys.delete(e.code);
  if(held && e.code==='KeyQ' && state?.champ===1 && state?.mode==='play') send('release_charge');
});
window.addEventListener("blur", () => {
  originalAudio.stopAll();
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
    "button,input,select,label,a,#modal,.panel,.hero-card,header,footer,#joystick,.minimap,#touchControls,#vfxReview",
  );
const cursor = (e) => [
  (e.clientX / innerWidth) * 2 - 1,
  1 - (e.clientY / innerHeight) * 2,
];
document.addEventListener("contextmenu", (e) => {
  if (!ui(e) || e.target.closest("#map") && viewButton(features?.profile.settings) === 2) e.preventDefault();
});
document.addEventListener("pointerdown", (e) => {
  if (ui(e) || modalType) return;
  if(e.pointerType==='touch'&&state?.mode==='menu')return;
  aim = cursor(e);
  $("#game").focus();
  if (state?.mode === "play" && (e.button === moveButton(features?.profile.settings) || e.pointerType==='touch')) {
    e.preventDefault();
    moveHeld = true;
    if(e.pointerType==='touch')touchSteer=e.pointerId;
    target = aim;
    lastSteer = performance.now();
    $("#game").setPointerCapture(e.pointerId);
  } else if (state?.mode === "menu" && e.button === viewButton(features?.profile.settings)) {
    menuDrag = { x: e.clientX, y: e.clientY };
    $("#game").setPointerCapture(e.pointerId);
  }
});
document.addEventListener("pointermove", (e) => {
  if(touchSteer!==null&&e.pointerType==='touch'&&e.pointerId!==touchSteer)return;
  if(e.pointerType!=='touch'){
    if(moveHeld && !buttonHeld(e,moveButton(features?.profile.settings)))moveHeld=false;
    if(menuDrag && !buttonHeld(e,viewButton(features?.profile.settings)))menuDrag=null;
  }
  if (!ui(e) || moveHeld) aim = cursor(e);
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
  if (e.button === moveButton(features?.profile.settings) || e.pointerId===touchSteer) {moveHeld = false;touchSteer=null;}
  menuDrag = null;
  if ($("#game").hasPointerCapture(e.pointerId))
    $("#game").releasePointerCapture(e.pointerId);
});
document.addEventListener("pointercancel", resetInput);
$("#game").addEventListener("lostpointercapture",()=>{moveHeld=false;touchSteer=null;menuDrag=null;});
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
async function showAudioLibrary(){try{await originalAudio.unlock();const families=['jinx-w','caitlyn-q','jayce-q','jinx-r','lux-q','morgana-q','ashe-r','ezreal-q'];modal('audio-test','ORIGINAL SPELL AUDIO','<p>Cast, travel and impact cues from the pinned client. Briar R and Sion R use the original warning cues during their dodge threats.</p>'+families.map(n=>'<div class="record"><b>'+n.toUpperCase().replace('-',' ')+'</b>'+['cast','travel','impact'].map(p=>'<button data-sound="'+n+'-'+p+'">'+p+'</button>').join('')+'</div>').join('')+'<button data-sound="sion-r-warning">SION R WARNING</button><button data-sound="briar-r-warning">BRIAR R WARNING</button>');document.querySelectorAll('[data-sound]').forEach(b=>b.onclick=()=>{originalAudio.stopAll();originalAudio.play(b.dataset.sound);});}catch(e){modal('audio','AUDIO UNAVAILABLE','<p>'+esc(e.message)+'</p>');}}
features=mountTrainer({controlsChanged(){resetInput();if(state && state.mode!=="menu")prepareHUD();},saved,names:NAMES,portrait:i=>champions[NAMES[i]]?"assets/"+champions[NAMES[i]].portrait:"assets/champion-Yasuo.png",kits:KITS,send,renderMenu,modal,closeModal,mapSource,getState:()=>state,records:showRecords,settings:showSettings,audioTest:showAudioLibrary,diagnostics:()=>{const d=diagnostics.snapshot();modal("diagnostics","LOCAL PERFORMANCE",'<pre id="performanceReport">'+esc(JSON.stringify({...d,inputEvents:d.inputEvents.length},null,2))+'</pre><p>Visible-page render timings, including effects. Not a live League parity benchmark.</p>');}});
const touchBar=document.createElement('div');touchBar.id='touchControls';touchBar.innerHTML='<span>Tap / drag to move · spells aim toward your last touch</span><button type="button">STOP</button>';document.querySelector('#hud').append(touchBar);
touchBar.querySelector('button').onclick=()=>{moveHeld=false;touchSteer=null;target=null;send('stop');};
async function boot() {
  window.addEventListener('asset-progress',e=>{lastAssetProgress=performance.now();bootScreen.assets(e.detail);});
  window.addEventListener('asset-error',e=>bootScreen.fail('An original asset could not load. Please retry.',e.detail.file));
  setTimeout(()=>{if(!ready)bootScreen.slow();},90000);
  try {
    if (!navigator.gpu)
      throw Error(
        "WebGPU is required. Open in a current Chrome or Edge browser.",
      );
    const packs=assetInstall=installAssetPacks();packs.catch(()=>{}); // Await below after the usable menu has rendered.
    champions = await fetch("assets/champions.json").then((r) => {if(!r.ok)throw Error('Champion index unavailable. Please retry.');return r.json();});
    renderMenu();
    $('#menu').hidden=false;
    bootScreen.showMenu();
    const manifest=await packs;
    const expanded=await bootScreen.download(manifest.engine?.file||'pkg/arcane_survivors_bg.wasm.gz',manifest.engine?.bytes);
    bootScreen.phase('Preparing the Rift','Original champions, terrain and spell effects');
    const { default: init } = await import("./pkg/arcane_survivors.js");
    await init({ module_or_path: expanded });
    bootScreen.engineReady();
    send("select");
  } catch (e) {
    console.error(e);
    bootScreen.fail(e.message);
  }
}
boot();

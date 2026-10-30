# Arcane Survivors checkpoint — 2026-10-30

## Latest direction: Rift Reflex dodge trainer
The user replaced the MMORPG/survivor goal with a League dodge simulator after reporting poor movement. The current entry point is dist/trainer.js. Six selectable champions, three drill patterns, three difficulties,60/90/180-second sessions; four incoming original champion skillshots; cast warnings; five-hit limit; dodge/streak/score results and separate browser-local records. No waves, automatic attacks or shop in this mode. F is a15-second practice Flash without invulnerability.

Movement fixes: right-click targets on pointerdown, continuous held-right steering, fixed arena camera, constant speed, bounded steps, smoothed paths and wall sliding. Run rate follows actual movement. Relative swept collision handles moving players and fast missiles.

New Rust movement/collision tests(6), trainer save validation/round-trip, legacy save regression and final release compilation passed. Asset audit:615 files/~250.3MiB,419 effect recipes, all dependencies present. Browser: standing still reached five-hit failure; retry reset counters; held right-click moved the model without orbiting; a warm-up registered10 dodges,3 hits and a4-dodge streak. See ../Arcane-Delivery.txt for final publication and additional QA.

The sections below are historical; the dodge request supersedes their gameplay direction. Original assets and old saves remain available.

Final browser checks: Vi Crossfire started; F incremented Flash uses and showed15-second cooldown; pause held timer and cooldown constant; resume continued the same round; Crossfire registered a dodge and a hit with original caster models and visible ground warning. Final browser ERROR log query was empty. Screenshots07-Dodge-Trainer-Menu.jpg and08-Dodge-Trainer-Gameplay.jpg are actual gameplay/UI. Full-duration success and mobile remain unverified.

## Current requested direction
Original League champions, attacks and spell visuals with a WoW-style open-world/MMORPG feel; original League font/shop/HUD matching the user-supplied screenshot. User explicitly requested Summoner’s Rift and authorized installed League assets. WoW folder D:\World of Warcraft 3.3.5a (no install) exists and is authorized as reference; no WoW assets were copied or installation modified. Jawabli/Viva remain untouched.

## Implemented in this revision
- Original complete Map11/SRX terrain:16 GLBs,137 shared original texture files, navigation grid295x296, floor heights matched to original triangles, painted minimap. Restored missing brush/puddle/decal texture bindings and omitted runtime-only helper geometry that appeared white.
- Eight original animated structure models in32 authoritative map placements: nexus, inhibitors, turrets and fountains. Sources and shader compatibility notes are in assets/rift.
- Six champions with419 selected original BA/QWER emitter recipes; original textures, mesh objects, animation, curves and atlas data. True path-history ribbons replace stacked rectangles. Removed opaque primitive friendly projectiles. Basic attacks use windup/homing; spell projectiles have release timing. AnimationTransitions crossfades at natural clip rates, smooth turning/acceleration, shorter movement speeds and interpolated melee dashes.
- Jinx rocket attack/idle/run added as clips6/7/8; original animated JinxMine objects for three Chompers. Vi passive hit effects; Jayce hammer lightning field; Ekko returning animated device. Full effect shader fidelity remains incomplete (see README).
- Original Beaufort/Spiegel fonts, compact gold/teal League shop with selection/details/search/build filters and actual purchase state, original HUD icons, painted minimap.
- Rift open-world expedition with sanctuary, exploration rewards, return/respawn, repeatable hunts, browser-local champion progression. Right-click+QWER default, optional WASD. Grid pathfinding and terrain height support; map clicks request routes.

## Verification actually performed
- Final release WASM compiled without warnings before packaging; compressed engine~7.8MiB.
- Five Rust damage/item/build tests passed. JS syntax/save tests passed, including new expedition bounds/round-trip/Rift records/invalid-item filtering.
- Static asset audit:613 published files/~250.2MiB, largest7.8MiB (<25MiB per-file and256MiB expanded hosting limits). All runtime effect/map and external GLB dependencies exist.415 unused extraction files (13.7MiB) remain in source-assets/vfx-original outside the published dist; runtime assets are unchanged.
- Browser loaded original map/champions and final structures without ERROR logs. Jinx normal attacks killed enemies and triggered levels2–4; Q changed weapon state, W displayed original textured electricity, E displayed three animated original Chompers. Final sanctuary and painted minimap visible. New shop layout visually checked. Saved expedition kills/gold restored on entering.
- Do not claim exhaustive testing of all six champions, multiplayer, mobile, FPS targets, every path or final full-length boss completion. Previous prototype had a verified full quick-run victory, not a verification of this revision’s entire run.

## Publication
Reuse project_id appgprj_6ae4483b5064819193effd6e4d616a60, URL https://arcane-survivors-em.magicboxdz.chatgpt.site/. Owner-private access reverified (sole owner, no groups). Previous live commit984b91968386f496a204a0eacc9729fabbd9f444. This revision is being packaged/deployed; final deployment IDs are in ../Arcane-Delivery.txt after success.

## Tools / continuation
Task-local Rust: ../../work/rust-tools/{cargo,rustup}; target ../../work/rust-target; setup ../../work/build-arcane.ps1. wasm-bindgen0.2.108 under ../../work/rust-tools. Source helper from Sites plugin owns commit/push/archive. Preserve AssetMetaCheck::Never.

Preview server localhost4173. User actively switches/plays/closes preview tabs; inspect before any reload. CUA browser2. At checkpoint tab7 points at localhost?qa=1 and user is playing; do not interrupt their run. Screenshots04-Rift-Menu.jpg and05-Rift-Gameplay.jpg were saved under ../Arcane-Screenshots. Source agents finished their bounded asset work.

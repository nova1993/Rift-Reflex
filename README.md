# Arcane Survivors

A single-player League browser fan game using Rust, Bevy0.18.1, WebAssembly and WebGPU—the underlying engine used by the inspected Azeroth Survivor reference.

## Play

Published owner-private site: https://arcane-survivors-em.magicboxdz.chatgpt.site/
Local preview: `node serve.mjs`, then http://127.0.0.1:4173/.

Default controls: right-click or arrows to move, QWER to cast, D to heal, F to flash, B for shop, Esc to pause. Drag to orbit/tilt; wheel to zoom; Home resets the camera. Clicking the Rift minimap finds a walking route. Optional WASD mode uses1–4 for champion spells. Basic attacks happen automatically; automatic champion spells remain off by default.

Choose Jinx, Vi, Ekko, Caitlyn, Jayce or Viktor and an AP/AD/lethality/tank build. Jinx Q changes weapons, Vi W is passive, and Jayce R switches forms from level1. Other ultimates unlock at level6.

Summoner’s Rift offers an open-world expedition: blue sanctuary, exploration rewards, repeatable hunts, return/respawn, and saved champion level/XP/gold/items/upgrades. Resuming an expedition starts at the sanctuary; it does not restore an interrupted combat frame. Settings, records and champion progress are browser-local and included in Settings backup/export. Timed1-minute and3-minute survivor runs remain available, alongside five custom Arcane-inspired arenas.

## Original assets

The installed League client supplied the original Map11 terrain, navigation, structures, champion/enemy rigs and animations, textures, spell emitter definitions/meshes, Beaufort and Spiegel fonts. Summoner’s Rift is split into16 chunks;32 exact structure placements use eight original animated building models. The painted minimap is a top-down projection of the original map geometry/textures.

The effect renderer reads original colors, lifetime/scale curves, blend modes, atlas frames and geometry; it includes travel-facing sprites, particle trails/ribbons, original animated spell objects, homing basic attacks and attack windups. Jinx has separate original minigun/rocket attack/idle/run clips and animated Chomper objects. Data Dragon supplies original icons and portraits. Provenance accompanies the assets.

## Scope and limits

This is a fan prototype with a WoW-style exploration feel, not a multiplayer MMORPG or the full League roster. The five Arcane arenas remain custom approximations. Combat/items are adapted to survivor balance; Zhonya supplies stats without an active stasis. Some original material features (palette lookup, erosion, distortion, advanced attachment behavior) still differ from the League renderer, so the effects are not pixel-identical. Map textures are static; original water/vegetation vertex-deformation shaders are not fully reproduced. First loading includes substantial original map assets. Desktop WebGPU was tested; mobile performance and every champion spell were not exhaustively verified.

## Build

Requires Rust with wasm32-unknown-unknown, Node.js and wasm-bindgen-cli0.2.108. Run `build.ps1`. The source helper publishes the tracked `dist/` directory declared in `.openai/hosting.json`. Preserve AssetMetaCheck::Never: the host serves an HTML fallback for absent optional .meta files.

Checks: `node tests/save.test.mjs`; five pure Rust rules tests in src/rules.rs; release WASM compilation; static asset size/reference audit; browser visual checks. Real screenshots are in ../Arcane-Screenshots; ../Arcane-References contains earlier concept images, not gameplay.

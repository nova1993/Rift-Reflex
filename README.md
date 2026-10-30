# Arcane Survivors

A playable, noncommercial League / Arcane survivor fan game for desktop browsers.

## Play

Use a recent Chrome or Edge with WebGPU enabled. The published site is owner-private. For a local copy, run `node serve.mjs`, then open http://127.0.0.1:4173. Opening index.html directly is not supported.

- WASD / arrows: move. Basic attacks are automatic.
- 1–4: manually cast the champion's Q/W/E/R. Aim skillshots with the cursor.
- C: Heal. F or Space: Flash. B: shop. Esc: pause.
- Drag the mouse: rotate and tilt the camera. Wheel: zoom. Home: reset camera.
- Settings also offers League controls: right-click to move, QWER abilities, D/F summoners. Dragging still rotates the camera.
- Automatic champion spells are optional and off by default. Vi's W is passive. Jayce can switch hammer/cannon at level 1; other ultimates unlock at level 6.

Choose Jinx, Vi, Ekko, Caitlyn, Jayce, or Viktor; choose Piltover, The Lanes, Shimmer Refinery, Firelight Sanctuary, or Hexgates. Choose an AP, AD, lethality, or tank start. Collect XP crystals, choose upgrades, purchase items, and defeat the district boss. Bosses arrive at 1:00 in quick runs or 3:00 in standard runs.

## Implementation

Rust / Bevy 0.18.1, WebAssembly and WebGPU. This is the same underlying engine as the inspected reference, not a copy of its game client. The game simulation runs in Rust; the menu, shop, settings and League-style HUD use HTML/CSS/JavaScript.

Original champion rigs and animations, enemy models, spell-effect textures and Bridge of Progress surface art were converted from the user's authorized installed League client. Riot Data Dragon supplies portraits and spell/item icons. Arena geometry, controls, survival rules, and balance are custom. Asset provenance and conversion-tool licenses are beside the assets.

This first playable edition is not the full League roster or a recreation of the whole Arcane world. Enemy models serve as thematic proxies; the locations are custom arenas, not extracted Arcane maps. Item stats and effects are explicitly adapted in their tooltips. Zhonya's currently supplies stats, without an active stasis. No multiplayer or mid-run save/resume is implemented. Settings and completed records persist in browser storage; export backups from Settings.

## Build

Requires Rust with `wasm32-unknown-unknown`, Node.js, and wasm-bindgen-cli exactly 0.2.108.

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.108 --locked
./build.ps1
node serve.mjs
```

The build compresses the engine to `dist/pkg/arcane_survivors_bg.wasm.gz`. The browser decompresses it before WASM initialization. The uncompressed WASM is excluded from deployment.

Source: `src/main.rs` (simulation/bridge), `combat.rs`, `rules.rs`, `models.rs`, `vfx.rs`, `environment.rs`, `art.rs`. UI: `dist/app.js`, `style.css`, `save.mjs`.

League of Legends, Arcane, and original Riot assets belong to Riot Games. This fan prototype is not affiliated with or endorsed by Riot Games.

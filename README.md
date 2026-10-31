# Rift Reflex — League Dodge Trainer

Browser trainer built from the existing Arcane Survivors project. Entry point: `dist/trainer.js`. The older expedition code and saves remain separate.

Play: https://arcane-survivors-em.magicboxdz.chatgpt.site/

## Play

Right-click moves; hold to steer. S stops. Aim Q/W/E/R with the cursor. D activates Ghost (240-second cooldown); F Flashes (300 seconds). Esc pauses. Wheel zooms; Space resets zoom. The drill camera is fixed; menu preview rotation uses left drag.

Six mobility kits are playable using original rigs and animations:

- Yasuo: Q stacks on minion hits, third-Q tornado, E through fresh minions with per-target lockouts, W blocks missiles. EQ has a circular hit check.
- Riven: three Q casts and E dash.
- Sylas: E1 dash, aimed E2 chain requiring a minion hit, W requiring a nearby target.
- Ekko: E dash and targeted blink, R rewinds to the position four seconds ago.
- Ahri: three Spirit Rush casts; R unlocks at level 6.
- Nidalee: cougar W Pounce and R form change.

Jinx, Vi, Caitlyn, Jayce and Viktor remain footwork-only choices. Offensive slots not implemented in this drill are disabled. This is not the full League roster or a full combat simulator.

Select a starting champion level 1–18; skill ranks follow level gates, and optional progression adds a level per stage. Cooldowns use the installed 16.21 data where available. Script-only timings and some mobility distances are approximations; Yasuo Q currently uses its 4-second base cooldown without attack-speed scaling.

## Difficulty and arenas

- Newbie: red direction guides, more space between casts.
- Standard: no guides; read cast animations and original cast audio.
- Expert: no guides, predictive aiming and increasing crossfire.
- Master: no guides, maximum pressure and fake casts that cancel before launching.

Stages advance every ten seconds, increasing cast frequency without artificially accelerating original missiles. Five hits end the round. Precision uses Jinx W; Mixed and Crossfire use Jinx W/R, Caitlyn Q and Jayce Q. Wind Wall blocks count separately from dodges.

Arenas: original Summoner’s Rift, original Howling Abyss, and a custom Magma Bridge built from Butcher’s Bridge with an original League lava texture. The magma variant is not an official League map. Only the selected terrain is loaded.

## Assets and limits

Original client files remain untouched. Converted copies contain original maps, textures, champion rigs, animation clips, spell meshes, cast audio and Beaufort/Spiegel fonts. Provenance is retained with the asset packs. GLB transport uses lossless gzip and Rift map textures use full-resolution lossless WebP.

Spell visuals use original meshes, animated rigs, texture atlases and emitter recipes. The particle material handles distinct additive/alpha blends, scrolling multiply masks, palette replacement and erosion. Riven Q/E, Ahri R, Nidalee W, Sylas E/W, Ekko E/R, Yasuo Q/W/E and Flash/Ghost are connected to their cast phases; the four incoming skillshots use expanded original emitter sets. Mesh RGB no longer cancels out the authored particle colour; mesh alpha remains active.

These visuals are not a 100% match to the League client. Palette packing/defaults, lookup-coordinate enums, some emission behavior and erosion remain adapter approximations. Scene distortion and effects requiring the owner's current skinned pose are not implemented. Four incoming skillshots and six mobility kits are implemented; the larger extracted mobility catalog is not a playable roster. Single-player only. Desktop WebGPU required; mobile gameplay is unvalidated. Browser-local records can be lost when site data is cleared. Source evidence and conversion provenance are retained in `docs/vfx-source`.

## Build and validation

Rust / Bevy 0.18.1, wasm-bindgen 0.2.108. Use `build.ps1` with Rust and wasm32-unknown-unknown installed. Package engine with `node pack-engine.mjs`; remaining raw GLBs with `node pack-assets.mjs`. Preview: `node serve.mjs`.

Checks: native `src/dodge_rules.rs` and `src/training_rules.rs` tests, `node tests/trainer-save.test.mjs`, `node tests/assets.test.mjs`, release WASM build, and browser smoke checks. Preserve `AssetMetaCheck::Never` for the host's HTML fallback. Static hosting has a 256 MiB expanded archive limit and a 25 MiB per-file limit.

# Arcane Survivors — current checkpoint, 2026-10-30

## Authorized scope
Build a playable 3D League/Arcane survivor browser game inspired by wow.aethus.pl, using its underlying engine. Original champion identities, matching spells, League-style menu/HUD, AP/AD/lethality/tank builds. User authorized copying required assets from their installed League client. Do not modify League installation or unrelated Jawabli/Viva projects.

## Current implementation
Playable Rust Bevy 0.18.1 / WebGPU WASM game. Six champions, five custom arenas, 16 items, upgrades, XP/gold, bosses, victory/death/retry, local settings and run records, validated backup import/export. Original animated champion/enemy GLBs and VFX textures; actual Bridge of Progress environment surface textures. Engine download about 7.4 MB compressed; models about 37 MB total. Static deployment uses dist/.

## Latest feedback handled
User reported inverted/limited mouse, poor particles/environment, missing melee/cast animation, and unwanted automatic spells.
- Camera now supports both yaw and pitch on mouse drag, reverses the previous horizontal direction, zooms with wheel, resets with Home, and offers independent inversion settings. Foreground buildings are hidden when they obscure the player.
- Champion abilities now default to manual; automatic basic attacks remain. Optional automatic spells have range checks. Skillshots aim toward the cursor. Existing browser records are preserved by a one-time control-default migration.
- Cast and melee clips now interrupt locomotion, replay on each attack, use clip-duration timing, and face attacks. Ekko uses melee range. Jayce starts in hammer form with R available at level 1.
- Replaced plain effect rings/dots with original textured additive glows, impacts, lightning, smoke flipbooks, missile trails and ground spell decals. Bounded particle count and shared material cache.
- Rebuilt custom district geometry with painted stone/wood materials, facades, balconies, gutters, elevated walkways, lamps, cables, pipes, machinery, vats, hextech pylons, and a tree sanctuary.

## Verification completed
- Release WASM compilation succeeded repeatedly, including new controls, VFX and environment.
- Five Rust combat/item-rule tests passed: damage penetration, magic vs lethality, Deathcap order, purchase restrictions, build differentiation.
- JavaScript syntax and save schema bounds/round-trip checked (update expectation for manual default when rerunning the scratch save test).
- Original site was entered and played to level 3; inspected its ten settings categories. Underlying Bevy/WebGPU verified from its loader/upstream.
- A full original local Jinx quick run reached victory at 1:19, 91 kills, level 6. Verified upgrade pause/choice, armor and gold changes, one-boot limit, lifesteal healing, ultimate unlock, boss spawn/end. This was before the latest cosmetic/control pass; ending logic remains the same.
- All six champion models visually loaded. Latest build visibly showed mouse orbit plus tilt, AUTO OFF, Jayce melee swing/Lightning Field and available form switch, Viktor manual gravity field/ray, and rebuilt Zaun/Hexgates materials. No console errors in the revised QA tab at that point.
- Do not claim every ability, browser, mobile device or full-length boss run was exhaustively tested.

## Limits
This is a first playable fan prototype, not a finished commercial game or every League champion/location. Districts are authored procedural arenas; original environment map GLB conversion failed due to the installed converter's material parser (Invalid property type224). Do not imply exact Arcane show environments or original League spell systems were ported. Models and textures were copied; effects and combat are custom survivor adaptations. Original concepts in ../Arcane-References are AI mockups; real screenshots are in ../Arcane-Screenshots.

## Hosting / tools
Reuse .openai/hosting.json project_id appgprj_6ae4483b5064819193effd6e4d616a60. Site is owner-private, registered once. Target URL https://arcane-survivors-em.magicboxdz.chatgpt.site. At this checkpoint publication is still pending. Use Sites source helper to push/package exact source and save_version_and_deploy_private. Never recreate site.

Task-local Rust toolchain: ../../work/rust-tools/{cargo,rustup}; CARGO_TARGET_DIR ../../work/rust-target. wasm-bindgen binary under ../../work/rust-tools/wasm-bindgen-0.2.108-x86_64-pc-windows-msvc. ../../work/build-arcane.ps1 configures local environment. Public build.ps1 uses conventional toolchain installation.

Preview server port4173 is running from serve.mjs. The user is actively trying preview tabs; do not reload or end their current run. Use a separately identified QA tab. A browser tab's current state may have changed because the user is playing it; inspect before mutating it.

Live publication correction: the first production check exposed SPA fallback responses for optional Bevy .meta requests. AssetPlugin now disables optional metadata checks because this build ships only final assets. Rebuild/republication and live verification follow.

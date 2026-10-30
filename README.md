# Rift Reflex — League Dodge Trainer

The user redirected the former Arcane Survivors game into a League-style dodge simulator. The entry point is now dist/trainer.js; the earlier survivor implementation and browser saves are retained separately.

Play: https://arcane-survivors-em.magicboxdz.chatgpt.site/

## Controls and drills

Right-click moves immediately. Hold right mouse to steer. S stops; F flashes toward the cursor; Esc pauses. Arrow keys are an optional movement alternative. The camera is fixed during a drill; the wheel zooms and Space resets zoom. Left-drag rotates the menu preview only.

Choose Jinx, Vi, Ekko, Caitlyn, Jayce or Viktor. All use 350 training movement speed. Precision trains Jinx's Zap; Mixed cycles Zap, Caitlyn's Piltover Peacemaker, Jayce's Shock Blast and Jinx's rocket; Crossfire casts two skillshots per wave. Choose warm-up, standard or expert difficulty and 60/90/180-second sessions.

Original champion casters, animations and spell assets accompany locked-direction warnings. Five hits end the round. Dodges earn 100 points plus a streak bonus. Results show score, dodge rate, best streak and hits. Flash has a 15-second practice cooldown and no invulnerability. There are no survivor waves, automatic attacks, item purchases or level-up interruptions in this mode.

Preferences and the latest 40 results use the separate browser key rift-reflex-v1. Prior expedition data is preserved. This remains single-player.

## Movement and collision

Constant-speed steering, bounded final steps, line-of-sight path smoothing and wall sliding replace acceleration drift, staircase routes and snapping through walls. Skillshots use swept relative-motion collision, including player movement between frames. Flash teleports without treating the skipped path as movement through missiles.

## Assets and limits

Original League Map11/SRX terrain, structures, rigs, animations, spell textures/meshes and Beaufort/Spiegel fonts come from the authorized installed client; icons use Data Dragon. Provenance is retained. Unused extraction files remain in source-assets/vfx-original outside the 250 MiB published package.

Training speeds, hitboxes, windups and cooldowns are adapted and are not an exact substitute for the live League client. Four incoming skillshots are implemented. Some original shader features, including palette lookup, erosion and distortion, remain incomplete. First load is substantial; desktop WebGPU is required. Mobile play is not validated.

Ability references: [Jinx](https://www.leagueoflegends.com/en-us/champions/jinx/), [Caitlyn](https://www.leagueoflegends.com/en-us/champions/caitlyn/), [Jayce](https://www.leagueoflegends.com/en-us/champions/jayce/).

## Build and checks

Rust/Bevy 0.18.1 to WebAssembly/WebGPU. Run build.ps1 with Rust wasm32-unknown-unknown and wasm-bindgen 0.2.108 available. Local preview: node serve.mjs. Preserve AssetMetaCheck::Never for the host's HTML fallback.

Checks: release WASM compilation; six collision/movement tests in src/dodge_rules.rs; node tests/trainer-save.test.mjs; legacy save regressions; published size/dependency audit. Browser verification includes right-click and held steering, visible original missiles, successful dodge/streak scoring, five-hit failure and restart. Final publication and additional QA notes are in ../Arcane-Delivery.txt.

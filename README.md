# Rift Reflex

**Local release-profile checkpoint.** The normal menu no longer exposes Test Mode. The public deployment is unchanged.

Private source: https://github.com/nova1993/Rift-Reflex

## Run/build
Run `node serve.mjs` and visit http://127.0.0.1:4173/. Runtime needs WebGPU, with no League installation, credentials, backend or paid API. Desktop mouse/keyboard and touch controls are implemented; physical tablet compatibility and performance still need device testing.

Rebuild with Rust wasm32-unknown-unknown, Node, and wasm-bindgen-cli 0.2.108 using `./build.ps1`. Bevy 0.18.1 and dependencies are pinned in Cargo.lock. CARGO_TARGET_DIR may point to another drive. `node pack-assets.mjs` packages new GLBs losslessly.

Only dist/ is hosted. source-assets/runtime-recipes.json is compiled into WASM. Unsupported enemy batches and unreleased maps are preserved outside the visitor bundle. See tools/extraction/README.md for preserved extraction scripts and reproduction limits.

## Controls/content
Right-click/hold moves; S stops. QWER aim at the cursor. D/Ghost and F/Flash can swap. Y or the minimap camera button toggles lock. Space temporarily follows; release preserves the chosen mode. Left-click minimap pans; edges scroll when unlocked; wheel zooms. Losing focus pauses, with a three-second safe resume.

On touch screens, tap/drag the world to move, then tap a spell to cast toward the last world touch. Hold/release Vi Q to charge. STOP cancels movement. Touch play keeps the camera following the champion. Menu framing adapts to desktop/landscape and scrolling portrait layouts while retaining the live champion and map.

Eleven selectable champions: Yasuo, Riven, Sylas, Ekko, Ahri, Nidalee, Vi, Caitlyn, Jayce, Jinx, Viktor. The first eight have mobility kits; the last three are footwork-only. The 173-portrait catalogue disables 162 unfinished champions. Spell ranks respect levels 1-18, but some script-controlled dash durations/distances remain provisional. Targeted mobility uses enemy champion targets in range; there are no minions.

Incoming spells: Jinx W/R, Caitlyn Q, Jayce cannon Q, Lux Q, Morgana Q, Ashe R, Ezreal Q, Yasuo Q3, Briar R and Sion R. Eight families have original cast/travel/impact audio; Briar and Sion use their original warning audio. Yasuo Q3 audio is not yet integrated. Briar's follow-up hunt and Sion steering are not simulated. Ahri Charm, Xerath, Blitz, Thresh and Vel'Koz remain staged. Maps: original Summoner's Rift and Howling Abyss. Custom Magma Bridge is Coming Soon.

## Progress and saves
Eleven tiers. Each challenge is one continuous Mid → Baron → Dragon run; all three encounters must pass to promote. Challenges start at Beginner and unlock earned tiers. Practice Lab has been removed. Challenges is the only selectable mode; Infinite has been removed from the menu and launch controls. Existing survival records remain readable. Co-op is Coming Soon. Enemy rosters, prediction, repositioning and simultaneous pressure increase with tier. Both pit routes contain ambushes. At 00:00 the exact supplied pit artwork displays a red timer and the director switches immediately to 11× scheduling pressure (+1000%), up to twelve ambushers and eight concurrent approaching threats. Spell speeds and windups remain unchanged; difficulty is not a measured win-probability multiplier. Overtime persists through that pit and resets for the next objective. Only Beginner/Newbie has red guides. Internal visual-review fixtures never promote. Fake casts remain disabled until authentic cancellation is implemented.

Hit allowances are inclusive; only pre-qualified threats earn dodges. Bounded replay stores 30 seconds of position/target/event/hitbox samples at 10Hz, not a deterministic full replay. Local name/avatar/settings and validated import/export/reset are implemented. Legacy testing ranks remain separate; name, avatar, settings, achievements and playtime migrate only when no release profile exists. Local progress is editable, not a trusted leaderboard.

## Original assets and gates
Installed patch 16.21.829.8620; Data Dragon 16.21.1. Installation is read-only. Original meshes, textures, rigs, clips, fonts and particle resources are preserved. The user states they are a League developer and authorize asset use; this is not independently verified. Riot assets remain Riot's property; no endorsement or guaranteed rank improvement is claimed.

This adapter is not an exact League renderer/server recreation. See docs/IMPLEMENTATION_CHECKLIST.md and docs/VERIFICATION.md for shader, phase, motion and release blockers. Do not claim 100% parity.

Checks: node tests/progression.test.mjs; node tests/trainer-save.test.mjs; node tests/assets.test.mjs; rustc --test for src/challenge_rules.rs, src/training_rules.rs and tests/fixed_step.rs; WASM build and browser tests. The cadence harness tests primitives at 30/60/120/144, not full browser/client equivalence.

Runtime approximately 255.51 MiB, against 256 MiB packaging limit; largest file approximately 8.20 MiB. Recheck before adding assets. GitHub pushes do not deploy the public site. See docs/VFX_FIX_2026-10-31.md for the shared projectile-rendering fix and local browser evidence.

Latest route, rank, Wind Wall and ultimate work: docs/ENCOUNTER_UPDATE_2026-10-31.md.

Latest lobby, startup, Infinite mode and Ekko/Ghost effects: docs/LOBBY_INFINITE_2026-10-31.md.

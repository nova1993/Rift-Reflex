# Reflex Diff

**Live:** https://reflexdiff.com/ (Cloudflare Pages; https://rift-reflex.pages.dev/ remains available).

The latest game build is published there. The older `arcane-survivors-em.magicboxdz.chatgpt.site` deployment is separate and unchanged. The normal menu does not expose Test Mode.

Private source: https://github.com/nova1993/Rift-Reflex

## Publish to Cloudflare Pages

The free Pages project `rift-reflex` serves the committed `dist/` directly. No server, paid runtime or Rust build is required on Cloudflare. `wrangler.jsonc` records the output directory. After signing into an account with Pages deployment access, run:

```sh
npx wrangler@4.156.0 pages deploy dist --project-name rift-reflex --branch main
```

On the original Windows workstation, the separate Pages login uses `XDG_CONFIG_HOME=%LOCALAPPDATA%\RiftReflex\cloudflare`; other projects' saved Wrangler credentials were not replaced. Set that environment variable when using this login. No credentials belong in the repository.

This is Direct Upload. GitHub pushes alone do not redeploy; run the command above after changes. Only `dist/` becomes public. The first publication used game commit `4e9051853be15d30bee685b82cb83588b9a9c106` and deployment `0873bef2`.

Saves are browser/origin-local. The public domain has its own profile; localhost progress remains on localhost and is not silently transferred. A WebGPU-capable browser is required.

## Run/build
Run `node serve.mjs` and visit http://127.0.0.1:4173/. Runtime needs WebGPU, with no League installation, credentials, backend or paid API. Desktop mouse/keyboard and touch controls are implemented; physical tablet compatibility and performance still need device testing.

Rebuild with Rust wasm32-unknown-unknown, Node, and wasm-bindgen-cli 0.2.108 using `./build.ps1`. Bevy 0.18.1 and dependencies are pinned in Cargo.lock. CARGO_TARGET_DIR may point to another drive. `node pack-assets.mjs` packages new GLBs losslessly. After changing VFX textures, run `node pack-textures.mjs` and `node tests/asset-transport.test.mjs`. The loader shares content-hashed texture bundles, verifies decoded lengths and falls back to original files if a bundle fails. The menu opens when its champion and map are ready; starting training still waits for all required assets.

Only dist/ is hosted. source-assets/runtime-recipes.json is compiled into WASM. Unsupported enemy batches and unreleased maps are preserved outside the visitor bundle. See tools/extraction/README.md for preserved extraction scripts and reproduction limits.

## Controls/content
Right-click/hold moves; S stops. QWER aim at the cursor. D/Ghost and F/Flash can swap. Y or the minimap camera button toggles lock. Space temporarily follows; release preserves the chosen mode. Left-click minimap pans; edges scroll when unlocked; wheel zooms. Losing focus pauses, with a three-second safe resume.

On touch screens, tap/drag the world to move, then tap a spell to cast toward the last world touch. Hold/release Vi Q to charge. STOP cancels movement. Touch play keeps the camera following the champion. Menu framing adapts to desktop/landscape and scrolling portrait layouts while retaining the live champion and map.

Twelve selectable champions: Ezreal, Yasuo, Riven, Sylas, Ekko, Ahri, Nidalee, Vi, Caitlyn, Jayce, Jinx, Viktor. The first eight have mobility kits; the last three are footwork-only. The catalogue keeps unfinished champions disabled. Spell ranks respect levels 1-18, but some script-controlled dash durations/distances remain provisional. Targeted mobility uses enemy champion targets in range; there are no minions.

Incoming spells: Jinx W/R, Caitlyn Q, Jayce cannon Q, Lux Q, Morgana Q, Ashe R, Ezreal Q, Yasuo Q3, Briar R and Sion R. Eight families have original cast/travel/impact audio; Briar and Sion use their original warning audio. Yasuo Q3 audio is not yet integrated. Briar's follow-up hunt and Sion steering are not simulated. Ahri Charm, Xerath, Blitz, Thresh and Vel'Koz remain staged. Maps: original Summoner's Rift and Howling Abyss. Custom Magma Bridge is Coming Soon.

## Progress and saves
Eleven tiers. Each challenge is one continuous Mid → Baron → Dragon run; all three encounters must pass to promote. Challenges start at Copper and unlock earned tiers. Practice Lab has been removed. Challenges and ARAM Arena are selectable modes; the old Infinite option remains removed. Existing survival records remain readable. Co-op is Coming Soon. Enemy rosters, prediction, repositioning and simultaneous pressure increase with tier. Both pit routes contain ambushes. At 00:00 the exact supplied pit artwork displays a red timer and the director switches immediately to 11× scheduling pressure (+1000%), up to twelve ambushers and eight concurrent approaching threats. Spell speeds and windups remain unchanged; difficulty is not a measured win-probability multiplier. Overtime persists through that pit and resets for the next objective. Only Copper has red guides. Internal visual-review fixtures never promote. Fake casts remain disabled until authentic cancellation is implemented.

Hit allowances are inclusive; only pre-qualified threats earn dodges. Bounded replay stores 30 seconds of position/target/event/hitbox samples at 10Hz, not a deterministic full replay. Name, avatar, settings and progress save automatically in the browser; manual save-file controls are removed from the normal UI. Legacy testing ranks remain separate; name, avatar, settings, achievements and playtime migrate only when no release profile exists. Local progress is editable, not a trusted leaderboard.

## Original assets and gates
Installed patch 16.21.829.8620; Data Dragon 16.21.1. Installation is read-only. Original meshes, textures, rigs, clips, fonts and particle resources are preserved. The user states they are a League developer and authorize asset use; this is not independently verified. Riot assets remain Riot's property; no endorsement or guaranteed rank improvement is claimed.

This adapter is not an exact League renderer/server recreation. See docs/IMPLEMENTATION_CHECKLIST.md and docs/VERIFICATION.md for shader, phase, motion and release blockers. Do not claim 100% parity.

Checks: node tests/progression.test.mjs; node tests/trainer-save.test.mjs; node tests/assets.test.mjs; rustc --test for src/challenge_rules.rs, src/training_rules.rs and tests/fixed_step.rs; WASM build and browser tests. The cadence harness tests primitives at 30/60/120/144, not full browser/client equivalence.

Published directory approximately 290.5 MiB, including original fallback textures; largest file approximately 8.46 MiB, below Cloudflare Pages' 25 MiB per-file limit. This is the deployment size, not one visit's download. Recheck before adding assets. GitHub pushes do not deploy the public site. See docs/VFX_FIX_2026-10-31.md for the shared projectile-rendering fix and local browser evidence.

Latest route, rank, Wind Wall and ultimate work: docs/ENCOUNTER_UPDATE_2026-10-31.md.

Latest lobby, startup, Infinite mode and Ekko/Ghost effects: docs/LOBBY_INFINITE_2026-10-31.md.

Latest mode: [ARAM Arena — combat, Ezreal and mastery rewards](docs/ARAM_ARENA.md).

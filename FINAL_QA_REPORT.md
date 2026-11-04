# Reflex Diff — final optimization and QA

Date: 2026-11-04. Baseline: Git `2855e41`. Final source and evidence accompany this report. This is a measured engineering pass, not a claim that the game is bug-free or that human balance is proven.

## Changes

- Preserved Bevy 0.18.1, Rust/WASM, the animated models, approved interface, authored spell assets, movement and progression requirements.
- The usable menu renders before engine/terrain loading. The live 3D preview still follows; active simulation remains gated by required assets.
- Start can be queued from the early menu; required readiness gates **simulation**, not the user's ability to request a run. An arena-preparation overlay distinguishes loading from active play. The decorative loading video is cancelled when it is no longer visible.
- Repartitioned Rift/Howling Abyss into 97/89 independently loadable regions. Actual camera bounds and player position select required regions; nearby scenery prefetches after current dependencies are ready. Existing geometry, materials, texture dimensions, navigation and active pit variants are preserved by byte-level regression comparisons. Loaded regions are reused across retries.
- Load the selected champion and relevant enemy models/effects instead of every champion. Prefetch ARAM additions ten seconds ahead; wait safely at readiness boundaries. Initial ARAM no longer requests the Rift first.
- Split the original VFX textures into small, champion-owned, lossless bundles. Shared requests are deduplicated; at most eight asset transfers run concurrently. Two attempts use an inactivity timeout instead of repeatedly cancelling healthy slow downloads. Original-file fallback remains available.
- Converted 340 terrain images at unchanged dimensions, preserving alpha, from **156,945,406 to 44,500,592 bytes**. Each candidate passed a 38 dB PSNR floor. The byte-exact originals are retained under `source-assets/texture-originals/`. This reduces transfer size, **not decoded GPU texture memory**. No champion, UI or spell texture was recompressed.
- Converted 44 WAV cues from **9,079,468 to 1,147,386 bytes** using Vorbis quality 6. Original WAVs remain available. Only relevant cues are prepared before Start.
- Stream gzip decompression into WebAssembly `instantiateStreaming`, with an `application/wasm` response supplied to the loader. The HTTP file is deliberately a gzip payload, not raw WASM; its HTTP type is `application/gzip`.
- Content-addressed engine, terrain and audio delivery; immutable headers for hashed assets; update-safe entry files and manifest. Compatibility rewrites preserve old terrain URLs. Added a real 404 page. No service worker was added.
- Reuse model/texture handles and bounded retained effect-material variants across retries.
- Fixed orphaned Ashe volley rays during reset; invalid out-of-range rank results; blocked localStorage access; preservation of unreadable saves before replacement; and sound being enabled after a muted start.
- Restored single-spell inspection after a safety check suppressed wide attacks. Multi-threat walking-route checks now include the wide reference attacks. These checks are conservative sampling, not a mathematical proof of encounter solvability.
- Fixed overtime pressure being only a label: stationary brush ambushes previously could not fire beyond the director's 12.5-unit cap. Overtime now adds Jinx R, Ashe R and Xerath R brush casters using their authored ranges, with actual accelerated cooldowns. Ordinary encounters retain their normal visibility/range rules. A safe escape path can now stop or slide at a wall instead of suppressing every caster near obstacles.

## Reference environment and methodology

Windows; Ryzen 5 PRO 3600 (6 cores / 12 logical processors), approximately 16 GiB RAM; NVIDIA RTX 3050, driver 32.0.16.1692. Chromium 156, hardware WebGPU adapter NVIDIA Ampere. High graphics, sound enabled, Yasuo, fresh Copper profile, DPR 1, fixed **1280×720** for matched measurements. GPU evidence is in the JSON captures; these are not headless/software-renderer FPS results.

The QA server serves the actual production `dist/` files, isolates browser saves, and blocks global-record submissions. A shared server byte budget simulates **10 Mbps**, with **80 ms per-response delay**. It is not a real WAN/TCP/loss simulation. A wall-clock byte budget compensates for Windows timer granularity. Earlier files named `baseline-*` and `fixed-*` used a timer-tick budget and are exploratory only; they must not be presented as accurate 10 Mbps tests.

Menu usability is observed at one-second intervals, so its timestamp is an upper bound with approximately one second of sampling uncertainty. “Controllable” means the real engine reports play mode, positive simulation time, required models/effects ready, and no resume countdown. “Encounter” additionally requires the actual combat phase. Travel is counted separately. Audio preparation is included in Start delay. Frame samples include visible stalls; no slow frame is discarded.

JavaScript/asset decode, shader compilation and GPU uploads overlap in Bevy. This pass records engine first-state, model/readiness, long tasks and first-cast stalls. **Independent per-stage CPU decode / shader compile / GPU upload timings and exact VRAM are NOT TESTED**; no invented breakdown is supplied.

## Loading and frame evidence

Matched cold evidence: `tenmb-baseline.json` versus `final-cold.json`, summarized in `loading-comparison.json`.

| Milestone | Baseline release | Optimized release |
|---|---:|---:|
| Navigation → usable menu | 150.51 s | 1.52 s |
| First engine state | 11.23 s | 11.06 s |
| Navigation → controllable play | 157.96 s | 38.71 s |
| Navigation → actual combat encounter | 159.59 s | 40.58 s |
| First enemy cast | 161.10 s | 42.78 s |
| Transferred through encounter readiness | 193.65 MB | 47.06 MB |
| Completed requests through encounter readiness | 558 | 318 |
| Start click → controllable play | 7.44 s | 36.23 s |

The last row is deliberately not presented as an improvement: the old button was unavailable until 150.51 s; the optimized run was requested at 2.48 s while assets downloaded. Total navigation-to-encounter improves **74.6%**, and initial transfer improves **75.7%**. A visible menu is not counted as playable combat.

**Budget result: menu PASS; eight-second cold encounter FAIL.** The 8.89 MB compressed engine remains the largest blocker, followed by required champion models, nearby scenery and effects. At 10 Mbps the measured 47 MB cannot fit eight seconds. These are single matched trials, not population guarantees. An additional trial (`release-cold.json`) included roughly nine seconds of browser/previous-navigation overhead and reached combat at 48.89 s; it is retained rather than hidden. Earlier `fixed-*` files used the inaccurate tick-budget network model and are exploratory only.

The saved final cold gameplay sample had p50 **13.3 ms**, p95 **13.4 ms**, p99 **26.7 ms**, maximum **360.2 ms**, including **32 frames above 50 ms over 59.3 s**. It does **not** establish stall-free 60 FPS. First-use rendering/upload spikes remain. Baseline long-idle frame figures include background scheduling delays and are not a fair GPU-speed comparison.

Same-session retry was **133.8 ms** to controllable play (`final-warm.json`, second run), with retained assets. The file name does not establish a warm browser cache: this browser redownloaded 66.9 MB across that session. A same-tab reload also redownloaded the engine and scenery; a reliable disk-cache benchmark is **NOT TESTED** in this IAB environment. The automatic reload additionally hit browser audio-gesture restrictions, displayed the bounded sound-retry dialog, and recovered through a real Start click. These failed benchmark attempts are retained.

Next locations were measured separately in `route-second.json` on unshaped localhost: initial Start required 1.637 s of scene readiness, then **zero additional reported asset-readiness waits** across Mid → Baron → Dragon. Location-to-location wall time includes normal walking and combat and is not labelled loading. This does not guarantee zero streaming stalls on a slow connection.

## Implemented configuration inventory

| Tier | Combat seconds | Hit allowance | Dodge goal | Minimum qualified threats |
|---|---:|---:|---:|---:|
| Copper / Chicken emblem | 60 | 7 | 65% | 12 |
| Iron | 65 | 6 | 70% | 14 |
| Bronze | 70 | 6 | 75% | 16 |
| Silver | 80 | 5 | 80% | 20 |
| Gold | 90 | 5 | 84% | 24 |
| Platinum | 100 | 4 | 87% | 28 |
| Emerald | 110 | 4 | 90% | 32 |
| Diamond | 120 | 3 | 93% | 36 |
| Master | 150 | 2 | 96% | 48 |
| Grandmaster | 165 | 1 | 98% | 56 |
| Challenger | 180 | 0 | 100% | 64 |

Ranked Challenges uses the continuous Mid → Baron → Dragon route on Summoner's Rift. ARAM uses Howling Abyss, Easy/Hard, and 1/3/5 starting HP, with nine spell families added over time. Co-op is disabled. Removed Practice Lab and Infinite remain absent from the player menu. Legacy source functions are not evidence of available menu modes.

Playable roster: Jinx, Vi, Ekko, Caitlyn, Jayce, Viktor, Riven, Ahri, Nidalee, Sylas, Yasuo, Ezreal.

Enemy spell fixtures: Jinx W/R, Caitlyn Q, Jayce Q, Lux Q/R, Morgana Q, Ashe R/W, Ezreal Q, Yasuo Q3, Briar R, Sion R, Nidalee Q, Blitzcrank Q, Xerath W/R, Veigar W. Ranked roster unlocks, cast cadence, cooldown recovery, lead and concurrent-pressure caps come from existing `encounter_rules.rs` / `challenge_rules.rs`; graphics settings do not select these rules.

Settings inventory: High/Performance graphics; sound cues; master/effects/voices/music volumes (music explicitly silent); camera sensitivity; edge-scroll speed; held-click interval; HUD/cursor scales; camera lock and follow key bindings; Flash/Ghost swap; camera lock, scroll zoom, fullscreen; menu language. Champion level is fixed by the existing launch configuration, not a new home control.

## Verification status

| Area | Status | Evidence / boundary |
|---|---|---|
| Production compilation | PASS | `docs/qa/final/build.txt`; four existing dead-code warnings |
| Node regression files | PASS | 23/23, `node-tests.txt` |
| Native rule/navigation tests | PASS | 71/71, `native-tests.txt` |
| Fixed-step/swept collision tests | PASS | 11/11, `fixed-step-tests.txt`; matching 30/60/120/144 Hz deterministic simulation |
| All rank requirements, sequential unlock, duplicate/invalid results, final rank, reload | PASS | Actual persistence/rule modules, `startup-regressions.test.mjs` and progression tests; full manual victory at every tier is not implied |
| Normal launch rejects testing-mode rank bypass | PASS | Engine `challenge_rules::allowed` and native tests |
| Both pit paths, distinct caster placement, brush ambushes, map orientation | PASS | Navigation tests against actual navigation data |
| Texture bundle integrity and model manifests | PASS | Original texture bytes reconstructed exactly; model/asset checks |
| Retry, deduplication, cancellation and fallback transport | PASS | `asset-transport.test.mjs` |
| Storage denied/corrupt data | PASS | Lazy storage access; malformed original backed up; valid save round trips retained |
| All 18 spell fixtures / all 11 tier fixtures | PASS | `matrix-b.json`: real casts and short real GPU encounters; two subsequent harness issues were corrected, not engine failures. High tiers ended quickly on hits; this does not establish long-run balance |
| All 12 playable champions | PASS | `configs-release.json`: real normal-menu selection, loaded models, session start and measured movement for every champion; individual spell combos are not exhaustively retested |
| ARAM Easy/Hard × 1/3/5 HP | PASS | Six completed runs in `configs-release.json`; each failure occurred at the configured 1/3/5 hits, returned to menu, and launched the next configuration; no browser errors |
| Twenty identical restart/menu cycles | PASS | Final `cycles-streamed.json`: 20 restarts / 10 menu returns, no browser errors. Every cleanup: 1225 entities, 570 meshes, 371 images, 521 standard materials. Effect-material cache warmed 1138→1415; JS heap fluctuated with GC, 34–88 MB at cleanup. Earlier `cycles-final.json` retained as pre-stream comparison, not a matched champion/arena benchmark |
| Real overtime pressure on both routes | PASS | `pressure-stream.json`: three extra casts in 3.85 s / 4.43 s, without moving to the next objective; no browser errors |
| Continuous normal ranked route / failure result | PASS | `route-release.json`: reached actual combat in Mid, Baron and Dragon; cleared first two, failed at 8/7 hits during Dragon. Result and achievements persisted locally. No injected health/time/rank; this is not a victory or balance claim |
| Continuous route victory and next-tier launch | PASS | Second normal run `route-second.json`: all 3 locations, 60 combat seconds, 78% dodge rate, 5 hits; real victory unlocked Iron. The actual Next Tier button launched Iron with its 6-hit allowance and guides removed. `route-victory.jpg`, `next-tier.jpg` |
| Streamed geometry / original pit openings | PASS | `streaming-assets.test.mjs` compares every active primitive's vertex/index bytes and material identity with the original scene |
| Preview CDN entry/manifest, engine, terrain, legacy terrain URL, missing file | PASS | `preview-delivery.json`: HTTP 200, intended types/cache headers; missing asset HTTP 404; compatibility texture URL still resolves |
| Settings save/reload | PASS | `settings-reload.json`: graphics, mute, all eight ranges, held-click interval, camera/follow bindings and summoner swap retained their edited values after actual reload; D/F labels updated |
| Earned rank after reload / responsive menu | PASS | Iron remained earned after actual reload. `menu-1366.jpg` and `menu-tablet.jpg`: 1366×768 and 1024×768, live scene retained; tablet uses vertical scrolling. Physical touch/device performance not implied |
| Menu translation | PASS | French selection changed menu text; names/spells retained. `french-menu.jpg`; not an exhaustive translation review of all locales |
| Every setting's physical/in-game effect and all combinations | NOT TESTED | Persistence and targeted UI behavior verified; exhaustive sensitivity/volume/zoom/fullscreen combinations were not exercised |
| Unsupported graphics adapter; browser zoom; exhaustive focus/fullscreen transitions | NOT TESTED | WebGPU error/recovery code is present, but these browser/platform conditions were not all reproduced |
| Production offline/failing CDN simulation | NOT TESTED | Transport retry/fallback failure paths are automated tests; the audio gesture timeout and retry were reproduced in the browser |
| Physical audio output / speaker mix | NOT TESTED | Clip loading/decoding/event routing are distinct from listening on the user's speakers |
| Human balance at Master+; exhaustive simultaneous-threat solvability | NOT TESTED | Requires skilled human playtesting; wide area/fan attacks may require mobility |
| Lower-end/mobile/tablet GPUs; Firefox/Safari | NOT TESTED | This run uses the documented RTX 3050 / Chromium machine only |

## Reproduction

From this project directory, the exact local toolchain setup and checks are:

```powershell
$env:RUSTUP_HOME='C:\Users\EM\Documents\Codex\2026-10-30\i-x20\work\rust-tools\rustup'
$env:CARGO_HOME='C:\Users\EM\Documents\Codex\2026-10-30\i-x20\work\rust-tools\cargo'
$env:CARGO_TARGET_DIR='C:\Users\EM\Documents\Codex\2026-10-30\i-x20\work\rust-target'
$env:PATH="$env:CARGO_HOME\bin;C:\Users\EM\Documents\Codex\2026-10-30\i-x20\work\rust-tools\wasm-bindgen-0.2.108-x86_64-pc-windows-msvc;$env:PATH"
$env:CARGO_BUILD_JOBS='4'
.\build.ps1
node tools/finalize-delivery.mjs
node --test tests/*.test.mjs
$env:CARGO_TARGET_DIR='C:\Users\EM\Documents\Codex\2026-10-30\i-x20\work\nav-test-target'
cargo test --manifest-path tests/navigation/Cargo.toml --lib
rustc --test tests/fixed_step.rs -o C:\Users\EM\Documents\Codex\2026-10-30\i-x20\work\fixed-step.exe
& C:\Users\EM\Documents\Codex\2026-10-30\i-x20\work\fixed-step.exe
$env:QA_PORT='4181'
$env:QA_MBPS='10'
$env:QA_LATENCY='80'
node tools/qa-server.mjs
```

Use an isolated `/case/<new-name>/?label=<new-name>` URL; click Auto start early to supply a real audio gesture. Save evidence after first encounter. For repeated navigation use the same case path, and confirm Resource Timing actually shows cached transfers before calling it a warm-cache test. Set `QA_ROOT` to a `git archive 2855e41 dist` extraction for the matched baseline. No QA harness is shipped in `dist/`.

For non-awarding fixtures add `?vfx-review=1`, use the QA matrix button, and inspect its saved results. The movement bot only sends ordinary keyboard/DOM controls on the isolated origin; it does not change health, time, earned rank or game state. Automated completion is not human balance validation.

Original files and player-origin storage are preserved. No paid service or database migration is part of this pass.

## Visual and runtime boundaries

- Final ARAM scene: `docs/qa/final/aram-streamed.jpg`; original champion, snow terrain, green brush and telegraphs remain visible. Rift: `final-cold-game.jpg`; menu: `stream-menu.jpg` versus `baseline-menu.jpg`. QA overlays in these captures are test-only and absent from deployment.
- Byte-for-byte active geometry/material/UV comparisons protect the original pit openings. Terrain compression is lossy within the documented PSNR floor; no reduction in dimensions or champion/spell artwork.
- Final twenty-cycle sample: p50 13.3 ms, p95 13.4 ms, p99 13.5 ms, max 66.7 ms, one frame >50 ms across 31.1 active seconds. The mixed champion/ARAM suite includes larger first-use spikes (max 533.4 ms); this is not a stable-60-FPS guarantee for every encounter.
- Engine release options remain `opt-level=2`, stripped symbols, 16 codegen units, LTO disabled. No supported wasm-opt installation was available in this checkout; size-optimized toolchain experiments were not represented as completed fixes.
- Eight-second cold combat remains a missed target. Further payload reduction and first-use GPU/upload scheduling are follow-up work, not hidden successes.

## Release

Production published **2026-11-04** to **https://reflexdiff.com/**, deployment `https://e70d5969.rift-reflex.pages.dev`, source commit `c269bcc`. `production-delivery.json` confirms the custom domain serves manifest **3dce654a68e6b5cd1fb0**, the tested hashed engine, intended caching and a real 404. GitHub main was updated successfully after two remote server errors; the third push used HTTP/1.1.

The actual public game was opened, started, retried and returned to its menu with the existing earned rank intact. Real enemy hits reached Iron's 7/6 failure condition. These public smoke runs used the ordinary save path (including normal zero-score result submissions); the larger automated suites used an isolated origin with global submissions disabled. `production-menu.jpg` is the public-menu capture without QA instrumentation. A pre-existing production tab was no longer available, so a controlled old-cache/new-build browser update remains **NOT TESTED**; compatibility URLs and entry cache headers were verified over HTTP.

The public smoke test also exposed a separate network failure: the PC's router DNS returned Cloudflare addresses `188.114.96.7/188.114.97.7` that timed out. Cloudflare DNS returned reachable `104.21.64.8/172.67.173.187`; the same asset on the immutable Pages deployment returned HTTP 200. After explicit user approval, the Wi-Fi DNS was changed to free `1.1.1.1/1.0.0.1` and its cache cleared. The previously failing terrain asset then returned HTTP 200 in **339 ms**, decoded to its exact expected 211,192 bytes, and the real website rendered its animated menu. Evidence: `dns-recovery.json`, `production-menu.jpg`. The previous network setting is backed up outside the repository; no router or other device was changed.

No known failing deterministic check or crash blocks this deployment. Remaining limitations are explicit: the eight-second cold-load target, initial GPU stalls, unavailable trustworthy disk-cache timing in IAB, exhaustive settings/platform coverage and human high-tier balance. The release materially improves the baseline; it is not a claim those targets are finished.

## 30-second startup and visible progress follow-up — 2026-11-04

The user changed the startup target to 30 seconds and requested a bottom-left percentage. The final build uses manifest `d86fe1f70ca10e9c9c37`, engine `engine-83953c23066f999a58b9.wasm.gz` (8,891,184 bytes).

- A menu-to-game camera handoff briefly requested distant scenery using the previous menu camera. Streaming now waits three bridge ticks before choosing the new view's dependencies.
- Enemy effects load by the actual spell slot, with lossless spell-specific transport bundles. The selected player's complete kit remains available. All 997 original texture files still round-trip byte-for-byte; geometry, projectile physics and artwork are unchanged.
- Speculative terrain requests are limited to one cell at a time, aimed toward the next objective. They cannot flood the shared queue ahead of required scenery.
- The engine is preloaded from the HTML head. Resource timing confirms one engine transfer, not a duplicate download.
- Bottom-left progress uses measured engine and asset transfer bytes, weighted by loading phase (30% engine, 65% scene transfer, final readiness gate). It never advances on an elapsed-time timer and never reports 100% before the current scene is ready. Later scene loads can start a new progress episode; brief readiness changes do not flash the panel. This is progress for the selected scene, not the entire world archive.

Cold-cache results at the same shared **10 Mbps / 80 ms** server budget and **1280×720** browser viewport:

| Check | Final result | Evidence |
| --- | ---: | --- |
| Normal homepage controls usable | 2.55 s | `thirty-home-final.json` |
| Normal homepage live scene ready | **27.49 s** | `thirty-home-final.json` |
| Early Start, controllable gameplay | **28.25 s** | `thirty-final.json` |
| First encounter reached | **29.79 s** (previous release 40.58 s) | `thirty-final.json` |
| First enemy cast | 32.13 s | `thirty-final.json` |

The 30-second target is met for the measured homepage/initial playable scene and encounter. It is **not an unconditional maximum for every network, device, champion or tier**. The first movement still logged four short readiness waits totaling 1.30 s (largest 0.57 s), and overtime added a later 1.84 s load. The encounter's normal initial cast delay also remains. Mixed active play p50/p95 was 13.3/13.4 ms, p99 36 ms; first-use stalls remain possible.

Validation: 26 Node checks pass; the actual browser completed all **18 enemy spell fixtures**, each casting with no captured JS/asset errors (`thirty-spells.json`). The 997-texture round-trip and active terrain geometry comparisons pass. Normal cold-menu progress moved from 0% through measured byte milestones to 100% at 27.54 s. `loading-progress-menu.jpg` captures the bottom-left design during the measured load.

An experimental ThinLTO build was measured and discarded because its engine grew to 9.20 MB; the existing release compiler profile was restored. `thirty-a.json` and `thirty-menu-b.json` are retained as intermediate experiments, not substituted for final measurements. No profile, rank, difficulty or save-system changes were made in this follow-up.

Preview delivery verified at `https://ecde83a0.rift-reflex.pages.dev`: correct manifest, matching preload and progress module. The first upload encountered a transient Cloudflare token-refresh HTTP 500; the second succeeded using the existing authorization, with no account or DNS changes.

Published source commit **da64161** to GitHub main and production deployment `https://f10124b9.rift-reflex.pages.dev`. **https://reflexdiff.com/** serves the exact tested manifest with HTTP 200 (`thirty-production.json`). The actual public browser displayed the bottom-left **30%** loading panel (`loading-progress-live.jpg`), finished rendering the original animated Yasuo/Rift menu, launched Iron training, received enemy hits, paused and returned to the menu. No captured browser errors; the existing Iron rank remained intact. This was an ordinary public smoke session, while the automated regression runs used the isolated origin without leaderboard uploads.

# Verification — 31 October 2026

## Beginner arrival and champion loading follow-up

- The former dragon portrait was incorrectly shown during all three stages. Replaced it with compact stage-specific lane, river, dragon and Baron symbols, location names and distance to the actual objective. Move to marker uses the normal terrain pathfinder and temporarily follows the player; it does not teleport or start the encounter remotely.
- Beginner travel is untimed and labelled GET READY. The full 60-second survival timer begins only inside the gold arrival ring. Higher-tier travel deadlines are retained. Result summaries identify the actual tier/stage and exclude travel from survival time.
- Global missiles previously occupied the single Beginner pressure slot until full range/16 seconds, even after leaving the player. Passed missiles now release that slot while preserving their original visual lifetime, movement and collision.
- Legacy block-character placeholders are hidden. Original model dependencies and an initialized animation frame must be ready before revealing the champion. Riven's menu-only scale increased 28%; gameplay size and hitbox are unchanged.
- Browser champion switching visibly renders the original Viktor and enlarged Riven models, with a loading status while remaining assets initialize. No block placeholder was seen in these checks. Screenshot: qa/riven-preview-followup.png.
- Browser: Riven walked from mid to Dragon pit using Move to marker; SURVIVE started with seven visible casters, progressing through 3 hits at 54 seconds remaining and 10 dodges at 24 seconds remaining. The normal result appeared at the ninth hit, with 14 qualified dodges. This verifies arrival, active encounter and result flow, not a successful stage/promotion.
- Seventeen native production-code navigation, view, CC, collision and pressure tests pass. WASM build, Node syntax, asset, progression and save checks pass. Payload is approximately 253.44 MiB, 1,684 files. Screenshot: qa/dragon-encounter-followup.png.

## Pit, caster, crowd-control and home follow-up

- Corrected the League-coordinate handedness at the camera, retaining original terrain/navigation coordinates. Camera culling, picking, aiming, arrow keys, edge panning and HUD projection use the same orientation. Regression tests check Baron northwest, Dragon southeast, blue base southwest, red base northeast and pointer projection roundtrips.
- Caster spawning requires a clear walkable segment and mutual visibility. Occluded casters pursue a usable firing position, reserve separate destinations, and continue moving until an actual cast locks their windup. A caster cannot pick its own current location as its next patrol destination. The director checks other ready casters when one angle has no safe dodge route.
- Both real-browser mid-to-pit routes switched TRAVEL to SURVIVE and displayed incoming casts. Dragon trials produced qualified dodges and ended at the hit allowance, not an empty-encounter timeout. These were regression checks, not successful full-stage/promotion certification.
- Morgana's normalized unsigned-byte vertex colors were all 1 rather than 255, darkening the original textures to 1/255 brightness. Corrected that stream and excluded the source-hidden wings_open/flower submeshes. Purple body textures visibly render in the actual browser. The repair script preserves embedded textures, rig and animation binary data.
- Implemented root/stun timers, victim-bound effect anchors and a status countdown. Roots block walking, movement abilities and Flash; stun blocks actions. Pause freezes the timers; expiry removes only that control's effect anchor. Overlapping controls use the longer remaining duration rather than accumulating or shortening it. The encounter safety guard accounts for the immobile interval.
- Lux's 2-second root, Morgana's rank-1 2-second root and Ashe's 1–3.5-second bounds come from the captured client data. Ashe distance interpolation and nuanced per-champion crowd-control interactions remain trainer approximations, not verified server parity. Riot describes distance-dependent stun at https://www.leagueoflegends.com/en-us/champions/ashe/ .
- Home typography now uses actual Beaufort regular/medium and Spiegel regular/semibold weights. Removed synthetic bold headings and enlarged tiny labels; adjusted card spacing, tabs and champion labels.
- Final browser check: Crossfire displayed ROOTED with 1.8 seconds remaining and an attached effect. Caitlyn E and Flash were disabled while Ghost remained enabled; after resume, the root disappeared and E/Flash became available again. The run deliberately took hits and ended at the hit allowance. Home at 959×851 has no horizontal overflow; computed heading font is Beaufort, weight 500. Screenshots: qa/home-typography.png and qa/rooted.png.
- Nine native tests using production navigation, view and control code pass. Node asset/progression/save checks and WASM release build pass. Runtime payload: 1,684 files, approximately 253.43 MiB.

Run the additional native checks with `cargo test --manifest-path tests/navigation/Cargo.toml --lib`, using a workspace scratch CARGO_TARGET_DIR to keep build output out of the source tree.

Public publication remains withheld under the existing release gates.

Actual checks:
- Rust WASM release compiled. One unused fake_cast helper warning; fake casts are disabled.
- Native Rust: 7 swept-collision/movement/cadence tests, 4 challenge tests, 7 ability/rank/pressure helper tests pass. The fake-cast helper test does not prove a runtime encounter.
- Node progression/promotion/isolation/import/duplicates and legacy save roundtrip pass.
- Asset checker: 1,683 files, 211 packed GLBs, 996 emitter recipes; approximately 253.41 MiB runtime / 8.18 MiB largest file. Logical references, gzip roundtrip and GLB structures pass.
- Browser layouts at 1366×768 and 1920×1080: no horizontal overflow.
- Repaired catalogue visibly opens: 173 portraits, 11 enabled, 162 disabled.
- Fresh release-preview shows only Beginner; testing enables all 11 original rank emblems.
- Native Vi Q held 1.3s releases and displays 8.9s rank-3 CD. Cait E displays 12s rank-3 CD.
- Y and clickable camera lock toggle state. Resume visibly shows RESUMING 3 while the encounter clock stays still.
- Held right-click traversed original terrain; several incoming casts ran without all-black frames. Exact appearance remains unverified.
- Transparent original dragon portrait and travel timer render for pit finale.
- Measured local browser sample: 2,821 frames; last 1,800 p50 13.3ms, p95 13.4ms, p99 26.6ms at 858×851/DPR1. Selected-model readiness 13,121ms. Cache state uncontrolled; measured before final selective-model-load refinement. Raw report: browser-performance.json.

Not yet verified: actual speaker/global mix; every ability/level; all 33 stages and complete genuine earned progression; browser avatar/import/reset; deterministic replay; current anonymous deployed access; same-patch live League movement and particles. No cold-start, low-spec device, memory-leak or 144Hz browser result is claimed.

The source stays private. The public site is not updated by GitHub push. Public deployment is withheld because the acceptance checklist is incomplete.


Final navigation follow-up: after fixing the minimap canvas-specific pointer-events override, both actual browser routes passed. In Beginner stage 3, Caitlyn walked from mid to the dragon pit and the alert switched TRAVEL to SURVIVE with 56 seconds left. In Iron stage 3, the same minimap/ground-command/held-Space sequence reached Baron and switched to SURVIVE with 56 seconds left. Space release retained unlocked mode; Iron displayed no red guides. These are route/phase checks, not claims that the full encounters were completed.

GitHub initial source/history push completed to private nova1993/Rift-Reflex, main, checkpoint f8ef87731e196b049f294491c42bea1bcc2d147c. All historical Git blobs are below 50 MiB (largest 8.18 MiB), so Git LFS was not introduced and no paid LFS quota was consumed. Private status was verified with authenticated GitHub metadata. Runtime/source exposure remains separate.

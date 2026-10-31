# Verification — 31 October 2026

## Home and session debrief redesign

- Consolidated the top-right account area into one control containing the display name, earned training rank and its emblem. Removed duplicate header/sidebar RR marks and the Beginner RR from the selected-level control. Name and avatar editing remain inside the profile dialog; saved profile data and progression rules are unchanged.
- Reworked home navigation, champion strip, challenge selection, route metrics, arena selector and primary action. Original Beaufort remains on champion identity; original Spiegel is used for interface headings, controls and statistics. Removed Georgia from dialog statistics and reduced competing frames, synthetic type weights and glows.
- Results now show champion identity, combat duration, actual cleared/current/unreached locations, a prominent dodge rate, score/streak/hits and the real failure reason. Retry, change drill and movement review retain their existing actions. Empty-threat results show a dash rather than claiming a 100% dodge rate.
- Browser: single profile control/visible home logo confirmed; profile and name editor open. Real practice and Beginner challenge failures rendered; the latter showed Mid cleared, Baron not cleared, Dragon not reached, 27% dodge rate and an Ashe R failure. The corrected champion portrait loaded. Computed result/title fonts are Spiegel; no horizontal dialog/home overflow was observed at the tested desktop sizes. No gameplay or WASM changes were needed.
- JavaScript syntax, existing save/progression tests and packed-asset validation pass. Runtime payload is approximately 253.46 MiB. Public deployment remains unchanged.
- Final browser follow-up: Try again restarted at zero hits with a fresh clock; Review movement opened the existing replay canvas and scrubber. Saved screenshots: qa/home-redesign.png and qa/results-redesign.png. This was desktop UI verification, not a complete mobile or gameplay-parity certification.

## Combined route, pit variants and lethal Ashe R

- Challenge tiers now run Mid lane → Baron pit → Dragon pit as one level. The existing total combat duration is divided equally among the locations (Beginner: 20 seconds each), with normal walking between encounters. Hits, score and ability cooldowns carry across locations; only the completed route can produce a passing result. ARAM keeps equivalent entry/mid/far checkpoints.
- User-requested trainer rule: an unblocked Ashe R hit immediately fails the run, even with hits remaining or if the final timer expires on that tick. It records one actual hit, not an inflated hit allowance. Wind Wall-blocked arrows remain safe. The home screen warns about the rule; fatal hits cannot award progression.
- Original terrain contained mutually exclusive Baron normal, Tunnel, Walled and Upgraded variants simultaneously, plus the Ocean Dragon floor. The scene now selects the normal pit variants. Ten alternative nodes are excluded from the default scene; original mesh/texture binary data is retained. Repair script: tools/extraction/model-conversion/select-base-pits.mjs. Runtime report: assets/rift/pit-variant-selection.json.
- Twenty-three native tests pass, including simulated movement through all three real navigation routes, pit caster placement, collision, fatal-hit/block handling and control duration. Asset checks verify variant exclusion and base-floor/wall retention. Progression checks reject incomplete/fatal routes and preserve existing save history.
- Browser: the first 20-second encounter continued into Baron travel without a result screen, carrying four hits. Vi entered the visibly open Baron pit and enemy casts ran. An Ashe R hit then failed the run with seven hits against an eight-hit allowance. Screenshots: qa/open-baron-route.png and qa/ashe-instant-failure.png. A successful full three-location browser run/promotion has not been verified.

## Minions removed

- Removed the eight spawned minion targets and their training-only model load. Targeted mobility now references the encounter's enemy champions: Yasuo E and Q, Sylas W/E2, and Ekko E2. Target positions follow caster movement; Yasuo's per-target lock persists. Training cleanup clears references while encounter cleanup owns champion despawning.
- Browser: Yasuo Precision practice displayed two original Jinx casters and no minions. Out-of-range E requests correctly retained the cooldown and showed an enemy-champion targeting message. A successful targeted dash was not captured during this check; all mobility kits/levels are not certified. Updated menu screenshot: qa/yasuo-champion-target-menu.png.
- Final WASM release, Node syntax, 23 native tests, progression/save checks and packed-asset validation pass. Runtime payload: approximately 253.44 MiB / 1,685 files. No public deployment performed.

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

## 31 October 2026 — supplied UI reference and achievements

Replaced the prior home/results styling against the supplied 1672×941 references. Original font files and rank emblems retained; live animated models/map retained. Added the requested selected-tier emblem on the right, separate from earned rank in the profile. Beginner has no badge. Carousel, summoners (actual saved D/F mapping), Challenges/Practice, drill, tier, arena and Start remain wired. Level selector moved out of home into advanced Practice settings; home route steps removed.

Removed fatal Ashe state and rule from the engine. All impacts now use the inclusive tier hit allowance; original CC code is unchanged. Fixed the ranked drill selection being ignored and overwritten at checkpoint transitions. Practice now obeys the tier’s displayed duration/hit allowance/dodge goal. Continuous Mid/Baron/Dragon routing and no-minion behavior remain.

Added 340 original installed League challenge definitions and unmodified token art for two supported local adaptations. Search/category/status controls work. Near-Hit uses clean Howling Abyss misses; The Jukes uses five distinct clean misses within eight seconds on the Rift, non-overlapping groups. Blocks, fake/cancelled casts and lifetime expiry are excluded from achievement counts. Profile saves retain cumulative counters across the 80-record history cap; duplicate results cannot award twice; testing/release profiles remain isolated. Catalogue-only achievements are explicitly not tracked here. No Riot account sync.

Validation: JS syntax; progression/save/achievement tests; 24 native navigation/CC/collision/challenge tests; release WASM compilation and bindgen/gzip packaging. Only the pre-existing unused `fake_cast` warning remains. Payload gate: 254.31 MiB, 1,708 files, largest 8.18 MiB. Browser verified original Silver crest, Beginner text, tier metrics, Practice and Mixed launch, a real 7/6 hit-limit result, champion selection, arena selection and searchable challenge catalogue. No full route-success/promotion cycle or live League parity established. Public Site unchanged.

Final visual comparison: reference viewport 1672×941. Home panel measured x=1089, y=78, width=563, height=817 (reference approximately 1090/77/563/818). Result panel measured x=466, y=197.7, width=906, height=575.6 (reference approximately 466/196/906/578). Corrected inherited title sizing, drill-row minimum height, carousel clipping, framed buttons, panel spacing and hero framing; scene remains live WebGL, never a reference-image overlay. Actual home, selected Silver crest, results and achievements proofs are in docs/qa/reference-*.png and achievements-reference.png. Normal 1074×604 browser layout also fits. Achievement categories/list scroll independently to keep controls and borders stable at smaller heights. Browser console showed no warnings/errors in the final session. Actual token unlocking is covered by native timing and JS save tests, not claimed as a full in-browser milestone-award run.

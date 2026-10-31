# Verification — 31 October 2026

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

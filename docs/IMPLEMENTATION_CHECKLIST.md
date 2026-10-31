# Implementation checkpoint - 31 October 2026

Baseline 3b61c23 preserved. Live version 5 / 7e642e6dfe4bed7d7c3d7ff8f6977eb2a2df99fb unchanged. Build: TESTING. Publication gate: NOT PASSED.

| Area | Implemented | Verification / remaining |
|---|---|---|
| Movement | Removed radius clamps; original nav | Held-click browser movement; 87,320 flags and six pit routes audited. Full manual route matrix pending |
| Input/camera | Lock/Y/Space/pan/minimap/zoom/pause/countdown | Y/button/resume checked; rail and minimap pointer-events fixed. Rapid-input/Space/zoom matrix pending |
| Simulation | 60Hz fixed ticks, swept collisions, qualified threats, inclusive hits | 18 Rust tests pass including component cadence equivalence. Interpolation and full deterministic replay pending |
| Enemies | Seven variants, six persistent casters, normal CDs | Width semantics, Jinx R acceleration, CC and some script endpoints unknown |
| Fog/fairness | Brush/terrain flags, conservative vision, last-known chase, safe-route guard | Trainer approximation; full world fog/authored fog challenges incomplete |
| VFX/audio | 996 original recipes; 23 runtime audio cues | Exact rendering/global mix unproven; 26 more cues and six effect families staged |
| Mobility | Vi Q/Cait E plus six preserved kits; level gates | Native Vi hold/release and Cait E CDs checked; some motion/CC values provisional |
| UI/roster | Live 3D/reference layout/fonts/ranks, profiles, arena cards | 1366x768/1920x1080 checked; catalogue 173/11 enabled/162 disabled verified |
| Objectives | Per-stage travel/survival, original pit locations and transparent portrait | Dragon alert checked; all 33 full-stage playthroughs/promotion cycle pending |
| Progression | Isolated testing/release-preview/release; three-stage promotion | Node boundary/import/duplicate tests pass; browser Beginner-only preview/all-tier testing checked |
| Saves/review | Local profile/settings/import/export/reset; 30s review | Full avatar/import/reset UI tests, migration and per-hit coaching incomplete |
| Performance/loading | Selective model loads, gzip, transfer/error/retry | Asset/build checks pass; local timings saved. Cold/warm/device/memory matrix pending |
| GitHub | Private nova1993/Rift-Reflex created and authenticated verification passed | Push/commit evidence recorded at handoff |
| Deployment | Existing Site/domain retained | Withheld until enabled core and acceptance gates pass |

## Exact effect blockers
- Sion R needs champion steering/charge/collision and phase transitions; warning alone is not an encounter.
- Briar R needs missile/dash/arrival/fear and global cue alignment.
- Blitz/Thresh need caster-to-projectile chains, return/pull/CC and attachment endpoints.
- Vel'Koz needs orbital children, perpendicular branch timing, rays and projected/owner overlays.
- Ahri E needs owner-skinned cast overlay/ribbons. Ezreal Q needs camera trail/ray impact. Xerath E needs rays/multiply material/impact phases.
- Caitlyn Q animated effect-rig path remains disabled after a black-frame defect. Static original mesh ran without blackout, but is a TESTING fallback, not approved exact fidelity.
- Common shader gaps: palette/default lookup semantics, erosion/UV details, distortion and owner-skinned overlays.

Evidence: gameplay-gap-evidence.json, emitter-material-gap-evidence.json, navigation-evidence.json and source-assets/enemy-expanded/. Do not replace blocked effects with invented substitutes or claim exact parity. Installation is untouched.

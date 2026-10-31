# Oracle Lens, champion locator and gameplay checks

> Oracle trigger locations were subsequently corrected to the two mid-river bush
> entrances. See `ORACLE_MID_BRUSHES_2026-10-31.md`; the route-trigger description
> and route-counter evidence below describe the earlier version.

## Changes

- Exported the original Oracle Lens device, skeleton, animation, diffuse, core
  scan-beam mesh and texture from the installed League Global WAD. The installed
  files were read only. Source paths and hashes are in
  `dist/assets/oracle/device-source.json`; `tools/extract-oracle.py` reproduces
  the export. The beam's unused all-zero vertex RGB is omitted from the browser
  material so it cannot multiply the original texture to black.
- A sweep lasts eight active simulation seconds. Each Rift run has only two
  triggers: reaching Baron pit, and entering the first brush on the Dragon travel
  leg. Starting that leg inside brush requires leaving and re-entering. Nearby
  brush, later brush entries and repeated Baron arrivals never refresh a used
  charge. Pauses freeze the duration. New runs reset both triggers.
- Oracle Lens is disabled for ARAM. ARAM retains its three bridge encounters,
  with bridge labels/art and no Baron/Dragon pit objectives. Its tier description
  and visual-review controls now respect the selected arena.
- Holding the follow key (Space by default) shows a gold downward locator above
  the live champion. Releasing it hides the locator. Automatic travel-follow
  does not show it. Camera lock, movement and summoner bindings are preserved.
- Removed repeated effect ownership scans through every map mesh each frame.
  Effect particles/emitters now update without removing and re-adding their
  state component; solid effects retain the correct material type. Scalar
  effect curves no longer allocate temporary vectors. No effect density,
  original animation, texture resolution or gameplay timing was reduced.
- Frame diagnostics use a bounded circular buffer, retain long visible stalls,
  exclude menus/pauses/loading/hidden-page gaps, and reset for a new run. Reports
  include average browser cadence, percentiles, longest frame and render size.
  The opt-in review tool also initializes original audio and closes stale result
  overlays when restarting. It remains absent from normal game URLs.

- Briar R now marks a struck target with the original red warning ring, waits
  0.6 seconds, then launches the original Briar model toward the moving target
  with its dash-enter animation. Landing uses the dash-exit animation and original
  R AoE particles, then applies 1.5 seconds of fear: forced retreat and disabled
  spell/summoner controls. This primary-target fear is the requested trainer rule,
  not a claim of original server-script parity. The missile is the single scored
  hit; missed/blocked missiles never create a pursuit. Reset/encounter cleanup
  removes the pending mark and pursuit. Pauses stop both the lunge and fear timer.
- Exported five original Briar follow-up systems (73 emitter recipes) and three
  additional R animation clips from the installed client, without modifying it.
  Imported the original red projection tint instead of leaving the lunge glow
  white. Unsupported distortion and owner-skinned effects stay disabled.
- Lossless WebP repacking of selected VFX textures saved 991,248 bytes; decoded
  RGBA pixels were checked byte-for-byte before replacing each PNG. Runtime and
  object references were updated. Conversion/provenance is recorded under
  `docs/vfx-source/briar-*` and `tools/export-briar-followup.py`.

## Verification

- Release WASM build passed; 47 native rules/navigation regressions and ten Node
  suites passed. Asset gate: 243 packed GLBs, 1,160 effect emitters, approximately
  255.43 MiB, under the existing 256 MiB limit.
- Browser: original hovering device, rotating rig, ground scan, timed expiry,
  red hidden enemy and Space-held locator checked. On the real walking route the
  sweeper counter advanced from 0/2 to 1/2 after Baron, then 2/2 after Dragon-route
  brush. No new activation after expiry beside brush. Route records were marked
  non-awarding and left earned rank unchanged.
- ARAM was entered in the browser at 1024 x 768: bridge-only objectives, no
  Oracle device or pit art, and disabled Rift-only review controls were verified.
- Briar mark, airborne lunge and landing fear were inspected through the normal
  projectile collision path in non-awarding practice. Hit count remained one
  through landing; the target moved from (0.24, 0.08) to (-0.20, 0.13) under fear.
  Fear expiry returned the controls at (-3.06, 0.44), still one scored hit.
  Repeated casts ran with no new browser console errors. Screenshots and visible
  control/timing readouts are in `docs/qa/briar-*`.
- Repeated Caitlyn Q no longer has the prior black-screen issue after the effect
  update optimization. Briar R and Sion R warning events were observed in the
  running Web Audio context; Sion's moving champion/charge effect was inspected.
  All 26 WAVs are non-empty, non-silent PCM and all 26 decoded in the browser.
- Measured visible-page cadence on this PC, not GPU timestamp profiling:

  | Run | Render size | Average FPS | p95 frame | Longest frame |
  | --- | --- | --- | --- | --- |
  | Before effect-update changes | 1141 x 851 | 74.8 | 13.4 ms | 26.7 ms |
  | After, with original audio active | 1141 x 851 | 74.1 | 13.4 ms | 93.4 ms |
  | Full HD, original audio active | 1920 x 1080 | 72.2 | 13.4 ms | 120 ms |
  | Final Briar hit/lunge/landing loop | 1141 x 851 | 72.1 | 13.5 ms | 106.7 ms |

  These approximately 24-second windows were not isolated hardware benchmarks.
  The renderer was near the display cadence limit; the measurements do not
  establish an FPS increase. Four frames exceeded 50 ms in the second run and
  eleven in Full HD; the final Briar loop had four in its 24.96-second window.
  Occasional hitches therefore remain. Reports are in
  `docs/qa/*performance*.json` and `docs/qa/performance-1920x1080.json`.

## Limits

Actual speaker/headphone output, physical tablet frame rate, and competitive
balance require human/device playtesting. Standing still during projectile
checks intentionally reached the normal hit allowance and failed; this is not a
successful player-earned tier run. Original assets are adapted to the browser
renderer, not a claim of identical League shaders or full mechanics. Changes
are local/private source; public deployment is unchanged.

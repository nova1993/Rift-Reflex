# Training progression and gameplay polish — 31 October 2026

## Changes

- Stage Complete replaces retry with **Next Tier**, original League rank crest,
  and rank name. The action checks the actual completed release run and earned
  unlock, selects the next tier, resets the route to Mid, and starts training.
  Failed runs keep Try Again. Practice and highest-tier completion use Train Again.
  The visual-review reward preview cannot award ranks or advance a real run.
- Baron/Dragon supplied artwork is exactly half the previous rendered width and
  height. Countdown text stays readable. Mid uses matching gold/navy framing and
  the original map texture; its badge hides inside the encounter and returns if
  the player leaves before completion.
- Riven Q3 can hop one thin, nearby obstacle within the existing 225-unit dash.
  Landing clearance, elevation, thick walls, separate walls and map edges are
  checked. Q1/Q2 keep ground collision. Interrupted hops resolve to a valid end.
- Original brush geometry and diffuse atlas are retained. Converted VertexDeform
  wind weights no longer become PBR vertex color/opacity. Original map grass-tint
  samples provide green hues with a static shading term. This is an adapter,
  not full League grass-shader parity. Conversion is reproducible in
  `tools/repair-brush-adapter.py`; source hashes are in `assets/oracle/source.json`.
- Near brush, the original Oracle radar texture sweeps a 750-unit radius.
  Hidden enemy champion meshes turn red within that radius; normal textures and
  visibility return outside detection or when regular vision reveals them.
  Oracle silhouettes do not make hidden enemies targetable. Material updates
  run on reveal transitions and only visit the affected actor's children.
- Challenges allow the navigable route corridor and active encounter area.
  Leaving pauses combat/travel progress and shows a red six-second return timer.
  Returning resets the grace period; remaining outside fails the run. Enemy
  action continues, so escaping the encounter cannot safely consume stage time.
  Practice remains free-roam. This boundary is a trainer rule, not League fog-of-war.

## Validation

- Release WASM build passed. Forty native tests pass, covering navigation,
  Q3 edge takeoff and valid landing, brush visibility, boundary grace, all three
  route legs remaining allowed, projectile collision, CC and encounter rosters.
- Nine Node suites passed. Promotion checks cover every tier, genuine full-route
  awards, failed runs, practice, maximum rank and non-awarding previews. Asset
  checks include all brush colors/opacity, original dependencies and the 256 MiB
  package limit (approximately 254.85 MiB).
- Browser observed: smaller Baron timer; green brush; original radar and red
  hidden enemy, disappearing when moving away; Mid badge hidden inside, returning
  outside with red countdown; stage remaining time held at 46.45 seconds while
  grace advanced from 5.37 to 6 seconds, then Out of bounds failure. Riven's Q
  chain casts and moves in the test scene. Real-map small-wall clearance is
  separately covered by native regressions.
- Rank-dialog appearance checked with the explicit non-awarding preview. The
  full promotion decision is tested through the real profile/reward functions;
  an entire player-earned winning run was not replayed in browser for this change.
- Physical tablet performance, exact League shader parity and public deployment
  are not verified by these local checks. Browser proofs are under `docs/qa`.

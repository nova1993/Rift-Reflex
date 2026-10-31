# Encounter update — 31 October 2026

The localhost build now includes the requested route pressure, timer artwork,
Wind Wall direction/shape, next-rank reward, expanded enemy roster and ultimate
warning sounds. The public deployment is unchanged.

## Behavior

- Wind Wall uses the cursor's ground direction, remains upright and perpendicular
  to that direction, and displays the original meshes/textures as a broad low
  barrier. Its size follows W rank. It blocks missiles, including Briar R; Sion's
  charging body passes through it.
- A successful full Mid/Baron/Dragon run shows the next original League rank
  emblem. Beginner stays plain text. Practice and failed runs show the earned
  rank; Challenger does not overflow the rank table.
- Test Mode is removed from the normal menu. Challenges use earned unlocks;
  Practice Lab can choose any tier without promotion. Existing release saves are
  preserved. If absent, personal preferences/playtime/achievements migrate from
  the legacy testing profile, without turning testing unlocks into earned ranks.
- Higher tiers add Lux, Morgana, Ezreal, Yasuo Q3, Ashe, Jinx R, Briar R (Diamond)
  and Sion R (Master). Up to seven enemies occupy distinct reachable positions;
  newer threats are prioritized and older opponents rotate between locations.
  Prediction, repositioning and concurrent pressure also rise with tier.
- Baron and Dragon routes have stationary ambushers at walkable locations along
  the actual navigation path. Two at Beginner, up to seven at Challenger. They
  fire only with range and line of sight. Route hits/dodges count in the run.
- The supplied 2069×760 timer image is shipped losslessly as
  `dist/assets/objective-reference.webp`. CSS clips its original Baron or Dragon
  art; the countdown is live text below it, not its baked 00:20 example.
- At zero the clock turns red immediately. There is no pit travel instant fail:
  overtime enables the full enemy pool, up to twelve route ambushers, eight
  concurrent approaching threats and 11× director scheduling pressure (+1000%).
  This is a pressure setting, not a measured 11× change in win probability.
  Committed missile speed/path and playable champion cooldowns do not change.
  Pressure persists through the current pit and resets at the next objective.
- Briar R uses the original champion, cast animation, red missile effect and
  warning WAV. Sion R uses the original animated charging body, wake, impact
  effects and warning WAV; he accelerates, stops at terrain/contact, and stuns.

## Source adaptations and limits

Original installation reads were limited to source assets; no game files were
modified. Source details are in `docs/vfx-source/ultimate-models.json` and
`ultimate-effects.json`. Runtime conversion corrections are reproducible via
`tools/repair-ultimate-adapter.py`:

- Briar's converter wrote white into normalized byte colors as 1 instead of 255.
  Correcting that prevents a black silhouette while preserving original textures.
- Briar missile geometry uses its +Y travel frame. An unsupported Fresnel shell
  is disabled instead of displaying an unmasked pink surface.
- Sion's persistent R_Cas effect follows the charge. Unsupported scene-color
  distortion is disabled instead of drawing its color-hold texture as a square.
- Wind Wall uses corrected axes and fitted runtime proportions; source meshes
  and textures are retained.

Briar's post-hit hunt/leap/frenzy, Sion's player steering, and enemy Yasuo Q3's
original sound are not implemented. Sion acceleration/stun interpolation and
some other script-only timings are adapted, not verified server-script parity.
The entire renderer is still an adapter, not a 100% League recreation.

Unused legacy Survivor monsters/minions and duplicate cast audio were moved from
`dist` to `source-assets/legacy-runtime`, preserving originals and Git history
while keeping the browser package below 256 MiB. The dormant old Survivor mode
does not ship these archived models.

## Verification

- Release WASM build passes.
- 32 native navigation, collision, CC, progression and encounter regressions pass.
  Coverage includes all pit arrival edges, separate enemy positions, full route
  walking, 16 wall headings, rank unlocks, and the exact overtime threshold.
- All eight Node test files pass, including save migration, next-rank rewards,
  warning-audio event routing, original asset dependencies and bundle size.
- Browser: original Baron timer; ambush casts while walking and arrival into
  Baron combat; Dragon zero/red overtime without instant failure; original Iron
  reward emblem; Wind Wall casts in two directions and blocks Ashe; Ezreal Q,
  Yasuo Q3, Briar R and Sion R visible; original Briar/Sion warning events start
  decoded Web Audio sources with the context running (26 loaded clips).
- Screenshots are in `docs/qa`. Explicit `?vfx-review=1` inspection does not award
  rank, records or playtime and is not exposed in the normal menu.

Physical speaker/headphone listening, physical tablet performance, live League
parity and the public deployment are not verified by these local checks.

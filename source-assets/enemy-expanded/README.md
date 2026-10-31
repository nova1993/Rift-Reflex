# Original League asset handoff — patch 16.21.829.8620

This directory is staged material only. No runtime, shared `dist`, installed-client file, or deployment was changed by this asset task.

## Existing four threats and warning lab

- `audio/audio-manifest.json`: 14 original WAV event mixes, 3,534,928 audio bytes, no missing events or decode failures. Exact event IDs, bank/media/output SHA256, original event graphs, durations and loop metadata included.
- Stable current threat mapping: 0 Jinx W, 1 Caitlyn Q, 2 Jayce normal cannon Q, 3 Jinx R. Each has `*-cast.wav`, `*-travel.wav`, `*-impact.wav`. Fakes use the same cast cue.
- `sion-r-warning.wav` and `briar-r-warning.wav` are the dedicated original **enemy globalult** events, verified against their actual bank event IDs. They are suitable for an explicitly labeled warning-audio lab. They do not implement those champions' complete ultimates.
- Only `jinx-r-travel.wav` loops: 0–6.2293424036281175 seconds. The other sounds are one-shots. Stop an active travel source at collision, cancellation, reset, or pause.
- Original Wwise action delays are baked into WAVs: Caitlyn Q travel 100 ms; Jayce Q travel 74 ms. Do not add them twice.
- Original per-node volume is preserved. Random events use their first original variant deterministically; Briar's warning retains its two original simultaneous layers. These are dry event mixes; routing buses, live distance/reverb, RTPC state variation and exact warning-to-cast timestamp are not reproduced or verified.
- `incoming-gameplay-evidence.json`: full authored cast/missile records, original BIN hashes and explicit level-six zero-haste preset. Jinx W1 / Cait Q3 / Jayce Q3 cooldowns are 8 seconds; Jinx R1 is 85 seconds. Projectile ranges are 1500 / 1300 / 1300 / 25000 original units. Remaining script-dependent windup and acceleration caveats are documented.

## Additional original asset candidates

- `models/*.glb.gz`: Lux, Morgana and Ashe base original meshes, rigs, embedded original diffuse textures and selected original clips. Decompress gzip into GLB bytes before loading.
- `model-index.json`: output and source hashes, clips/durations, submesh visibility, skinScale and source paths. Client-unit scale is 0.01; authored skinScale is a separate factor. Lux Q cast clip2; Morgana forward-facing Q clip2; Ashe R clip0. Ashe's original animation graph aliases Spell4 to `ashe_crit1`.
- `enemy-recipes.json`: v3 normalized original emitter schema, 129 emitters across 11 systems, including raw authored emitter data. `assets/vfx-enemies/` contains 2,106,576 bytes of original decoded textures/converted meshes. No six-emitter cap or generic recoloring.
- `enemy-original-systems.json` and `enemy-provenance.json`: original full effect definitions, input SHA256, source WAD, texture dimensions/channel extrema and conversion status.
- Morgana's invisible child emitter triggers its included `expire` phase on missile death. Its `field` phase belongs on a rooted target. Original cast bone attachment information is in the model notes. `Morgana-original-materials.json` preserves her original custom wing shader; the GLB uses the correct wings diffuse but does not reproduce the dynamic gradient/bloom shader.
- Lux/Morgana cast cooldown defaults remain unverified: their root spell BIN omits that field. Do not use Lux's dummy-missile 12-second field as the root cast cooldown.
- `integration-audit.json` distinguishes verified parameters, staged assets, unsupported phases, and remaining catalogue work. Ashe R movement is authored acceleration 200 from speed1500 to2100, not the old flat1600 wrapper value.

## Expanded enemy pack

- `audio-expanded/`: 35 additional original cues (5,418,000 bytes) for Lux Q, Morgana Q, Ashe R, Ezreal Q, Blitzcrank Q, Thresh Q, Ahri E, Xerath E, Velkoz Q. Cast/travel/impact for each; extra Lux secondary-target/root-end, Thresh pull/recast and Velkoz split cues are separate. All are one-shots. Lux Q cast has a baked 100 ms action delay; Ashe R cast has a baked 530 ms delay. Use original event names/graph and phase metadata; do not add these delays twice.
- `models-expanded/`: six more original GLB models with selected cast and movement clips, 8,507,033 compressed bytes. `expanded-model-index.json` has exact indices, source hashes, skinScale and remaining shader/phase gates. Ahri's CURRENT existing model is captured and preserved exactly for nodes, skins, geometry, textures, materials, old animation indices 0–4, and all original buffer bytes. Charm clips append as 5 east, 6 north, 7 south, 8 west. `Ahri-E-append.json` provides hashes and preservation checks.
- `enemy-expanded-recipes.json` + `assets/vfx-enemies-expanded/`: 214 emitters / 28 systems / 5,055,811 asset bytes for Ezreal Q, Blitz Q, Thresh Q, Ahri E, Xerath E and Velkoz Q. Full raw originals and provenance are adjacent. Primitive requirement flags identify beams, rays, owner overlays, planar projection and child systems. A converted asset is not a guarantee that the runtime supports its primitive.
- `expanded-gameplay-and-phases.json`: original BIN hashes, full cast/missile fields, phase paths and blockers. Proposed level-six ranks are Q3 for Ezreal/Blitz/Thresh/Velkoz and E1 for Ahri/Xerath, with zero haste. Cooldowns: 5 / 18 / 14 / 7 / 12 / 13 seconds respectively. Actual-hit refunds are separate: Ezreal 1.5 seconds; Thresh 2 seconds. Xerath range is its DataValue1125, not wrapper castRange25000. Velkoz initial and split projectiles differ (1300 versus2100 speed;50 versus45 width).
- Hook encounters require original hand/chain geometry with caster/target endpoints, return and pull states. Thresh also needs recast dash and animation transitions. Velkoz needs branch movement, orbital child transforms and split projection. Do not enable a full encounter while those phases are unsupported. Straight-line families still need browser/runtime validation and original bone attachment/scheduling.

## Verification and limits

All 49 WAVs decoded to non-silent PCM16. Nine compressed GLBs have valid lengths, skins, animations and embedded images. All normalized VFX asset paths resolve. `validation.json` and `expanded-validation.json` record counts and unsupported primitive requirements. Native browser playback, final runtime animation/VFX rendering, and side-by-side live-client timing/pixel comparison have **not** been verified by this asset task. Do not claim 100% equivalence from export success.

Reproduction scripts are one directory above this deliverable. They reuse the existing installed extraction tools. Original WADs are read only. No new tools were downloaded for this task.

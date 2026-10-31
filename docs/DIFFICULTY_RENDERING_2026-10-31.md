# Difficulty, bush ambushes and rendering — 31 October 2026

Local preview implementation. Public hosting has not been updated.

## Gameplay

All eleven tiers have higher pressure: shorter director intervals, shorter enemy recovery, stronger bounded movement prediction, and layered volleys at higher ranks. Master+ mixes direct and predictive aim. Missile speed, hitbox, committed trajectory, authored cast windup and player cooldowns remain unchanged. Safe-route checks still reject unavoidable combinations.

| Tier | Combat seconds | Hits allowed | Dodge goal | Minimum qualified threats |
|---|---:|---:|---:|---:|
| Copper | 60 | 7 | 65% | 12 |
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

Rift travel ambushers use actual brush cells with a clear firing angle to the route and hold their positions. They can see out of cover without requiring the player to see them first. Casting briefly reveals the caster; Oracle still reveals the red silhouette. Briar/Sion remain encounter threats rather than stationary brush sentries because their ultimates move their bodies. Normal combat casters retain their existing repositioning. ARAM keeps its existing bridge route behavior, without Oracle or Rift objectives.

Existing completed ranks and records remain intact. Changed completion requirements apply to new runs. The new opt-in review controls never award progression.

## Rendering and performance

- Yasuo E inverse-multiply layers now incorporate authored opacity into RGB, which that blend equation actually uses. Previously the fade was ignored and overlapping sprites became an opaque black trail. Subtractive layers no longer receive the generic particle-count enrichment.
- Shared feathered contact-shadow geometry grounds original champions on the terrain, follows ground height during jumps, inherits visibility and stays outside Oracle's red material replacement.
- Restrained +0.18 exposure, lower bloom and a neutral ambient/warm sun for lit objects. Original baked map/champion texture shading stays intact.
- Original unlit meshes skip redundant dynamic shadow-map passes. Lit objects retain two focused cascades.
- The same static map scene is retained across retries, champion switching and menu transitions. Arena changes still replace it.
- HUD markup only rebuilds when its contents change; minimap draws at 30 Hz, while simulation, movement and ability controls stay at 60 Hz.
- Building-animation ancestry is resolved once; unique sprite blend modes warm in the menu instead of repeatedly warming twelve similar materials.

## Verification

- Optimized Rust/WASM build passes (four pre-existing unused-code warnings).
- 53 native navigation/gameplay regressions pass.
- All Node test files pass, including new difficulty parity, every-tier completion/failure boundaries and preserved legacy Silver progress.
- Asset gate: 1,876 files, 243 packed GLBs, 1,164 emitters, 255.87 MiB; no textures reduced.
- Browser: Yasuo E frozen mid-dash has no opaque black trail; stationary brush enemy is revealed red by Oracle; Master fails after hit 3; Challenger fails after hit 1 with a finite HUD width. Profile remains Silver in non-awarding QA.

Observed on this PC, visible browser at 1304×851, DPR 1:

| Sample | Average FPS | p95 frame | Maximum frame | Frames >50 ms |
|---|---:|---:|---:|---:|
| Before rendering work, first Master encounter (5.14 s) | 66.0 | 13.4 ms | 600.2 ms | 1 |
| Final first Master encounter (4.61 s) | 71.7 | 13.5 ms | 26.8 ms | 0 |
| Final longer Copper/travel run, last 24.58 s | 73.2 | 13.4 ms | 200.1 ms | 5 |

These are small local samples, not a hardware-wide benchmark. Rare transition/effect stalls remain in the longer sample. Audio event routing and running audio context were checked, not physical speaker output. Human completion time and apex balance need player testing; no claim of professional-player skill outcomes or stutter-free performance on every device.

Screenshots are saved outside the deployment payload in `work/yasuo-e-lighting-fixed.jpg` and `work/rift-brush-lighting.jpg` relative to the workspace root.

# Project status — 2026-10-30

Latest UI follow-up (2026-10-31): Removed the home Drill Type selector; both modes use Mixed skillshots. Achievements now displays only the two tracked dodge challenges, earned training rank, total active playtime, and played champion portraits with per-champion time. Original rank and challenge assets remain unchanged. Playtime migrates retained legacy records once, tracks the simulation clock (including unfinished runs and travel, excluding pauses/menus/loading), and persists separately from the 80-record history cap. Save format v4 remains backward compatible. Progression, achievements and playtime tests pass. Local browser verification only; no public deployment.

Active product: Rift Reflex, the browser League dodge trainer. Do not modify Viva Food or Jawabli while working here.

Implemented: six mobility kits (Yasuo Q/W/E, Riven Q/E, Sylas E/W, Ekko E/R, Ahri R, Nidalee W/R); eleven selectable champions total; Flash/Ghost; level 1–18 rank gates; progressive stages; Newbie-only guides; Standard/Expert/Master with no guides; Master fake casts; original snow/normal terrain and custom Magma Bridge. Original game installation preserved.

Asset dependency audit: 1,313 files, 207 packed GLBs, 855 VFX emitters, approximately 249.74 MiB static payload, largest file 8.13 MiB. Lossless packing avoids redundant raw GLBs in dist. The audit includes multiply, palette, erosion and lookup texture dependencies.

Particle upgrade: original mobility and summoner assets, expanded incoming spell layers, custom blend/material shader, original randomized birth scale/rotation/velocity/lifetime, sampled birth colours, animated Sylas chain, full single-particle burst counts, mesh rotation and follow-offset corrections. Yasuo W and Riven Q/E were visually verified after correcting black mesh vertex RGB. Rendering remains an adapter, not original-engine parity; see README limits and docs/vfx-source evidence.

Remaining accuracy work: final shader parity; more incoming skillshots and additional mobility champions; script-level dash timing verification; Yasuo Q attack-speed scaling; original full League mechanics such as Riven shields, all offensive spells and minion AI. Do not claim 100% League fidelity or all mobility champions playable.

Release WASM and save / rules tests passed. Publication and final browser QA are recorded in the delivery receipt after deployment.

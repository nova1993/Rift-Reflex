# Exact continuation

The local current build is runnable with node serve.mjs (port 4173); private GitHub source/history is backed up. Current build mode is testing. The production Site is unchanged; do not deploy before docs/IMPLEMENTATION_CHECKLIST.md passes.

Verified local controls, UI and original pit routes are documented in docs/VERIFICATION.md; measured frame timings and screenshots are under docs/. Start from the current source, not an older arcane checkout. Preserve the initial checkpoint and Git history, supplied handoff and source-assets.

Latest user rules: a challenge level now contains Mid lane → Baron pit → Dragon pit, with cumulative hits and one result. Ashe R now counts as one normal hit and keeps its crowd control; the instant-failure rule was removed at the user’s request. Only normal pit geometry is selected; overlapping map variants remain preserved but inactive. Minions are removed from training; targeted abilities reference enemy champion casters. The first checkpoint transition, open Baron entrance, previous fatal-Ashe result (superseded) and minion-free Yasuo encounter were browser checked. Full-route success and every targeted mobility kit still need genuine gameplay verification.

Priority remaining work:
1. Resolve original particle material/geometry/phase gates. Caitlyn Q currently uses static original mesh because the animated effect rig caused a prior blackout; do not claim faithful animation. The detailed original emitter/gameplay evidence is in docs/gameplay-gap-evidence.json and docs/emitter-material-gap-evidence.json. Extended original models/audio/VFX are staged in source-assets/enemy-expanded. Sion/Briar full encounters remain disabled.
2. Resolve documented script-only timings/width semantics and fake-cast legitimacy. Root/stun persistence is implemented and browser checked; Ashe distance interpolation and nuanced champion interactions still require same-patch verification. Do not invent values or fake an uncancellable cast. Keep unsupported content unavailable.
3. Complete release QA: all objective stages, genuine promotion cycle and immediate badge, save/avatar/import/reset/migration, input/zoom/frame-rate and memory/retry matrix, deterministic replay/per-hit feedback, full fog scenarios and renderer comparison.
4. Make extraction setup portable and verify a clean static rebuild. Ninety original conversion scripts plus hashes are preserved in tools/extraction; they currently retain captured staging paths.
5. Recheck payload (254.31 MiB, only 1.69 MiB room) before any more runtime content. Converted future assets belong outside dist until ready. Avoid bulk installations/caches on the user's C drive.
6. After the release checklist passes, retain Sites project appgprj_6ae4483b5064819193effd6e4d616a60 / original domain. User requested anonymous public play and private source. Use the Sites skill source helper and native publication tools; preserve old live version 5 until the replacement is verified. A GitHub push does not deploy the Site.

No exact engine/visual parity or guaranteed training-rank improvement has been established. Do not conflate tests of helpers with complete browser/game-client verification.

Current interface: reference-matched League home/results with original Beaufort/Spiegel, gold frames, blue/cyan selections, live 3D hero and map. Home has no level/location-step selector; advanced practice champion level remains in Settings. Selected drill persists across the continuous route. Tier controls set practice duration, hit limit, pressure and dodge goal as well as challenge presets. Beginner is plain text. Original selected-tier crest sits before the chevron; earned profile rank remains separate.

Achievements: 340 exact installed-client challenge definitions, original token PNGs for Near-Hit and The Jukes, searchable by category/status. Only those two have local trainer-adapted counters; other challenges are catalogue entries, not fake awards. Clean misses are counted as the projectile passes the player; blocks/cancelled casts are excluded. Local counters persist/export in existing isolated profile saves. No Riot account synchronization or official awards.

# Focused achievements and simplified training menu — 2026-10-31

- Removed Drill Type from home; the engine input fixes Mixed for Challenges and Practice Lab.
- Achievements displays only the two tracked dodge challenges, real earned training rank, total playtime, and played champions with per-champion time. Original League portraits, challenge tokens and rank assets are reused; Beginner stays plain text.
- Existing retained records seed legacy playtime once. The simulation clock adds active travel/combat time, including unfinished sessions. Menus, pauses and loading do not advance the clock. Totals survive record-history trimming and v4 save export/import.
- Passed `node tests/playtime.test.mjs`, `node tests/achievements.test.mjs`, `node tests/progression.test.mjs`, JavaScript syntax and diff checks.
- Browser: home selector absent, Start Training launches practice, Escape pauses, Training Menu returns home. A 28-second Caitlyn session changed total playtime from 7m33s to 8m01s and Caitlyn from 1m48s to 2m16s; both persisted across reload. No completed result was required.
- Browser: all displayed portraits/tokens loaded and no console warnings/errors after the final reload. Screenshots: `home-no-drill.png`, `achievements-dodging.png`.
- Local preview only. No public deployment or changes to engine/WASM/assets.

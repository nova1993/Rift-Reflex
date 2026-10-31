# Ranked lobby reference implementation — 2026-10-31

## Implemented

- Reference composition: horizontal Play/Champions/Achievements/Records/Settings navigation, left training panel, existing live 3D preview on the right, two-row champion paging, bottom Start Training.
- Existing Beaufort and Spiegel fonts, navy/ivory/cyan/gold styling. Original champion portraits, ability icons, rank emblems and client profile wings. No flattened reference backdrop or generated rank emblems.
- Challenges is the sole mode. Practice Lab and Infinite remain absent. Co-op stays completely gray, disabled and labelled Coming Soon.
- All eleven playable champions remain reachable. The first eight follow the supplied image's presentation; Sylas, Jayce and Viktor are on page two. Catalogue still sorts by dodge difficulty. Internal champion IDs, rigs, map, gameplay, animations and camera controls are unchanged.
- All eleven existing tiers remain: Beginner, Iron, Bronze, Silver, Gold, Platinum, Emerald, Diamond, Master, Grandmaster, Challenger. Beginner has no emblem. First tier available initially; the existing completion rules unlock one next tier. Completed ranks show checkmarks, current rank stays highlighted, locked ranks use dim original emblems and padlocks. Clicking a lock explains the preceding requirement without changing selection. The final rank has its own completion copy.
- Selected statistics come from the existing TIMES/LIMITS/RATES arrays. Rank browsing never changes earned profile rank. Start commands also pass a central availability gate, in addition to the existing Rust gate and result validation.
- Save schema and completion requirements are unchanged. Existing profile progress, records, preferences and avatar are retained. The menu initially selects the earned available tier.
- Desktop profiles use a ranked banner and original wings surrounding the avatar. Tablet uses a compact crest/name/rank above the navigation. Focus, hover, selected, pressed and disabled states remain available.

## Original artwork provenance

Source installation: `C:/Riot Games/League of Legends/Plugins/rcp-fe-lol-static-assets/assets.wad`.
Original paths: `plugins/rcp-fe-lol-static-assets/global/default/images/ranked-emblem/wings/wings_RANK.png`.
The ten original wings were cropped to their alpha bounds, resized to fit 384×384 and encoded as WebP quality 88. The artwork was not redrawn. Original file hashes and portrait placement metadata are in `dist/profile-crest-assets.mjs`; reproducible packing is in `tools/extraction/pack-profile-crests.py`. Existing original tier emblems remain in `dist/assets/ui-original/ranks`.

## Verification

- JavaScript syntax: trainer.js, trainer-shell.mjs, lobby-ranks.mjs pass.
- Node suites: lobby-ranks, progression, result-rank, trainer-save pass. New coverage exercises all eleven sequential promotions, failed/partial runs, locked-tier result rejection, replay completion, final mastery, save reload/import, legacy Silver progress and original crest files. Completion/reload fixtures use isolated in-memory storage, not the player's save.
- Browser: completed Iron/Bronze selection updated statistics; earned Silver remained unchanged. Gold inspection rejected selection and showed the Silver requirement. All Ranks exposed all eleven tiers; Challenger inspection showed the Grandmaster requirement. Riven/Sylas/Jinx switching and both champion pages worked. Summoner's Rift/Howling Abyss selection worked; Magma remained disabled. Settings summoner swap updated the displayed keys and was restored. Achievements/Records/Settings navigation worked.
- Start Training launched a live Silver/Jinx/Rift session with the six-hit allowance and full three-location route. Mid progressed to Baron during the smoke test. Returned to menu without granting a completion. Reload retained the real Silver profile and Jinx selection.
- Screenshots inspected against the user's reference at exactly 1920×1080 and 1366×768. Corrected the overflowing Start button, clipped rank names, emblem scale and tablet profile/navigation overlap. Additional 768×1024 check confirmed no horizontal overflow and keyboard access to all training controls/Start Training after scrolling.
- Final browser error log was empty.
- Asset gate: 1,875 files, 243 packed GLBs, 1,164 emitters, 255.82 MiB, largest file 8.31 MiB. Remains below the existing 256 MiB budget.
- Frontend-only change; existing compiled WASM retained. No unnecessary engine rebuild.

Proof: `qa/ranked-lobby-1920.jpg`, `qa/ranked-lobby-1366.jpg`, `qa/ranked-lobby-tablet.jpg`.

## Limits

No new full winning run was manually played; completion/unlocking was checked with actual progression functions and validated full-route fixtures. Physical tablet input, sound quality, FPS and overall gameplay balance were not newly certified by this UI change. Original current-client rank art intentionally differs from the screenshot's rendered artwork. Local browser saves remain local, not server-authoritative ranks. Arena asset decoding briefly stalls UI on a cold map switch; this pre-existing loading path was not redesigned. Public hosting unchanged; this is local preview/private source work.

## Sizing correction

Removed the selected-rank 1.6× transform that clipped the emblem in taller windows. Rank artwork now fits its own padded box. Champion cards are capped at 96 design pixels wide with compact rows, and portrait images use contain instead of cover so faces are not cropped. Verified at the actual 1252×851 window and 1366×768, with Riven/Jinx selection and no browser errors. Proof: `qa/rank-portrait-sizing.jpg`. CSS-only change; no gameplay or save changes.

# ARAM Arena — 2 November 2026

Choose **ARAM** beside Challenges. This is a separate dodge-and-combat survival mode on the existing original Howling Abyss scene. The reference was Level Legendary's skillshot trainer; no code, map or artwork was copied from that site.

## Implemented

- Right-click a visible caster to chase and autoattack; click the ground to move and cancel targeting; S stops. Casters have three training health points, respawn after four seconds, and restore one player health when defeated.
- Easy shows cast guides; Hard hides them and adds stronger aim/cadence and a score multiplier. Starting health choices are 1, 3 and 5. Pressure increases over time; new incoming spell families join every 30 seconds, up to the reference trainer's nine variants. Close dodges build a capped multiplier, reset by a hit.
- Existing eleven champions remain selectable. Ezreal is the twelfth, with original model, seven animation clips, HUD icons and Q/W/E/R/basic-attack effects extracted from the installed client. Q hits refund 1.5 seconds from champion cooldowns, W marks/detonates, E has a 0.25-second windup and 475-unit blink, and R pierces casters. Shared Arcane Shift is also available in ranked Challenges. Native cooldown arrays are recorded in `aram-assets.json`.
- Extra offensive slots in ARAM: Caitlyn Q, Jinx W/R, Jayce Q and Ekko Q. Existing mobility, Flash/Ghost, Yasuo Q/E/W and movement stay shared with Challenges.
- Separate best scores per difficulty/health and saved run history. Mastery XP rewards survival, kills, dodges and close dodges. Five milestone titles can be earned/equipped; they grant no combat advantage. No ARAM result promotes challenge rank. Existing scores/profile data are retained.
- No river/pit objectives or Oracle Lens in ARAM. Focus loss now pauses idempotently: blur plus visibility events cannot accidentally resume a run.

## Verification

- Release WASM build passes. All 14 Node test files pass, including asset dependencies, rank isolation, save validation, rewards, duplicate protection and existing progression checks.
- Navigation/rules harness: 57 tests pass, including new bounded health/healing, near-miss detection, multiplier caps and escalating roster checks.
- Local browser: original Ezreal preview, Easy/Hard launches, right-click targeting, Arcane Shift cooldown/movement, autoattack kill, original Q/W/R casts, caster death, health recovery, pause freeze, retry, result/history, XP/title persistence after reload and unchanged Silver challenge rank checked.
- Laptop layout overlap found and corrected. Final screenshots at 1366×768 and 1920×1080 are retained outside the hosted bundle.

## Limits

This is an adapted trainer, not full League combat. Damage uses three-point caster health; several champions retain mobility-focused kits. Some existing melee basic attacks reuse a cast animation, and Ahri's basic bolt reuses her original R bolt. Ezreal's original W/E/R audio is not integrated; supported incoming cues and existing matching offensive cues are retained. Speaker output, physical tablet input and long-session balance were not benchmarked. Local mastery is not a secure multiplayer leaderboard. Earlier ARAM test records are retained but are not retroactively granted XP.

Deployment target remains Cloudflare Pages, not the older Sites deployment. The bundle is about 257.1 MiB with a largest file of 8.36 MiB; every file is below Pages' 25 MiB limit. The asset gate now uses a 320 MiB project budget rather than the former Sites archive limit.

## Public release — 3 November 2026

Game commit `1c8a2bb` is published at https://rift-reflex.pages.dev/ (deployment `b50de801`). The public ARAM UI, reward module, stylesheet and asset manifest match the committed files. A fresh public startup completed without browser errors; the first original-asset download is substantial. Local saves and the public-domain profile remain independent.

The earlier obstructed preview did not recur in a fresh session resized from laptop to desktop and back. That does not establish a root-cause fix for every camera orbit; no unrelated camera change was made.

Public first-launch testing exposed an invisible wait for audio preparation. Start now displays sound-loading progress, blocks duplicate launches, times out after 30 seconds and offers retry or starting without sound. Loaded clips are reused. The audio test covers concurrent preparation, progress, cache reuse and recovery from a suspended audio context.

The startup correction is deployed as `5ad78c0` / `dfef1c48`; both changed public scripts match local hashes. Public-browser verification then completed: Hard/5 HP launch, visible sound progress, Ezreal E, targeted attacks, one caster defeated, pause/resume, a 487-point result, 24 XP awarded, First Blood unlocked/equipped and the earned account rank still Iron. No browser error entries were reported. The previous run's separate score and XP also survived a reload.


## Reference spell correction - 3 November 2026

Map ownership: Challenges always selects Summoner's Rift; ARAM always selects Howling Abyss. Switching modes and restoring a saved mode synchronize the preview, minimap and launch input. The independent map selector is removed; existing ranked progress and ARAM mastery saves are retained.

ARAM now uses Lux Q/R, Morgana Q, Nidalee Q, Ashe W, Blitzcrank Q, Xerath W/R and Veigar W. The former Jinx/Caitlyn/Jayce/Ashe-R/Sion/Briar pool remains in ranked Challenges. Lux/Morgana/Nidalee start the arena; the remaining patterns join every 30 seconds.

- Original installed-client models, animation clips, 25 particle systems and 18 additional Wwise sound events. Existing Lux/Ashe animation indices are preserved.
- Ashe Volley has nine separate arrows, individual Wind Wall blocking and one scored threat. Easy guides show all nine lanes.
- Ground strikes commit to a fixed target, keep native warning effects on Hard, then resolve once. Lux R is an instant segment after its charge, with original beam textures stretched between explicit endpoints. Ground strikes and beams bypass Wind Wall.
- Blitzcrank pulls on contact. Ashe Volley and Xerath W slow rather than root. Sound burst events survive immediate threat cleanup.
- Xerath W joins ranked Silver and above; R joins Master and above. Locked-rank/save behavior is unchanged.
- ARAM Wall_of_Grass primitives now use green tint rather than wind-animation weights as color. Original texture, mesh, UVs and all other map materials are retained.

Limits: this remains a browser adaptation, not Riot's renderer/server simulation. Lux uses the supported original beam layers; distortion and bone-bound endpoint layers are omitted. Xerath R uses individual training shots rather than the complete champion channel/ammo system. Exact shader parity, physical speaker output and long-term balance are not established. Source manifests and repeatable brush correction are included in the repository.


Final correction checks: 62 native regression tests and all 15 Node test files pass; release WASM build succeeds. The browser review exercised Lux R, Xerath W/R, Veigar W and Blitzcrank Q with original audio loaded. An incorrectly oriented Volley follow-root found during visual review was corrected and covered across 16 firing headings. ARAM grass is green; the original non-grass geometry/textures remain unchanged. Public deployment and final browser checks are recorded separately after publication.

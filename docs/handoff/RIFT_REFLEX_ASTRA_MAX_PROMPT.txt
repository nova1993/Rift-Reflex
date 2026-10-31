# RIFT REFLEX — Final Astra Max implementation prompt

Prepared 31 October 2026. Read this entire brief and its supplied references before implementation. This is an instruction to improve an existing project through a working, tested browser release, not merely to propose a plan.

## 1. Your role and outcome

Act as an experienced real-time game engineer, technical artist, UI designer, training-game designer and League player. Own routine implementation decisions. Build RIFT REFLEX into a free browser dodge and movement trainer with faithful League visuals, movement, spell behavior and audio. Train accurate clicks, short sidesteps, threat recognition, route choices and use of defensive mobility. Do not promise that training guarantees Master rank in League.

Improve the existing project at https://arcane-survivors-em.magicboxdz.chatgpt.site/. Preserve working systems and assets; inspect before replacing anything. The user particularly likes the existing animated 3D champion/map presentation. The main failures reported are a cramped movement area, too few enemy champions and skillshots, weak animation/particles/impact effects, and missing ultimate warning sounds.

The deliverable is a functioning static website with game simulation in the browser. Visitors play free without registration, a League installation, an API key, a paid subscription or a local helper. Development-time extraction/conversion may use local tools. Use the original supplied UI references, not your own unrelated design.

## 2. Open the correct project and establish facts

- Read applicable repository instructions, inspect source, assets, package/build files, current renderer, navigation, collision, input, sound and saved-state logic. Record a short baseline and reproduce the reported movement boundary.
- The existing Sites project was identified as `appgprj_6ae4483b5064819193effd6e4d616a60`, title Arcane Survivors. Reuse this identity if working through Sites. Its last inspected metadata and captured page mention Rust / Bevy / WebGPU; this is a clue, not a source-code audit or an instruction to rewrite the stack.
- Locate the actual project checkout and the user's installed League directory in the execution environment. No Windows installation path or GitHub owner was supplied. Do not invent either or assume a cloud executor can access the user's Windows drive. If either source is unavailable after discovery, ask one concise question for the missing path/access, while progressing independent work.
- Read `DISCUSSION_AND_DECISIONS.md`, `RESEARCH_NOTES.md`, and `references/REFERENCE_INDEX.md` when supplied. This prompt is self-contained for behavior; attach the reference images for visual fidelity.
- Pin a single reference League patch based on the assets actually available. Record patch, asset provenance, converter versions, hashes and evidence for gameplay values. Do not combine convenient values from different patches without disclosure.
- Keep a requirement checklist with implementation and verification status. Treat every future/disabled item honestly.

## 3. Original assets and conversion

The user explicitly requests ORIGINAL League assets: champion and map meshes, textures, skeletons, animations, particle resources, spell effects, ability icons, rank emblems, cursor/click effects and sounds. They state they are a League developer and authorize this work. Record that as user-provided authorization; do not claim independent verification or invent licensing paperwork. Keep any supplied notices and third-party tool licenses.

Do not replace League champions or spells with AI-generated artwork, generic characters, primitive stand-ins or newly invented effects. Custom work is appropriate for the RR logo, Beginner badge, trainer controls and alert ornamentation. The generated boss-alert concept is a layout reference only; use original Baron/dragon portraits for production.

Use a reproducible, read-only extraction pipeline. Leave the installed game intact; write copied/extracted material only into project-owned staging. Do not change Windows folder permissions, install game modifications, attach to game processes or interact with anti-cheat. Verify tools against their maintainers' documentation before downloading or running them; do not guess commands or execute uninspected remote installer scripts.

Research starting points, checked during this handoff:

- https://github.com/LeagueToolkit/wadtools — archive listing/extraction candidate.
- https://github.com/RitoShark/Aventurine-League-Tools — mesh/skeleton/animation import candidate.
- https://github.com/LeagueToolkit/awesome-league — format and tooling index; evaluate the linked converters against the installed patch.
- https://developer.riotgames.com/docs/lol — versioned roster/data/image assets; not a complete runtime or particle pipeline.

First prove an end-to-end conversion of one existing playable champion, idle/run/cast animations, a map region and one representative spell with its sound and particles. Then batch the supported asset families. Preserve source units, bones, attachment points, UVs, animation events, alpha and color interpretation. Avoid foot sliding and moving the character twice through both root motion and gameplay translation.

Meshes/animations and VFX are different conversion problems. Implement the required browser material/shader/particle behavior using original source resources and parameters. A glTF export alone does not prove faithful spell effects. Verify emitters, lifetime, trajectories, trails, blend modes, impact timing and sound events. Unsupported effects must be listed with their exact blocker and reproduction evidence. Keep affected content unavailable until resolved; ask before any visual substitution. Continue unrelated authorized work.

Preserve raw-to-converted mappings and scripts. Package only required runtime assets for visitors. Keep unused installation files and bulk archives out of the web bundle. Reuse already extracted assets after checking their origin and compatibility.

## 4. Movement, camera and click feedback — highest priority

Match the selected League patch's actual behavior through measurement and comparison. Do not infer mechanics merely from animation or add cinematic acceleration/turn delays that change dodge outcomes.

- Right-click sends a move destination; held right-click issues updated destinations at a measured, configurable cadence. Latest command takes precedence. S stops. Verify short rapid clicks, zigzags, reversals and stopping at close targets.
- Use one consistent world scale for movement speed, range, collision radius and map navigation. Repath around terrain; resolve invalid destinations to a reachable location without teleporting. Audit whether the current small arena comes from input projection, navigation bounds, clamping or collision, then fix the actual cause.
- Separate visual facing/animation blending from authoritative movement and hit testing. Movement must remain responsive even during animation transitions, subject to authentic cast/movement restrictions.
- Add a CLICKABLE CAMERA LOCK BUTTON near the minimap, using original locked/unlocked icons and their appropriate active/hover states. Clicking toggles lock; the icon and actual camera behavior stay synchronized. Y toggles by default, Space temporarily follows/recenters as verified against League, with configurable bindings.
- Support locked follow, unlocked camera, edge scrolling, minimap camera interaction and bounded wheel zoom. Define and test Space release behavior in both lock modes. Preserve the chosen mode between visits.
- Use the original League cursor/move-command indicator/click ring and timing, with correct screen-to-world placement, hotspot and scaling. Camera icons, move icons and click feedback must visually match the selected reference patch.
- Offer camera sensitivity, edge-scroll speed, cursor size and HUD scale. Handle different aspect ratios, display scaling and fullscreen. Avoid UI clicks also issuing ground movement, right-click browser menus on the play canvas, and stuck movement after lost focus.
- Pause when the tab loses visibility/focus during a solo session; clear held inputs and provide a brief safe resume countdown. Never simulate a burst of missed time on return.

Validate against short reference sequences: start/stop, ten alternating close clicks, long click around an obstacle, rapid turn, held-right-click steering, camera pan while clicking, Flash near terrain, and supported champion mobility. Publish measured differences, not an unsupported claim of perfect parity.

## 5. Map, enemies, skillshots and audio

Build a real navigable map with substantial connected room to move. Summoner's Rift must allow lane/river travel and access to dragon and Baron pits with matching terrain collision. Use map bounds and terrain, not the current artificial circle around the champion. Camera framing and minimap should reflect the player's actual position. Additional arenas shown in the UI must work or be clearly disabled as Coming Soon; Magma Bridge is a custom concept, not a source of invented League assets.

Replace repetitive stationary launchers as the main experience with animated enemy champions that position, cast and recover. Include a broad spell catalogue instead of reskinning one projectile. Build data-driven support for line projectiles, cones, delayed areas, returning shots, collision-limited hooks, persistent zones, charged casts, multi-phase attacks and champion charges.

Candidate first enemy pack: Lux, Morgana, Ezreal, Blitzcrank, Thresh, Ahri, Ashe, Jinx, Xerath, Vel'Koz, Sion and Briar. Verify exact relevant abilities and patch values before implementing; do not pretend every ability from these champions is a dodgeable skillshot. Preserve existing working enemies. Aim to finish this varied pack, including Sion/Briar warning scenarios; explicitly report any uncompleted content.

Each supported spell needs verified windup, aim-lock rules, origin, attachment, speed/acceleration, range, geometry, radius, terrain/unit collision, crowd control, persistence, multi-hit rules, animation and audio. Use swept collision for fast objects. Avoid frame-rate-dependent misses and accidental duplicate hits. Model Sion's charge as champion movement with its own steering/collision rules and Briar's initial missile and subsequent phases separately, after verification.

Keep actual spell characteristics stable across ranked difficulties. Increase challenge through encounter timing, available space, enemy positions, varied aim, combinations and concurrency. Respect the selected encounter's declared cooldown rules; normal progression uses normal patch values. If rapid-repeat lab drills reset cooldowns, label them assisted practice and exclude their results from progression.

Aim must be plausible: mix current-position aim, bounded prediction and deliberately varied decisions. Commit direction at the spell's real decision point. Straight shots must not track the latest click after launch. The enemy decision system must not read future input.

Play original Sion/Briar ultimate cues and other key cast/travel/impact sounds at the correct phase, including global versus positional behavior where verified. Unlock audio from the player's Start interaction, preload/decode required cues, prioritize threats over ambience and bound simultaneous voices. Add Master / Effects / Voices / Music controls and a sound test. Do not hide a failed audio load behind an enabled-looking control.

## 6. Fog of war and fair encounter design

Implement consistent terrain/vision rules, hidden enemies and minimap visibility. Visible terrain decoration is not evidence an enemy should be revealed. Attacks from fog are a deliberate training feature, not invisible damage.

- Build explicitly authored ambush situations. Enemy knowledge can use last known position and declared scripted targeting; document which scenario uses which.
- Preserve authentic visual and audio reveal rules where verified. Beginner/assisted drills may add direction warnings. Standard advanced challenges use authentic cues rather than mandatory extra warnings that teach incorrect timing.
- Spawn and schedule enemies far enough away to allow the intended reaction opportunity. Threats must not materialize on the player or attack during loading/resume.
- Design encounters with a feasible response for the current movement speed, terrain and available cooldowns. Validate difficult overlaps with reachable-path checks plus human/browser playtesting; never claim a solver proves all scenarios fair.
- Increase pressure within a stage through paced phases: introduction, combination, climax, then clear completion. Add brief recovery beats. Avoid unreadable permanent projectile saturation or CC chains with no available counterplay.

## 7. Champion catalogue and abilities

Display ALL champions from the pinned roster with original portraits, names and search/filtering. Separate selectable player champions from enemy-spell support. A champion can provide an enemy spell without having a complete playable kit.

Finished champions are selectable and have a live 3D preview. Unfinished champions are greyed out, visibly labelled Coming Soon, inaccessible by click/keyboard/deep link/saved selection, and do not trigger large model downloads. Add a manifest so future releases can enable a champion only after its required assets, behavior and checks pass. Do not enable the whole roster merely because portraits exist.

Keep every currently working player champion. Prioritize Ekko and the reference roster (Caitlyn, Vi, Yasuo, Riven, Ahri, Sylas, Nidalee) as subsequent tested additions; let verified implementation readiness decide what ships enabled. Preserve original idle/run/cast animations in preview and gameplay. Describe exactly which abilities are supported. For mechanics requiring a target, terrain or historical positions, provide those real conditions; do not simplify them into a generic dash under the original name.

Support appropriate movement/defensive abilities, charges, cast modes, cooldowns and cancellation rules. Use Q/W/E/R and two configurable D/F summoner slots, with Flash and Ghost available and swappable. Unsupported buttons remain disabled with a clear explanation. Keep champion level/ability level consistent and explicit. Ranked stages use a controlled preset (default level 6 with documented spell ranks and no arbitrary item modifiers); the practice lab may vary level and settings. Do not silently level up halfway through a benchmark and change the comparison.

## 8. Modes, stages, ranks and progression

Provide a quick start, a focused practice lab, progression challenges and Records. Keep Precision / Mixed / Crossfire drill choices from the references where they make sense. A short optional baseline test can recommend a starting practice drill; it does not award ranks or skip progression.

Tier order: Beginner, Iron, Bronze, Silver, Gold, Platinum, Emerald, Diamond, Master, Grandmaster, Challenger. Use ORIGINAL correct League emblems for the ten named ranks and a custom Beginner badge. Use a coherent emblem set from the reference patch; do not substitute generic medal shapes or invented Roman divisions.

There are three stages per tier: focused technique, mixed/crossfire, and an objective finale. EVERY stage includes a clear location challenge; early ones use a simple nearby lane/river marker, later ones involve dragon/Baron entry, crossfire and escapes. The finale emphasizes a pit challenge. All pass requirements are shown before play.

Initial tuning defaults below are design proposals, not measured League facts. Store them as editable data and adjust after playtesting while keeping tier difficulty increasing. Duration is active encounter time; travel/setup is a separately timed reachable objective, not time spent failing because the destination is too distant.

| Tier played | Active time per stage | Maximum counted hits | Minimum qualified dodge rate | Maximum concurrent major threats |
|---|---:|---:|---:|---:|
| Beginner | 60 s | 8 | 60% | 1 |
| Iron | 60 s | 7 | 65% | 1 |
| Bronze | 60 s | 6 | 70% | 2 |
| Silver | 75 s | 6 | 75% | 2 |
| Gold | 75 s | 5 | 80% | 2 |
| Platinum | 90 s | 5 | 82% | 3 |
| Emerald | 90 s | 4 | 85% | 3 |
| Diamond | 90 s | 4 | 88% | 3 |
| Master | 105 s | 3 | 90% | 4 |
| Grandmaster | 105 s | 3 | 92% | 4 |
| Challenger | 120 s | 2 | 95% | 4 |

Count distinct attack events with per-spell multi-hit policies, not every particle or damage tick. Exceeding the maximum hit allowance fails (a limit of 5 allows 5, fails on 6). Pass requires all objectives, full encounter completion, hit allowance and dodge-rate target, plus a minimum number of eligible threats. A missed objective deadline fails with a clear reason. Do not count unrelated projectiles as successful dodges. Retry the failed stage immediately; preserve already completed stages within the tier. Validate that each stage can generate its required number of eligible threats within its time and cooldown budget. Prevent camping outside the encounter from earning a pass; do not restore the old restrictive walking circle as the solution.

Beginner is the initial earned badge. Clearing its three stages earns Iron and unlocks Iron challenges. Clearing Iron earns Bronze, and so on; clearing Grandmaster earns Challenger. Completing Challenger marks Challenger mastered without creating another tier. Clearly distinguish the tier being played from the rank earned on completion.

Implement two build/config modes:

1. TESTING (current delivery): every tier selectable, unmistakable testing label. Selecting or clearing a test tier never updates earned rank or progression records. Use an isolated test save namespace.
2. RELEASE: fresh users have only Beginner unlocked for progression. Subsequent tiers unlock sequentially. Offer a separate isolated release-preview profile during QA so real promotion can be tested without corrupting the user's save.

Keep practice on completed/unlocked content free. No daily limit or monetized unlock. Training rank is a local achievement and is not a synchronized or verified League account rank. Local saves are user-editable; do not claim secure competitive rankings or add a fake global leaderboard. Gate promotion in the simulation/result logic, not only disabled UI. Ranked presets are fixed for a run; assistance or custom cooldown changes place the run in practice. Use several validated encounter variations so ranks measure transferable responses rather than memorizing one repeated script.

## 9. Per-stage objectives and the approved top-center alert

Examples: reach the dragon pit and survive a timed sequence; enter Baron pit and dodge fog-origin attacks; cross a river choke; escape a marked area after a cast; reach a safe marker using a short path. Calculate travel allowance from a reachable route and movement speed plus a margin. Vary objectives by tier and map without forcing excessive empty walking.

Use the provided circular gold alert reference. At the TOP CENTER show ONE compact circular Baron/dragon icon when the objective arrives, with gold ornamentation, original boss portrait, short instruction and a BOLD live countdown beneath the circle. Replace the reference's central `400 / of 3000` numbers with the portrait. Numbers are allowed in the countdown outside the portrait.

The overlay has ALPHA TRANSPARENCY: no solid rectangular background or backdrop. Use transparent image edges, crisp text with a subtle shadow, and restrained highlights. Suggested desktop sizes: approximately 80–110 px portrait and 28–36 px timer; adjust against the actual viewport. The generated concept sheet's oversized side-by-side composition and header are not the in-game layout.

Animate a short fade/scale arrival, play an appropriate cue, then keep a compact active state. Show a minimap destination marker and useful directional guidance. Clearly label travel and survival phases; reset the displayed countdown only on an explicit phase change. Show warning state in the final seconds with text/shape as well as color, and then success/failure feedback. Timer uses simulation time and respects pause. Cancel stale alerts on retry or exit. Noninteractive decoration must not intercept movement clicks. Test visibility of incoming attacks beneath the alert.

## 10. UI, identity and player profile

Rename user-facing branding to RIFT REFLEX. Create a custom gold/cyan RR emblem replacing the League L logo in header, loading screen and favicon. Retain accurate original League icons for game controls and assets where requested.

Follow the two supplied UI mockups: deep navy surfaces, fine gold edging/type, cyan selection/hover highlights, restrained animation and generous usable space. Use the Vi composition as the main Home/Training layout: slim left navigation, large live 3D champion/map scene with name and abilities, bottom portrait selection, right training setup panel and prominent Start Training. Use the Caitlyn arena-card composition for arena selection. This combines both references without duplicating two conflicting full-screen menus.

Replace static character artwork in those mockups with the existing live animated 3D presentation. Preserve accurate map detail. Support hover/focus/selected/disabled states, readable text and 1366×768, 1920×1080 and wide desktop layouts. Menus should resize for smaller screens; keyboard/mouse desktop play is the release target, and touch-only users should receive a useful compatibility message rather than unusable controls.

During play, provide a compact League-style HUD: ability icons and cooldowns, resource/health information relevant to implemented mechanics, minimap, camera lock control, tier/objective status and unobtrusive training statistics. Remove debug slogans, duplicate help paragraphs and large obstructive stats panels. Do not mislabel the training hit allowance as real League HP. Keep help available through a small control or pause screen.

At Home top-right, show an editable display name, default avatar with optional local image upload, and the highest EARNED rank emblem. The rank emblem updates immediately on legitimate promotion and persists on refresh. Only clicking the RANK EMBLEM opens the profile page/panel inspired by the supplied profile reference. Clicking the name edits it; avatar actions only change the avatar. Provide keyboard access and a clear close/back path.

The profile shows actual training rank, progress, best drills, recent sessions and supported champion training stats. Avoid fabricated honor/mastery/trophies copied from the reference's labels. The user permits a minimal fallback of name editor plus accurate rank icon only if the expanded profile is genuinely blocked; local static storage is not itself a reason to omit the panel.

Validate and resize uploaded avatar images, restrict file types/size, render the display name as plain text, and handle failed storage gracefully. Do not add account registration or require a real League identity.

## 11. Useful feedback and saving

Define metrics before implementing them. A qualified threat must be selected by a consistent pre-outcome rule (for example, it threatens the player's then-position or predicted continuation). Test that distant harmless shots cannot inflate dodge rate. Record hits, eligible threats avoided, streaks and spell-specific errors. Distinguish avoided-by-movement from avoided-by-ability where possible. More clicks alone never mean better performance.

Measure reaction time only from an available visual/audio cue to a relevant response, and label it as an estimate. Do not penalize a silent or hidden cue that was never available. Movement efficiency should compare against a feasible safe route, or be labelled a proxy rather than a proven optimum.

Keep a bounded rolling replay buffer with inputs, positions and spell events. Offer a short replay after a hit or after the stage, showing real hitboxes, movement path and useful correction. Do not interrupt every live hit with a forced pause. Provide one clear training suggestion based on observed mistakes, and an optional 5-minute practice sequence with rest/retry control. Group comparable records by patch, champion, drill, tier and assistance/preset settings; do not imply a high-mobility assisted score is equivalent to an unassisted movement-only score.

Save name, avatar, settings, earned rank, completed stages, bests and recent session records locally with a versioned schema. Use IndexedDB for larger data and appropriate small preference storage. Export/import a validated save file, confirm reset, handle malformed files, quota errors, interrupted writes and older schema migration. Never import test-mode achievements into release progression. Clarify that saves belong to this browser/origin; offer export before any domain migration.

## 12. Runtime and performance requirements

Retain the current technology if it can meet the goals. Choose targeted fixes before a rewrite. Separate simulation, rendering, input, audio, scenarios and persistence through clear module boundaries; avoid per-frame UI framework rerenders.

Use a fixed simulation timestep with bounded catch-up and render interpolation, timestamped input and continuous collision. Validate equivalent outcomes at 30, 60, 120 and 144 rendered FPS. Keep collision reliable during frame drops. Use deterministic seeds/event recording for reproducible tests; do not promise identical cross-platform floating point results without proving them.

Target 60 FPS at 1080p on documented reference hardware, with optional higher refresh rates. Record device/browser/quality settings and p50/p95/p99 frame times in a representative busy encounter. Aim for p95 around the 16.7 ms frame budget and p99 below 33.3 ms; treat these as targets to measure, not already achieved results. Avoid recurring stalls and unbounded memory growth. If target hardware is unavailable, disclose what was actually tested.

Use selective loading, texture/mesh compression where compatible, bounded particle pools, culling, sensible LOD, batched draw calls and event reuse. Keep critical missile silhouettes and cues legible on Low. Loading must expose progress/retry and preload the next encounter before its timer starts. Fetch portrait metadata without downloading every champion model.

Measure cold/warm startup, downloaded bytes, asset decode/upload stalls and memory after repeated retries and champion changes. Use content hashes/versioned manifests to prevent mixed old/new assets. Test deployment MIME types, relative URLs, caching and actual WASM/asset delivery. If WebGPU is required, detect support and provide a clear route for unsupported devices; offer a fallback only if implemented and verified. Do not silently ship a broken renderer.

No runtime paid AI calls, backend account system or database is needed. Free to players does not mean hosting/LFS bandwidth is automatically unlimited; verify current limits before deployment and never incur paid usage without approval.

## 13. Implementation order and scope discipline

1. Audit existing project, reference images, actual installation access and source patch; checkpoint the current working state.
2. Prove original asset/model/animation/VFX/audio pipeline on a complete small example.
3. Fix movement space, pathfinding, click feedback, camera lock/unlock and input responsiveness.
4. Implement spell simulation and a varied enemy pack, authentic cues, fog encounters and objective navigation.
5. Apply the reference UI and live 3D previews, RR identity, full roster with disabled upcoming champions, rank/profile and transparent boss alert.
6. Implement stages, testing/release modes, earned promotion, feedback/replay and save import/export.
7. Optimize, run meaningful automated checks and browser playtests, fix observed issues, then prepare the static deployment and private GitHub source.

Complete the enabled core experience; do not stop at a landing page, static mockup or plan. Incremental champion delivery is explicitly allowed, but disabled champions do not justify dropping core movement, objective, rank, audio or camera features. Work efficiently and checkpoint between phases. Use tools already available; avoid repeated broad scans, excessive generated imagery, redundant tests and long progress essays. Ask only for true blockers, conflicting destructive changes or unapproved costs. If a visible usage meter approaches 90%, save a runnable checkpoint and exact continuation instructions; never invent a remaining-credit estimate.

## 14. GitHub, public play and handoff

As part of executing THIS final prompt, create a NEW PRIVATE GitHub repository named `Rift-Reflex` in the user's verified account. Creation was deliberately deferred to this execution step. Discover authentication/account first. Verify private visibility before uploading. If that exact repo already exists, inspect and confirm its identity rather than overwriting unrelated work. Never include secrets or game/account credentials.

Commit source, required authorized project assets, conversion scripts, manifests, dependency lockfiles, tests, supplied references, this brief, discussion record and build/deployment instructions. Use Git LFS for eligible large binary assets after checking current quota and hosting compatibility. Exclude dependencies, caches, unrelated files and the entire installed game. A web build must contain actual assets, not unresolved LFS pointer files. Preserve existing history where available; do not force-push over user work. Verify a clean checkout can reproduce the build.

The source repo stays private; the playable website is intended to be public and free. Verify the existing host's access settings and the public build using an unsigned/anonymous visit. Publish only after the release checklist passes; follow the host's native authorization requirements. The current testing build may expose all tiers with a Testing label and no earned progression. Keep release gating ready and document the exact switch; never silently turn test results into earned ranks. Preserve the original working deployment until the replacement is verified. Do not invent a new domain or delete the old Site.

Deliver: working URL; private repo URL and commit; supported champion/spell list; test/release mode status; source/build instructions; measured verification report; explicit known limitations and next champion additions. State which original effects remain blocked. If access prevents a deployment/push, finish and package local work and report that precise remaining step rather than claiming publication.

## 15. Acceptance checklist — verify before calling it complete

- [ ] Existing project preserved and source/patch/build identified; no blind stack rewrite.
- [ ] Required original assets render with correct animation/material/audio; unsupported items are reported, not substituted.
- [ ] Player can navigate beyond the old circle and reach river, dragon and Baron areas with collision/pathfinding.
- [ ] Right-click, hold, S, rapid reversals and accurate click markers work at supported resolutions and frame rates.
- [ ] Clickable camera-lock icon, Y, Space, unlocked panning, minimap and zoom all agree; UI clicks never issue unintended movement.
- [ ] Varied enemy champions/spells work; Sion and Briar warning scenarios are verified or explicitly recorded as blockers.
- [ ] Hitboxes, cast commitment, projectile motion and audio phases are tested; fog challenges have intentional playable responses.
- [ ] Every stage has an objective; top-center circular boss portrait uses alpha, a bold external timer and clear phase transitions.
- [ ] All pinned-roster champions appear; unfinished ones are grey/Coming Soon and cannot enter play.
- [ ] Reference menus retain live 3D champion/map presentation; RR logo replaces the League brand mark.
- [ ] Rank emblems are correct; profile opens only from the top-right rank control; name/avatar edits are independent.
- [ ] Test mode unlocks tiers without promotions; isolated release QA proves Beginner-only start, sequential promotion and immediate saved top-right badge update.
- [ ] Hit counting, dodge qualification, pass/fail boundaries, replay and restart behave correctly; no free rank for clicking a difficulty.
- [ ] Save/import/export/reset/migration and corrupted data are handled; no cross-device sync is falsely implied.
- [ ] No stuck inputs, audio leaks, duplicate handlers or stale objectives after retry, tab switch, pause, resize and champion change.
- [ ] Representative performance and actual browser results recorded; no invented FPS or exact-parity claim.
- [ ] Static build runs from a clean checkout and a deployed anonymous browser session without the developer's local installation.
- [ ] New GitHub repository is private, required large files resolve, secrets are absent, and the working site/build has a recovery checkpoint.

Begin by inspecting the existing project and source assets, then execute the work. Keep updates brief and factual. Do not ask the user to repeat decisions already specified here.

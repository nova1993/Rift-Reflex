# Rift Reflex — discussion and decisions saved for continuation

Date: 31 October 2026. This is a requirements-complete record of the project discussion, with user requests and final decisions consolidated. It is not a verbatim export of every assistant reply or tool log. No unrelated personal memories, account credentials or other projects are included.

## Project and task boundary

The user already made https://arcane-survivors-em.magicboxdz.chatgpt.site/ and described it as a browser League of Legends dodge-skillshot simulator. They asked to discuss improvements first, then receive one final prompt for Astra Max. They repeatedly postponed implementation and GitHub creation until the final prompt is executed. This handoff saves the specification and references; it does not claim the game has been improved, assets extracted or a new repository created.

Existing Site identity observed through the Sites connector: `appgprj_6ae4483b5064819193effd6e4d616a60`. Metadata title: Arcane Survivors. Last inspected version number: 5. Existing source was not cloned or audited during this discussion. Its captured page and metadata mention Rust / Bevy / WebGPU. The text named Arcane Survivors.txt is a Site projection, not a full source-code archive. Its current captured text was read and did not contain implementation source.

A GitHub repository search and accessible-repository listing returned no repositories during the discussion. That does not prove the user has no repositories. The user clarified that a NEW private repository should be created later, as part of the final build instructions. No GitHub mutation was performed.

## Complete requirement trail

| Order | User request or clarification | Final requirement |
|---|---|---|
| 1 | They made a browser League dodge simulator and want to improve it. | Improve the existing project; preserve working systems. |
| 2 | First collect fixes, then give an Astra Max prompt. | Current deliverable is a complete implementation handoff, not immediate game edits. |
| 3 | League is installed on their PC and should help with browser development. | Discover actual installation access in the build environment; use local assets as input. |
| 4 | Installed models, textures, movement and animation should be used. | Build an original-asset extraction/conversion pipeline. |
| 5 | “i want the exacte mouvement” and “copy the exact mouvement and interface.” | Target measured League movement and control parity, together with the supplied custom training UI. |
| 6 | Current game lacks visual animation, particles, explosions, freedom to move, enough enemy spells, and Sion/Briar ultimate sounds. | Treat those as core defects to fix, not optional polish. |
| 7 | The accurate 3D map/champion presentation is the only current UI part they like. | Preserve and improve that live 3D presentation. |
| 8 | Keep animated champions while using two new UI mockups. | Use navy/gold/cyan training UI with live 3D models in place of static character art. |
| 9 | Replace League logo with “RR”; name is RIFT REFLEX. | Custom RR emblem in header/loading/favicon; consistent RIFT REFLEX branding. |
| 10 | Add rank-style difficulty tiers. | Beginner plus Iron through Challenger, including Emerald and Grandmaster. |
| 11 | All tiers open for testing; only Beginner open in final release; stages unlock next tier. | Separate isolated Testing and Release modes, with sequential earned progression. |
| 12 | Accurate rank icons for Gold, Master, Challenger and every other tier. | Original coherent rank-emblem set; custom Beginner badge only. |
| 13 | Home has editable name, default/uploadable avatar, rank at top-right, and a League-like profile view. | Local profile and persistent earned-rank display. |
| 14 | Only clicking the top-right rank icon opens that page. | Name/avatar actions do not open profile; rank button is sole navigation trigger. |
| 15 | Website is static; if necessary only rank icon and name editor are required. | Full static local profile is planned; minimal fallback only for a real blocker. |
| 16 | New tier must show at top-right. | Successful earned promotion updates the emblem immediately and on reload. |
| 17 | Biggest problem is limited walking space and only three enemy champions. | Expand actual navigable world, enemy roster, spells and encounter variety. |
| 18 | Difficulty increases with time within every tier. | Pacing phases and escalating combinations without falsifying normal spell speeds. |
| 19 | Research what works; think as League engineer, designer and player. | Inspect actual code, research primary tool docs, measure accuracy and performance; report uncertainty. |
| 20 | Every stage has a location challenge, such as Baron pit or dragon area, with a quick upper-screen alert. | Every stage contains a reachable navigation objective, challenge and clear completion. |
| 21 | Skillshots target the player from fog of war. | Authored fog scenarios with correct attack/vision/cue behavior and playable responses. |
| 22 | Dragon icon/world-boss announcement inspired by World of Warcraft. | Dramatic but compact objective presentation, original League boss portraits. |
| 23 | Use installed League assets for exact models, animations and spell particles, like the shown Azeroth Survivors reference. | Original source resources rather than invented replacement visuals; screenshot is a quality reference, not evidence of a shared engine. |
| 24 | “not wherever possible just copy the assets”; ask if permission is needed. | Do not silently substitute; identify conversion blockers and continue independent work. |
| 25 | User states they authorize everything and are a League developer. | Record this as the user's statement and authorization, without claiming external verification. |
| 26 | Goal is a working free website that helps players improve clicks, movement and dodging rapidly. | Free, no-login play and useful training feedback; no guaranteed League rank outcome. |
| 27 | Exact familiar assets make the game easier for League players to recognize. | Authentic visual/audio recognition and spell mechanics are coupled priorities. |
| 28 | Asked whether Windows folder Read-only attributes needed changing for extraction. | No speculative permission changes; read-only input with project-owned output. |
| 29 | Transfer everything to GitHub, private, called Rift Reflex. | Create new private `Rift-Reflex` during final prompt execution; include source, assets, scripts and docs. |
| 30 | Clarified “you will make a new one”, “in the final prompt”, and “not yet.” | No repository creation during the planning conversation. |
| 31 | Asked what was missing. | Define roster, stages, movement/camera, abilities, fog fairness, feedback, patch verification, performance and saving. |
| 32 | Show all champions; add them over time; rest grey and cannot be selected, coming soon. | Full pinned roster metadata with explicit readiness gating for selectable player champions. |
| 33 | Delegated best choices for stage rules, controls, abilities, attacks, feedback, accuracy, performance and saves. | Proposed defaults in the final prompt, with tuning based on actual testing. |
| 34 | Test tier selection must not award the rank (included in the user's delegated list). | Test saves and earned progression stay separate; only legitimate release progression updates rank. |
| 35 | Asked for the best plan and game possible, treating it with care. | Prioritize playable fidelity and verifiable completion over unsupported promises. |
| 36 | Show circular top alert, remove the numbers, replace with Baron/dragon icons; requested an example. | Circular gold boss portrait with ornaments; generated example is saved as a concept reference. |
| 37 | Alert pops up on top with a bold timer. | Bold live countdown outside the circle; objective text and phase changes. |
| 38 | “it will be in alpha on the top center of the screan.” | Transparent overlay with no rectangular backdrop, top-center placement. |
| 39 | Clickable camera lock and move icon must also match League identically. | Original camera lock/unlock icons, move cursor/click marker, correct states, bindings and screen-to-world behavior. |
| 40 | Save the whole discussion, analyze everything and make the final prompt. | Final prompt, discussion/decision record, research notes, source references and visual reference bundle. |
| 41 | Offered three minutes or more, asked not to rush and to think carefully. | Review contradictions and measurable acceptance requirements before delivery; do not fake elapsed work or promise future research. |

## Design decisions delegated to the assistant

These are implementation defaults that can be tuned with evidence, not facts about League's internal engine:

- Three stages per tier: focused technique, mixed/crossfire and objective finale. Every stage includes a location task, so the earlier “final stage only” implication is explicitly corrected.
- Active encounter durations grow from 60 to 120 seconds. Travel has its own feasible allowance. Hit allowances and qualified-dodge targets are data, with a first-pass table in the prompt.
- Promotion awards the next tier after completing all three current-tier stages. Clearing Beginner earns Iron; clearing Grandmaster earns Challenger; completing Challenger adds a mastery completion flag.
- Testing is unlocked and isolated. Practice/settings-assisted runs never silently produce promotion results. Release preview is separately testable without corrupting user records.
- Difficulty comes from encounter construction rather than arbitrary projectile acceleration. Within-stage pressure grows with combinations, positioning and concurrency.
- The player's authentic movement and spell interactions are the core. Original assets do not by themselves encode all collision, navigation, server-side or runtime behavior.
- Camera button near minimap; standard proposed Y/Space controls must be verified against the selected League reference, with rebindable inputs and HUD scaling.
- Preserve original spell warnings. Assisted direction warnings are visibly a training aid, not silently injected into advanced authentic scenarios.
- Primary Home uses the Vi mockup's layout; the Caitlyn image guides the arena selection screen. Both retain live 3D scene previews.
- All source-roster champions appear; selected playable kits and enemy spell capabilities have separate readiness flags. No commitment was made to fully implement every champion in the first release.
- Broad initial enemy-pack target: Lux, Morgana, Ezreal, Blitzcrank, Thresh, Ahri, Ashe, Jinx, Xerath, Vel'Koz, Sion and Briar. Exact spells and their values require actual patch verification.
- Retain currently working playable characters, then prioritize reference characters. Do not enable a named mobility ability with a made-up generic dash.
- Feedback should quantify relevant dodges, explain hits and support a short replay. It should not reward mindless click spam or count harmless distant shots as dodges.
- Local save export/import addresses moving devices or domains without adding an account/backend. Local rank is not a secure online competitive ladder.
- Browser performance target is measured stable 60 FPS on stated hardware; high refresh-rate support must not change simulation speed.

## Corrections and boundaries to preserve

1. Early replies suggested increasing projectile speed with rank. The final decision supersedes that: keep normal patch spell properties and raise encounter difficulty.
2. Early replies loosely promised exact copying. The user retains the original-asset requirement; the implementer must validate conversion/rendering and disclose unavailable mechanics rather than claim exactness without evidence.
3. Asset authorization is user-provided. Do not repeatedly ask the user to reauthorize the same local work; do not represent a claimed employment role as verified.
4. The imported game files remain unmodified. Browser visitors receive a self-contained runtime; they do not need their own League installation.
5. “Remove numbers” refers to numbers inside the boss portrait circle. The user subsequently explicitly requested the bold countdown. Both requirements fit by placing the timer below the portrait.
6. The generated boss concept contains illustrative creatures, an opaque navy sheet background and two large alerts. Those are not production-ready League icons or the final alpha overlay. Use its gold circular treatment and composition only.
7. Name editing, avatar uploading and clicking the rank have distinct actions. Only the rank button opens the profile.
8. Testing unlocks selection, not achievement. The top-right icon represents earned rank, not the selected difficulty.
9. The public free game and private source repository are different access choices. Verify both independently at delivery.
10. The final handoff is a specification. No game code, asset extraction or repository creation has been performed in this request.

## Execution unknowns

The implementing agent must resolve actual project checkout, Windows installation access, pinned patch, asset converter compatibility, GitHub owner/authentication, reference hardware, hosting quotas and the current implementation's defects. These are not excuses to redesign the agreed product. Ask only for missing access/inputs that cannot be discovered, and carry on with independent work.

See `references/REFERENCE_INDEX.md` for supplied image roles and original names. All requirements in this record are implemented or checked by the final prompt; unavailable future champions are explicitly permitted by the user.

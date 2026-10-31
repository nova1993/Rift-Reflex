# Rift Reflex — research and feasibility notes

Checked 31 October 2026. This is a compact source-backed preparation note, not an audit of the user's source code, installation or game patch. Follow the maintainers' current documentation when executing the build. Do not assume a README feature guarantees conversion of every asset.

## Original asset pipeline

League Toolkit's `wadtools` documents listing and extraction of WAD archives. It is a candidate for read-only asset staging; compatibility with the user's exact files must be verified. A browser-ready model/animation/spell is a later conversion step, not the result of archive extraction alone.

Source: https://github.com/LeagueToolkit/wadtools

Aventurine's maintainer documents SKN mesh, SKL skeleton and ANM animation handling in Blender, and material/texture integration. It is a candidate for preserving original rigs and clips. The end-to-end browser export, animation events, shader behavior and spell VFX still require a local test.

Source: https://github.com/RitoShark/Aventurine-League-Tools

The `alanpq/lol-blender` README inspected during research marks animation support as planned and describes itself as early development. Do not choose that importer based solely on its name for an animation-critical pipeline.

Source: https://github.com/alanpq/lol-blender

League Toolkit's format/tool index distinguishes archive, property/VFX, texture, mesh/animation and audio formats and links candidate tools. Use it for discovery, then verify the actual chosen tool. The index is not a guarantee that an entire proprietary runtime can be converted automatically. The direct guessed `LeagueToolkit/lol2gltf` page did not resolve in the research tool; follow the actual link from the index instead of inventing a repository location.

Source: https://github.com/LeagueToolkit/awesome-league

Riot's Data Dragon documentation provides versioned champion data and image assets and notes that Data Dragon versions need not match a region's client version exactly. It can ground the roster and image metadata. Do not treat it as a complete 3D, animation, particle or authoritative collision/timing database.

Source: https://developer.riotgames.com/docs/lol

## Browser constraints

MDN documents that requestAnimationFrame generally follows display refresh and may pause in background tabs; movement must use elapsed time rather than counting render frames. The proposed fixed simulation step, interpolation and focus/pause handling are engineering choices derived from this constraint, not claims about League's engine internals.

Source: https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame

MDN's Web Audio guidance describes autoplay restrictions and loading/decoding options. Start audio through a user gesture and preload essential cues so the first ultimate warning is not lost. Long ambience and short reactive cues may use different loading strategies.

Source: https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Best_practices

MDN's WebGL guide emphasizes deliberate resource and rendering management. The prompt's culling, bounded resources, quality settings and device-specific measurement are practical implementation recommendations. They do not establish a measured frame rate for this project.

Source: https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices

## Decisions: what should work, what must be proved

| Proposal | Assessment and required proof |
|---|---|
| Static site with profile/rank/settings | Fits client-side state. Prove persistence, migration and storage-failure behavior. No automatic cross-device sync. |
| All champion portraits, only finished kits enabled | Practical catalogue approach. Lazy-load models; gate selection and saved routes. |
| Original meshes and clips | Documented import routes exist. Prove the chosen conversion on real patch files. |
| Original spell particles and audio | Separate asset families and browser rendering/event work. No verified automatic whole-game conversion was found in this research. |
| Exact movement from art files | Insufficient alone. Must implement and measure navigation, collision, command timing and animation interaction. |
| Identical League runtime in a web page | Not established by this research or the user's screenshots. The goal is faithful trainer behavior with tested limits. |
| Larger map and fog ambushes | Feasible design direction, subject to actual navigation/vision implementation and performance tests. |
| Harder ranks with fixed spell properties | Recommended for learned timing transfer. Increase situations and combinations; tune with players. |
| Precise psychological reaction-time score | Browser input/cue estimates have limitations; report an estimate and omit trials with no measurable cue. |
| Guaranteed Master rank quickly | Unsupported. League rank depends on much more than dodging. Product copy should promise practice and measured trainer improvement. |
| Free public play with private GitHub source | Distinct access settings. Hosting and large-file traffic must be checked; free access for players does not prove unlimited free hosting. |
| Azeroth Survivors screenshot as technical proof | It shows a visual benchmark, not the implementation or feasibility of converting League's engine. |

The original-asset requirement and the user's stated authorization are recorded in the prompt. This preparation does not independently verify employment, ownership rights or a publisher agreement; it also does not invent a permissions gate for read-only project work already authorized by the user.

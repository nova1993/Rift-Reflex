# Champion dodge difficulty

The home carousel and champion catalogue now order all eleven playable champions
from easiest to hardest. Portraits show five star positions, with filled gold
stars indicating difficulty. The selected champion also shows a label and a
short reason. More stars mean harder dodging.

| Order | Champion | Stars | Reason in the current trainer |
| --- | --- | --- | --- |
| 1 | Yasuo | 1 | Wind Wall blocks missiles; E chains through fresh targets. |
| 2 | Riven | 2 | Three Q dashes and E offer repeated escapes. |
| 3 | Nidalee | 2 | Repeatable short-cooldown cougar W leap. |
| 4 | Ekko | 2 | E roll and R rewind. |
| 5 | Ahri | 3 | Three R charges followed by a long cooldown. |
| 6 | Sylas | 3 | Free E dodge; extra movement requires a target. |
| 7 | Caitlyn | 4 | E recoils opposite the aim direction. |
| 8 | Vi | 4 | Q needs charge timing and slows movement during charge. |
| 9 | Jayce | 5 | Footwork, Flash and Ghost; no trainer dodge spell. |
| 10 | Viktor | 5 | Footwork, Flash and Ghost; no trainer dodge spell. |
| 11 | Jinx | 5 | Footwork, Flash and Ghost, with lower movement speed. |

These are qualitative trainer ratings based on implemented defensive tools,
not official League ratings or empirical balance measurements. Champions with
equal stars are presented in a stable order. Existing numeric champion IDs,
cooldowns, gameplay and earned profile rank are unchanged. Unplayable catalogue
entries stay disabled and do not receive speculative ratings.

Verification:

- JavaScript syntax passed for trainer.js and trainer-shell.mjs.
- All 11 champion IDs covered exactly once; star order is nondecreasing.
- Asset gate passed: 1,857 files, 243 packed GLBs, 1,160 emitters, 255.44 MiB.
- Local browser at 1280×720: stars/reasons visible; Yasuo, Jinx and Jayce switch
  to the correct names, abilities and live models. Original Jayce selection restored.
- Catalogue Playable only and Jinx search both work; order matches home.
- Local browser at 768×1024: readable rating block and carousel, portrait layout
  scrolls to training controls. Viewport restored afterward.
- Browser console error list empty after these interactions; Silver profile rank retained.
- Proof images: qa/champion-difficulty-desktop.png,
  qa/champion-difficulty-catalogue.png, qa/champion-difficulty-tablet.png.

Browser automation was intermittently slow but recovered. Physical tablet touch
and new balance measurements were not tested by this UI-only change.
Local preview/private source only; public deployment unchanged.

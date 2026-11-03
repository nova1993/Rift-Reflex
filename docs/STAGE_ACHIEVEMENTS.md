# Stage achievements and Classic menu

The selected Classic League menu keeps the live champion/map, complete roster,
Challenges, ARAM controls, rank progression, records and settings. Navy surfaces,
gold frames and cyan selected states use the existing League fonts and artwork.

## Rules

A stage is one completed Rift location, or one surviving 30-second ARAM wave.
Successful champion and summoner casts are counted in the engine, including
travel before the encounter. Basic attacks, rejected casts and cooldown key
presses do not count. Starting Vi's Q charge counts even if cancelled.

| Achievement | Requirement |
| --- | --- |
| Summoner Saver | Stage with 3+ dodges and no Flash/Ghost |
| Spell Free | Stage with 3+ dodges and no Q/W/E/R casts |
| Pure Footwork | Stage with 3+ dodges and neither category of spells |
| Untouchable | Stage with 6+ dodges and no hits |
| Under Pressure | Gold+ Rift stage or Hard ARAM wave with 6+ dodges |
| One Heart | Survive three Hard ARAM waves, start with 1 health, 9+ total dodges |
| Master of Movement | Pass the full three-location Master+ route |
| Perfect Route | Pass the full ranked route with no hits and 12+ total dodges |

Review/testing/practice/endless modes cannot award these feats. Failed final
stages cannot award a completion; previously completed stages retain their
awards. Restricted-cast counters use a fresh delta for each stage. Pauses and
travel do not advance encounter time. ARAM checkpoints retain only eight recent
entries to bound runtime state size.

## Display and persistence

New achievements appear for eight seconds during the existing seamless
stage/wave transition. They also appear in the run result and carry into the
next-tier start after using the existing next-tier button. The notice does not
intercept input or pause gameplay. The Achievements journal lists all eight
requirements and earned states.

First-time unlocks save immediately to `stageAchievements` in the existing v4
training profile. Old saves retain their rank, records, playtime and original
dodging achievements. Old records cannot retroactively earn restricted-spell
feats because they did not record all cast categories. ARAM's score/mastery save
remains separate. These are local trainer achievements, not Riot account awards.

## Verification

- Release WASM build and browser packaging passed.
- 66 native regression checks passed, including checkpoint deltas, cast
  categories, invalid completion and bounded history.
- 16 Node test files passed, including restrictions, hard tiers, full routes,
  save compatibility, duplicate prevention and asset existence.
- Real menu/journal checked at 1920x1080 and 1366x768; rank/difficulty/health
  controls and launching/restarting a Copper session were exercised.
- The 1024x768 tablet layout retains the full roster and controls without
  horizontal overflow. Champion switching was verified in the real app.
- A live Copper location with zero dodges granted no achievement, as required.
- Isolated browser fixture verified transition cards, spell restrictions,
  duplicate prevention and persistence after reload using the production modules.
  It uses a separate session-storage key and never changes the player's save.
- Hard-mode achievements were verified by rule tests, not by manually completing
  a Master route or a three-wave one-heart Hard ARAM run.

To run the browser fixture, temporarily copy `tests/fixtures/stage-achievements.html`
to `dist/qa-stage-achievements.html` on a local server. Remove that temporary copy
before deployment; it is not part of the public game.

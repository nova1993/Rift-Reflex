# Lobby, Infinite mode and movement effects — 2026-10-31

## Changes
- Removed Practice Lab from the home menu and its champion-level settings. Historical records remain readable; the internal, explicit visual-review URL still supports controlled QA fixtures.
- Added playable Infinite survival: level 6, 30-second waves, eight hits allowed (the ninth ends the run), selectable starting pressure, rising enemy tier/roster, then capped extra scheduling pressure after five minutes. Incoming threats resolve before a new wave; hits and ability cooldowns persist. Infinite never promotes the earned challenge rank. Long survival durations survive save/export/import.
- Co-op is visibly disabled and marked Coming Soon.
- Reworked the requested training panel with the existing original Beaufort/Spiegel fonts, matte navy panels, gold trim, cyan selected/hover/focus states, restrained entrance motion and a clearer CTA. Live 3D map/champion, original icons, champion difficulty stars and profile rank remain.
- Added an RR logo startup screen with actual engine byte progress, honest asset-preparation state and a fade only after the game is ready. Retry and reduced-motion support remain.
- Ekko R replays the prior four seconds of sampled movement over 0.5 seconds, cancelling an active E dash and preventing movement input from overriding the rewind. Its echo uses the original animated Ekko rig. R now uses the original RewindIndicator trail texture, digital cube mesh and reticles with original source color/scale curves; trail lifetime is adapted to this browser event. Original impact effects remain.
- Ghost retains its original swirl/speed lines with a narrow blue wake. Small sprite emission detail increases 25% while retaining the 1,400-particle cap. Shared ribbon effects now stop and fade at their gameplay lifetime instead of persisting indefinitely.

## Verification
- WASM release build and packaging passed. 50 native regressions passed, including timestamp rewind sampling and bounded Infinite escalation.
- Node progression, trainer-save, result-rank, objective-HUD, playtime and Infinite suites passed; changed JS syntax passed.
- Asset gate: 1,862 files, 243 packed GLBs, 1,164 emitter recipes, 255.51 MiB, largest file 8.31 MiB (under the 256 MiB cap).
- Local browser: startup reached the live menu; Challenges/Infinite toggles, tier selection and earned-rank clamp worked; Practice Lab absent; Co-op disabled.
- Played Infinite as Ekko: Wave 2 / Iron at 00:36 with beginner guides removed; ended at 00:44 on hit 9/8. Earned Silver rank remained unchanged. Pause held the simulation clock. Screenshots/text in qa/infinite-*.
- Paused effect fixtures show Ekko's original R trail without the previous white smear and Ghost particles following the moving champion. No captured browser console errors in those checks.
- 1280x720 desktop: panel height and scrollHeight both 622px; Start fully visible. 768x1024 portrait: no horizontal overflow; vertical scrolling reaches all training controls. Screenshots in qa/lobby-*.

## Limits
This is a local browser and private-source update; the public deployment is unchanged. Physical tablet playback, sound quality and long-session difficulty balance have not been revalidated in this pass. Original assets are adapted to this renderer, not a claim of exact League shader/gameplay parity. Infinite uses the existing supported enemy roster; Co-op has no networking backend.

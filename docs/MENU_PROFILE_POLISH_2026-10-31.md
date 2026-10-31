# Menu, profile and starter-rank polish — 2026-10-31

## Changes

- All eleven playable champion portraits now appear together in two compact desktop/tablet rows. Removed paging; reduced card sizing and fitted the navy panel to its contents. Small phone widths use three rows. Live models, abilities, environment and gameplay are retained.
- Copper replaces the displayed Beginner name at tier index 0, below Iron. Uses the user's supplied chick emblem (`codex-clipboard-8bcfcfdd-e6bb-4d90-9239-fab0e27532b8.png`), packaged as a 768×512 WebP (42,096 bytes). No redrawing; original artwork remains on the user's disk. Original League rank artwork remains for Iron and higher. Copper is a custom trainer rank, not an official League tier.
- Shared rank image resolution covers the menu, tier picker, profile starter badge, achievements and results. Tier indices, first-tier settings, save schema, completion rules and existing earned rank are unchanged. The existing WASM label is mapped to the current frontend tier name in the HUD/results.
- Replaced the oversized single Challenges tab with a compact label and restrained separator.
- Added a separate inner scroll region to ordinary dialogs. Decorative gold frame and close button remain stationary; content no longer scrolls through the frame. Results and achievements retain their existing specialized layout.
- Profile and Records now show aligned original champion portraits, status badges, dodge rate/count, combat time, total active playtime, saved-session count and best retained streak. Internal preset identifiers are no longer presented as user-facing text. Historical records are retained.
- Existing browser autosave remains active, with an honest storage-error message. Removed Export/Import UI and file prompts; retained the core compatibility helpers. No cloud saving claim.
- Click the name under the top-right crest to edit directly. Enter or blur saves; Escape cancels; an empty name retains the previous value. Profile actions use the same editor.

## Verification

- Syntax checks: trainer.js, trainer-shell.mjs and achievements.mjs passed.
- Focused Node suites passed: lobby-ranks (all eleven promotions/locks, Copper asset and first unlock, legacy progression), result-rank, progression, trainer-save, playtime and achievements.
- Asset gate passed: 1,876 files; 243 packed GLBs; 1,164 effect emitters; 255.86 MiB static archive; largest asset 8.31 MiB.
- Browser visually checked at 1920×1080, 1366×768 and 768×1024. All eleven roster buttons were visible and inside the fitted panel; no horizontal menu overflow. Previously paged Sylas selected correctly; original Viktor selection restored.
- Copper selection displayed the supplied emblem and 60s / 8 hits / 60% settings while the actual earned profile remained Silver.
- Existing Wannabe name and custom avatar loaded in an independent page. Inline editing and Escape cancellation verified without replacing the user's name.
- All fourteen stored records and 25m 53s active playtime remained. Records/profile scrolled to the bottom with outer scrollTop 0, no horizontal overflow and the gold frame outside the content. Profile actions and autosave notice remained accessible. Settings also showed the autosave notice with no import/export controls.
- Browser error log empty. Tests used isolated progression fixtures, not mutations of the player's completed tiers.

Proof: `qa/copper-roster-1366.jpg`, `qa/copper-roster-1920.jpg`, `qa/copper-roster-tablet.jpg`, `qa/records-modern-1366.jpg`, `qa/profile-scroll-fixed.jpg`.

## Scope

Frontend changes use the existing compiled engine; no Rust rebuild was required. No new full winning gameplay run, physical tablet, audio or frame-rate certification was performed during this UI pass. Saves are local to this browser/origin. Public hosting unchanged; local preview and private source only.

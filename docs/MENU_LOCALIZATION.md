# Menu localization and rank dialogs

The footer language menu offers 28 League locale choices, covering 21 language packs. Names in the picker are always English; the visitor's choice is stored separately as `reflex-diff-language-v1`. It never edits a game profile, rank ID, achievement ID, control binding or leaderboard identity.

`dist/menu-locales.mjs` holds first-party static menu translations. No translation API, network translation service, account or paid dependency is used. `dist/menu-i18n.mjs` translates text nodes and accessibility labels on `#menu`, `#modal` and `#boot`. It preserves the original source in WeakMaps so dynamic rerenders and returning to English are reversible. The observer batches changed nodes; it does not observe the canvas, HUD or simulation. Player names, champion names, spell buttons and keycaps are excluded. Existing specialist help, credits and any future copy absent from the catalogue fall back to English rather than showing missing keys.

Arabic gets appropriate text direction within copy blocks without mirroring the 3D view or control layout. The catalogue validates equal keys and interpolation placeholders across languages. Add new copy through a `group` in the catalogue; add a dynamic source pattern in `menu-i18n.mjs` only when needed.

`dist/rank-dialog.css` separates the tier dialog's fixed image dimensions from the home carousel's flex images. All 11 tiers use `rankImage`: the approved custom Copper badge and original League emblems from Iron through Challenger. The profile dialog displays `profile.rank`, independently of the difficulty being browsed, beside the player's retained avatar.

Checks: `node --test tests/menu-i18n.test.mjs tests/lobby-ranks.test.mjs tests/progression.test.mjs`. Browser review covers language persistence, French/Arabic/Japanese menu switching, English restoration, live ARAM/Challenges switching, all 11 rendered emblems and the earned-rank profile. Translations have not had professional native-speaker review in every language.

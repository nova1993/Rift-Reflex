# Reflex Diff global records

Dedicated project: `huzwplkwhndimwoejbll` (Reflex Diff organization, Free plan). Jawabli is separate.

The two migration files were applied in order through this project's SQL Editor on 2026-11-03. They were not applied with `db push`; reconcile the CLI migration history before a future automated migration deployment. `tests/global-records.sql` runs assertions inside a transaction and rolls back its test data.

The browser uses the publishable key in `dist/records-config.json`. Never put a secret/service-role key there. Private tables have RLS and no direct anonymous access. The public RPC exposes bounded leaderboard reads and validated start, finish and rename operations. A random browser capability identifies a player; only its SHA-256 hash is stored on the server. Renaming preserves identity, rank and XP. No email, password, real name or fingerprint is requested by the game.

Results are community submissions, not authoritative anti-cheat results. Existing local rank imports are intentionally supported. One run ticket can award XP only once, and results are checked against elapsed time and all tier requirements. The global board keeps one best result per player and mode, with at most 50 rows returned. Global achievements count each player once. Local saves remain independent and work if the backend is unavailable.

No paid resources were enabled. There is a daily start-write cap and a client read cache, but the free project has not been load-tested for 80,000 visitors. Provider infrastructure logging and quotas still apply. Clearing browser storage loses this anonymous player's local capability; there is no account recovery or cross-device login.

Validation: `node tests/global-records.test.mjs` checks rank transitions, server/game tier settings, 500 XP level boundaries, rename identity, duplicate rewards and request caching. Run `tests/global-records.sql` against this project to verify the database constraints and permission boundary.

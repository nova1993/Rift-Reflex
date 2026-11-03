# Gold menu visual pass — 3 November 2026

The supplied Jinx interface guides presentation only. The original Challenges / ARAM controls, roster, ability information, tier requirements, locked progression, profile editor, achievements, records, settings and saves are retained.

- Original Beaufort and Spiegel fonts, original champion/rank artwork, a vector RR monogram, dark navy surfaces and warm gold interaction states.
- Live preview on the left, existing training controls on the right, complete desktop champion strip and the existing paged rank selector along the bottom. ARAM retains its separate health/difficulty/mastery controls and hides the ranked ladder.
- Responsive layouts retain the full roster on desktop and use wrapped cards with vertical scrolling on smaller screens.
- Only the lobby uses the blue-side stone approach and cooler fog. Starting a run restores its existing map position, camera and fog. Champion models, animations and gameplay remain original.

The reference's rendered illustration is not used as a background. The live browser scene retains the project's actual League assets; its geometry and shaders are not identical to the reference illustration.

Verification: release WASM build, all 15 Node test files and 62 native regression tests passed. Browser checks covered 1920×1080 and 1366×768 in both modes, plus the 1024×768 tablet layout. Checked champion switching, rank selection and locked-tier feedback, unchanged earned rank while browsing tiers, saved choices after reload, inline name editing, records, achievements, settings, and launching/returning from Challenges and ARAM. Browser error log was empty. The existing timed travel failure was reproduced by remaining idle, not by a changed gameplay spawn. No new audio, frame-rate or balance benchmark was performed for this visual pass.

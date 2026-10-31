# Oracle: two mid-river bush entrances

This replaces the earlier Baron-arrival / Dragon-leg trigger rule.

- The left and right bushes beside Mid each have one independent Oracle charge.
- The sweep starts on the first simulation tick inside that bush. No stage,
  travel phase or pit-arrival requirement remains.
- Match the actual connected brush cells from the original Rift navigation grid:
  110 cells on the left, 105 on the right. Other bushes cannot consume a charge.
- Re-entering a used bush never refreshes or restarts its sweep. Either order
  works. New runs reset both charges; ARAM never activates Oracle.
- Keep the eight-second original-device/radar effect. Enemies in brush within
  the existing 7.5-unit scan range stay red while scanning, including immediately
  after entering their brush; normal visibility no longer cancels the highlight.

Verification: release WASM build, all 48 native tests, JavaScript syntax check
and the asset dependency/budget gate passed. The actual-grid regression walks
from Mid into both bushes, checks first-entry activation and excludes all other
brush regions and both pit centers. Browser entrance fixtures walk normally
from outside each bush, starting at 0/2 charges; screenshots/readouts in
`docs/qa/oracle-mid-*-entry.*` show the device and red enemy at entry.
The visual fixtures are opt-in and cannot award progress.

Local preview and private source only; public deployment unchanged.

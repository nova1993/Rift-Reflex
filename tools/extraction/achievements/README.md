# Installed League challenge extraction

Run `extract-achievements.py <existing-work-directory> 101202 203102` with the existing Python/CDTB runtime. The work directory needs `model-conversion/pydeps`, `model-conversion` subchunk dictionaries and `final-ui-assets/hashes.lcu.txt`. It reads the authorized installation without modifying it. No bulk extraction or downloads.

The source catalogue and original token bytes are staged in `achievement-source`. Runtime catalogue fields are names, exact descriptions, parent category, tier thresholds and a local-support flag. Challenge IDs 101202 and 203102 have trainer adaptations. All other entries explicitly require actual League matches. Do not claim Riot-account progression from these local counters. Provenance is stored in `dist/assets/achievements/provenance.json`.

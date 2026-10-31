# Development-only extraction archive

These 90 scripts preserve the actual read-only conversion/audit implementation. scripts-sha256.json identifies their bytes. They are never loaded or executed by the browser build.

Original staging layout: work/model-conversion, work/final-ui-assets and work/final-enemy-assets. Scripts retain original path constants; inspect them before reuse. Dependencies: Python 3.12.14, CDTB 1.3.0, Pillow 13.0.0, LeagueToolkit commit 76bf57bf4fd195343dec610bf0f912a06b910914 and task-local lol2gltf/tex2dds. Exact tool/dictionary hashes and origins are in docs/ui-asset-pipeline.json and per-batch provenance.

Bulk dictionaries, game installation, SDKs, downloaded tool binaries and caches are excluded. Converted tracked assets suffice for the static application build.

Extraction on another machine still requires reconstructing the documented staging paths/dependencies and verifying source patch/tool hashes; it is not yet one command. A portable orchestrator and clean-room extraction rerun remain release work. Do not modify the installed client or relabel different-patch output as 16.21.


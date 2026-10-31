import json,struct
from pathlib import Path
O=Path('outputs/arcane-survivors/dist/assets/vfx-original');m=json.loads((O/'manifest.json').read_text())
for p,v in m['meshes'].items():
 if 'jinx_q_rocket.scb' in p or 'jinx_r_mis.scb' in p:print(p,v)

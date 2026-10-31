import json
from pathlib import Path
x=json.loads(Path('work/model-conversion/particle-data/Jinx-systems.json').read_text())
for k,s in x.items():
 if k.endswith('Jinx_Base_R_Rocket_Child'):print(json.dumps(s,indent=1)[:5000])

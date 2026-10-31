import json
from pathlib import Path
p=Path('outputs/arcane-survivors/dist/assets/vfx-original/runtime-recipes.json');m=json.loads(p.read_text())
for c,a,ph in [('Jinx','Q','missile'),('Jinx','R','missile'),('Ekko','Q','missile'),('Ekko','Q','return'),('Caitlyn','E','missile'),('Viktor','E','missile')]:
 print(c,a,ph,[(x['name'],x['primitive'],x['mesh'],x['texture'],x['rotation'],x['rate'],x['emitterDuration'],x['single']) for x in m['champions'][c][a][ph]])

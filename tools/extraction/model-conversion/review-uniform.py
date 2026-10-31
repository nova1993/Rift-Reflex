import json
from pathlib import Path
r=json.loads(Path('outputs/arcane-survivors/dist/assets/vfx-original/runtime-recipes.json').read_text())
for c,sp in r['champions'].items():
 for a,phs in sp.items():
  for ph,es in phs.items():
   for e in es:
    if e['uniformScale'] and (e['scale'][1]!=e['scale'][0] or e['scale'][2]!=e['scale'][0]):print(c,a,ph,e['name'],e['primitive'],e['size'],e['scale'])

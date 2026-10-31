import json
from pathlib import Path
O=Path('outputs/arcane-survivors/dist/assets/vfx-original');m=json.loads((O/'manifest.json').read_text());r=json.loads((O/'runtime-recipes.json').read_text())
for c,a,p in [('Jinx','Q','missile'),('Jinx','R','missile'),('Ekko','Q','missile'),('Ekko','Q','return')]:
 for e in r['champions'][c][a][p]:
  if not e['mesh']:continue
  mi=next(x for x in m['meshes'].values() if x.get('glb')==e['mesh'].replace('vfx-original/',''))
  print(c,a,p,e['name'],'size',e['size'],'scale',e['scale'],'rot',e['rotation'],'offset',e['offset'],'shape',e['shapeOffset'],'color',e['color'],'binding',e['binding'],'bounds',mi.get('conversion',{}).get('bounds'))

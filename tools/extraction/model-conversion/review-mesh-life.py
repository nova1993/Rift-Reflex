import json
from pathlib import Path
m=json.loads(Path('outputs/arcane-survivors/dist/assets/vfx-original/runtime-recipes.json').read_text())
for c in m['champions']:
 for a,phs in m['champions'][c].items():
  for e in phs.get('missile',[]):
   if e['mesh']:print(c,a,e['name'],'life',e['lifetime'],'duration',e['emitterDuration'],'single',e['single'],'binding',e['binding'],'scale',e['scale'],'scaleTimes',e['scaleTimes'],'scaleValues',e['scaleValues'][:4])

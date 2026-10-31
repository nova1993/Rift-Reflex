import json,collections
from pathlib import Path
r=json.loads(Path('outputs/arcane-survivors/dist/assets/vfx-original/runtime-recipes.json').read_text());rows=[];nullable={};zero=[]
for c,spells in r['champions'].items():
 for a,phases in spells.items():
  for ph,es in phases.items():
   for e in es:
    if e['sourceBlendMode']==0 and e['textureAlpha'][1]<255:rows.append((c,a,ph,e['name'],e['textureAlpha']))
    if e['frames']==1 and (e['atlas'][0]>1 or e['atlas'][1]>1):zero.append((c,a,ph,e['name'],e['atlas'],e['randomFrame'],e['startFrame']))
print('Blend0alpha',rows[:25],len(rows));print('atlas1',zero[:25],len(zero))

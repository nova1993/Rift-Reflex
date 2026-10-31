import json,collections
from pathlib import Path
p=Path('outputs/arcane-survivors/dist/assets/vfx-original/manifest.json');m=json.loads(p.read_text());c=collections.Counter();fps=collections.Counter();missing=[];size={}
for n,abilities in m['champions'].items():
 size[n]={}
 for a,data in abilities.items():
  es=[e for s in data['systems'] for e in s['emitters']];size[n][a]=len(es)
  for e in es:
   c[e['primitive']]+=1
   for k in e['raw']:
    if 'frame' in k.lower() or 'uv' in k.lower():fps[k]+=1
   if e['texture'] and not e['file']:missing.append(e['texture'])
print('File bytes',p.stat().st_size);print('Primitives',dict(c));print('UVfields',dict(fps));print('Counts',size);print('Missing textures',missing);print('mesh formats',dict(collections.Counter(v.get('format','missing') for v in m['meshes'].values())))
for n in m['champions']:
 print(n,'BA',[(s['name'],[(e['name'],e['file'],e['birthScale'],e['birthColor'],e['blendMode']) for e in s['emitters'][:2]]) for s in m['champions'][n]['BA']['systems']])

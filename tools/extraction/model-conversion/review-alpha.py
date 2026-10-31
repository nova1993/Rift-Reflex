import json
from pathlib import Path
r=json.loads(Path('outputs/arcane-survivors/dist/assets/vfx-original/runtime-recipes.json').read_text());a=[]
for c,ss in r['champions'].items():
 for ab,ps in ss.items():
  for ph,es in ps.items():
   for e in es:
    if e['birthColor'][3]==0 and any(v[3]>0 for v in e['birthColorValues']):a.append((c,ab,ph,e['name'],e['birthColor'],e['birthColorValues']))
print(a[:10],len(a))

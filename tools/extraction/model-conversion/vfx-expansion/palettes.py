import json
from pathlib import Path
r=json.loads(Path('work/model-conversion/vfx-expansion/deliverables/threat-recipes.json').read_text())
for c,ss in r['champions'].items():
 for ab,ps in ss.items():
  for ph,es in ps.items():
   for e in es:
    if e['shader']['palette']['texture']:print(c,ab,ph,e['name'],json.dumps(e['shader']['palette']))

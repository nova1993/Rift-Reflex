import json
from pathlib import Path
X=Path(__file__).resolve().parent
for n in ['Jinx','Caitlyn','Jayce']:
 o=json.loads((X/'inputs'/(n+'-gameplay.json')).read_text());sel={}
 for k,v in o['objects'].items():
  if isinstance(v,dict) and 'mSpell' in v:
   s=v['mSpell'];sel[k]={'sourceBin':o['objectSources'][k],**{a:b for a,b in s.items() if any(t in a.lower() for t in ['speed','width','range','cast','missile','clientdata','line','data','effectamount','calculation'])}}
 (X/'deliverables'/(n+'-spell-data.json')).write_text(json.dumps(sel,indent=2));print(n,[(k.rsplit('/',1)[-1],v.get('missileSpeed'),v.get('castRange'),v.get('castDelayCastPercent'),v.get('mClientData',{}).get('mMissileTargetBoneName')) for k,v in sel.items()])
o=json.loads((X/'inputs/Global-gameplay.json').read_text());sel={k:{'sourceBin':o['objectSources'][k],'definition':v} for k,v in o['objects'].items() if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData' and any(t in k.lower() for t in ['flash','ghost','haste'])};(X/'inputs/Summoners-systems.json').write_text(json.dumps(sel,indent=2));print('SUMMONERS',list(sel));print('summonerSpellEntries',[k for k in o['objects'] if 'summonerflash' in k.lower() or 'summonerhaste' in k.lower()])

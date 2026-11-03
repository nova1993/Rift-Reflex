import json,struct,gzip,shutil
from pathlib import Path
ROOT=Path(__file__).parent; REPO=ROOT.parent/'outputs/arcane-survivors'; A=ROOT/'final-enemy-assets'
orders={'Lux':['lux_idle1','lux_run','lux_spell1','lux_spell4'],'Ashe':['ashe_crit1','ashe_idle1','ashe_run_walk','ashe_spell2'],'Xerath':['xerath_idle1','xerath_run','xerath_spell4','spell5loop'],'Veigar':['veigar_idle1','veigar_run','veigar_spell2']}
for name,order in orders.items():
 b=(A/f'model-build-reference/models/{name}.glb').read_bytes();n=struct.unpack_from('<I',b,12)[0];g=json.loads(b[20:20+n]);by={a['name']:a for a in g['animations']};g['animations']=[by[s] for s in order]
 j=json.dumps(g,separators=(',',':')).encode();j+=b' '*((-len(j))%4);tail=b[20+n:]
 (REPO/f'dist/assets/models/{name}.glb').write_bytes(struct.pack('<III',0x46546c67,2,20+len(j)+len(tail))+struct.pack('<II',len(j),0x4e4f534a)+j+tail)
(REPO/'dist/assets/models/Blitzcrank.glb').write_bytes(gzip.decompress((REPO/'source-assets/enemy-expanded/models/Blitzcrank.glb.gz').read_bytes()))
path=REPO/'source-assets/runtime-recipes.json';runtime=json.loads(path.read_text(encoding='utf8'))
extra=json.loads((A/'reference-deliverables/enemy-expanded-recipes.json').read_text())
for champ,spells in extra['champions'].items():
 for slot,phases in spells.items():
  for phase,es in phases.items():
   for e in es:
    if not e.get('renderable',False):e['disabled']=True
    # Reuse the established horizontal missile adapter; retain authored Euler/curves.
    if phase=='missile':e['flightFrame']=True
    if champ=='Lux' and phase=='beam':
     # League beam endpoints are supplied by the spell, not stored as birthScale.y.
     if e.get('primitive')=='beam':e['beamLength']=34.
     else:e['disabled']=True # endpoint/skinned/distortion layers require a separate adapter
    if phase=='warning':e['boundToPhase']=True
  runtime['champions'].setdefault(champ,{}).setdefault(slot,{}).update(phases)
lux=runtime['champions']['Lux']['R'];all_beams=lux['beam'];lux['beamWarning']=[e for e in all_beams if e.get('delay',0)<1];lux['beam']=[e for e in all_beams if e.get('delay',0)>=1]
for e in lux['beam']:e['delay']-=1
path.write_text(json.dumps(runtime,separators=(',',':')),encoding='utf8')
shutil.copytree(A/'reference-deliverables/assets/vfx-reference',REPO/'dist/assets/vfx-reference',dirs_exist_ok=True)
shutil.copyfile(A/'reference-deliverables/enemy-expanded-provenance.json',REPO/'docs/aram-reference-provenance.json')
(REPO/'docs/aram-reference-models.json').write_text(json.dumps(orders,indent=2))
print('Integrated seven new enemy spell variants; original ranked indices preserved.')

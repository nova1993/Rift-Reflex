import os,sys,json,math,subprocess,hashlib,shutil,ast
from pathlib import Path
P=Path.cwd();R=P.parent.parent/'work/model-conversion';O=P/'dist/assets/vfx-expanded';OUT=O
sys.path.insert(0,str(R/'pydeps'));os.environ['DOTNET_ROOT']=str(R/'dotnet')
from PIL import Image
m=json.loads((P/'source-assets/vfx-original/manifest.json').read_text());copies=set();missing=set();textures=m["textures"]
for filename,names in [(R/'export-original-vfx.py',{'strings','clean','value','normalize'}),(R/'make-runtime-recipes.py',{'val','curve','finite','norm'}),(R/'vfx-expansion/build-threats.py',{'asset','shadervalue','shader','recipe'})]:
 tree=ast.parse(filename.read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name in names],type_ignores=[]),str(filename),'exec'))
systems=json.loads((R/'particle-data/Jinx-systems.json').read_text());system='Characters/Jinx/Skins/Skin0/Particles/Jinx_Base_R_Rocket_Child'
original=systems[system]['definition'];rows=[]
for e in original['complexEmitterDefinitionData']:
 if e.get('disabled'):continue
 r=recipe(e,'Jinx_Base_R_Rocket_Child');single=bool(e.get('isSingleParticle',False));r.update(leagueYUp=True,flightFrame=True,single=single,continuous=not single,burstCount=1,emissionMode='single' if single else 'continuous',boundToPhase=True);rows.append(r)
for rel in copies:
 target=O/rel
 if not target.exists():
  source=P/'dist/assets/vfx-original'/rel
  if not source.exists():raise Exception('Missing original asset '+str(source))
  target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(source,target)
runtime=P/'source-assets/runtime-recipes.json';rt=json.loads(runtime.read_text());rt['champions']['Jinx']['R']['rocketChild']=rows
for name,slots in rt['champions'].items():
 for slot,phases in slots.items():
  for phase,recipes in phases.items():
   for r in recipes:
    r['disabled']=bool(r.get('disabled') or r.get('raw',{}).get('disabled'))
    if name in ['Jinx','Ashe'] and slot=='R' and phase in ['missile','booster','rocketChild']:r['flightFrame']=True
    if name=='Caitlyn' and slot=='Q' and phase=='missile':r['flightFrame']=True
    if name=='Caitlyn' and slot=='Q' and phase=='missile' and r.get('meshAnimated'):r['reverseMesh']=True
runtime.write_text(json.dumps(rt,separators=(',',':'))+'\n')
(P/'docs/vfx-source/jinx-rocket-child-original.json').write_text(json.dumps({'source':system,'definition':original,'enabledEmitters':[r['name'] for r in rows],'textures':sorted(copies)},indent=2)+'\n')
print(json.dumps({'enabledEmitters':[r['name'] for r in rows],'textures':sorted(copies),'missing':sorted(missing)}))

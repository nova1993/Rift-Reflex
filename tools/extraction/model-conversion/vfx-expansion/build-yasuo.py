import os,sys,json,math,struct,subprocess,hashlib,ast
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent;D=X/'deliverables/yasuo';O=D/'assets/vfx-yasuo';O.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R);os.environ['DOTNET_ROOT']=str(R/'dotnet')
from cdtb.wad import Wad
from PIL import Image
for filename,names in [(R/'export-original-vfx.py',{'strings','clean','value','normalize'}),(R/'make-runtime-recipes.py',{'val','curve','finite','norm'}),(R/'convert-particle-meshes.py',{'vecnorm','glb','scb'}),(X/'build-threats.py',{'asset','shadervalue','shader'})]:
 tree=ast.parse(filename.read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name in names],type_ignores=[]),str(filename),'exec'))
source=json.loads((X/'inputs/Yasuo-systems.json').read_text());by={k.rsplit('/',1)[-1].lower():k for k in source}
spec={'Q':{'cast':['Q_WindStrike'],'second':['Q_windstrike_02'],'missile':['Q_wind_mis'],'impact':['Q_hit_tar'],'tornadoImpact':['Q_wind_hit_tar']},'W':{'field':['W_windwall1'],**{'rank'+str(i):['W_windwall'+str(i)] for i in range(2,6)},'impact':['W_windwall_big_impact']},'E':{'cast':['E_Dash'],'impact':['E_dash_hit']}}
selected={by[('Yasuo_Base_'+s).lower()]:source[by[('Yasuo_Base_'+s).lower()]] for ph in spec.values() for suffs in ph.values() for s in suffs}
needed={v.lower() for s in selected.values() for v in strings(s['definition']) if v.lower().endswith(('.tex','.dds','.png','.scb','.sco','.skn','.skl','.anm'))};hashes={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p in needed or p.endswith('.subchunktoc'):hashes[int(h,16)]=p
wp=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions/Yasuo.wad.client');w=Wad(str(wp),hashes);extracted={};raw=X/'yasuo-source'
with wp.open('rb') as f:
 for e in w.files:
  if e.path not in needed:continue
  p=raw/e.path;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(e.read_data(f,w.subchunk_toc));extracted[e.path]=p
textures={};meshes={};errors=[]
for original,p in extracted.items():
 try:
  name=p.stem+'-'+hashlib.sha1(original.encode()).hexdigest()[:6]
  if p.suffix in ['.tex','.dds','.png']:
   if p.suffix=='.tex':subprocess.run([str(R/'tex2dds.exe'),str(p)],check=True,capture_output=True);src=p.with_suffix('.dds')
   else:src=p
   im=Image.open(src).convert('RGBA');rel='textures/'+name+'.png';dest=O/rel;dest.parent.mkdir(exist_ok=True);im.save(dest,optimize=True);mn,mx=im.getextrema()[3];textures[original]={'file':rel,'width':im.width,'height':im.height,'alphaMin':mn,'alphaMax':mx,'bytes':dest.stat().st_size}
  elif p.suffix=='.scb':
   rel='meshes/'+name+'.glb';dest=O/rel;dest.parent.mkdir(exist_ok=True);meta=scb(p,dest);meshes[original]={'glb':rel,'runtimeSupported':True,'conversion':meta,'bytes':dest.stat().st_size}
  else:errors.append({'source':original,'reason':'unsupported mesh/animation type'})
 except Exception as e:errors.append({'source':original,'reason':str(e)})
m={'textures':textures,'meshes':meshes};copies=set();out={'version':2,'championId':6,'champions':{'Yasuo':{}},'notes':['All source emitter sets retained, no six-emitter cap. renderable=false entries are disabled, invisible, missing or require unsupported screen distortion.','Q.cast is first thrust; Q.second is extra second-thrust swirl; Q.missile is Q3 tornado only. Q.impact and Q.tornadoImpact differ.','W.field is rank1. Use exactly one of field/rank2/rank3/rank4/rank5. W cast activation source has no visible art.','Preserve original mesh positions/UVs/COLOR_0 and source Euler rotations. These curved meshes make the tornado and wind-wall silhouette; no primitive replacements.','EmitterDuration is authored spawn interval, not full gameplay duration. Do not emit every frame or overwrite each interval with parent lifetime. Retire existing particles naturally unless gameplay binding requires removal.','Original shader and probability parameters are in raw/shader. Simplified renderer cannot claim pixel-identical fidelity. Distortion emitters are explicitly flagged unsupported.','Scale client positions/velocities/sprite sizes once by worldScale. Mesh size is dimensionless, geometry itself uses client units. Rotations are degrees.']}
def recipe(e,system,phase):
 ne=normalize(e);ne['meshAssets']=[{'source':v.lower(),**meshes[v.lower()]} for v in strings(e.get('primitive',{})) if v.lower() in meshes];ne['uniformScale']=bool(e.get('isUniformScale',False))
 if ne['file']:
  r=norm(ne,system)
  for field in ['texture','mesh','paletteTexture']:
   if r.get(field):r[field]=r[field].replace('vfx-original/','vfx-yasuo/')
  r['renderable']=not bool(e.get('disabled')) and val(e.get('particleLifetime'),1)>0
 else:r={'system':system,'name':e.get('emitterName',''),'renderable':False}
 r['shader']=shader(e)
 def fix(v):
  if isinstance(v,str):return v.replace('vfx-expanded/','vfx-yasuo/')
  if isinstance(v,list):return [fix(a) for a in v]
  if isinstance(v,dict):return {k:fix(a) for k,a in v.items()}
  return v
 r['shader']=fix(r['shader']);r['raw']=e;r['disabled']=bool(e.get('disabled',False));r['requiresDistortion']=bool(e.get('distortionDefinition'));r['renderable']=r['renderable'] and not r['requiresDistortion']
 single=bool(e.get('isSingleParticle',False));duration=e.get('lifetime');rate=val(e.get('rate'),1);continuous=not single and duration is not None and duration>.2
 r.update(single=single,continuous=continuous,burstCount=1 if single else max(1,round(rate*(duration if duration is not None else .05))),emissionMode='single' if single else 'continuous' if continuous else 'burst',boundToPhase=phase in ['missile','field','rank2','rank3','rank4','rank5'],alignToTravel=False,travelAxis='z',bindWeightCurve=shadervalue(e.get('bindWeight'),0))
 return r
for ability,phases in spec.items():
 out['champions']['Yasuo'][ability]={}
 for phase,suffs in phases.items():
  es=[]
  for suff in suffs:
   key=by[('Yasuo_Base_'+suff).lower()];s=source[key]['definition']
   es.extend(recipe(e,key.rsplit('/',1)[-1],phase) for e in s.get('complexEmitterDefinitionData',[])+s.get('simpleEmitterDefinitionData',[]))
  out['champions']['Yasuo'][ability][phase]=es
out['blendDefinitions']=json.loads((X/'deliverables/threat-recipes.json').read_text())['blendDefinitions']
(D/'yasuo-recipes.json').write_text(json.dumps(out,separators=(',',':')))
(D/'yasuo-original-systems.json').write_text(json.dumps(selected,separators=(',',':')))
summary={'sourceWad':str(wp),'textures':textures,'meshes':meshes,'missing':sorted(needed-set(extracted)),'errors':errors,'assetBytes':sum(p.stat().st_size for p in O.rglob('*') if p.is_file()),'systemCount':len(selected),'emitterCount':sum(len(es) for ph in out['champions']['Yasuo'].values() for es in ph.values())}
(D/'yasuo-provenance.json').write_text(json.dumps(summary,indent=2));print(json.dumps({k:v for k,v in summary.items() if k not in ['textures','meshes']},indent=2))

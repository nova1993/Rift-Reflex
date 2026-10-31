import os,sys,json,math,ast,hashlib,subprocess
from pathlib import Path
P=Path(__file__).resolve().parent;R=P.parent;A=R.parent.parent/'outputs/arcane-survivors/dist/assets';O=P/'assets/vfx-vi-charge';O.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R);os.environ['DOTNET_ROOT']=str(R/'dotnet')
from cdtb.wad import Wad
from PIL import Image
for filename,names in [(R/'export-original-vfx.py',{'strings','clean','value','normalize'}),(R/'make-runtime-recipes.py',{'val','curve','finite','norm'}),(R/'vfx-expansion/build-threats.py',{'asset','shadervalue','shader'}),(R/'mobility-vfx/export-mobility-vfx.py',{'dynamic','recipe'})]:
 tree=ast.parse(filename.read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name in names],type_ignores=[]),str(filename),'exec'))
source=json.loads((R/'particle-data/Vi-systems.json').read_text());phases={'charge':['Vi_Base_Q_Channel_L'],'chargeRays':['Vi_Base_Q_Channel_02'],'expire':['Vi_Base_Q_Expire']}
selected={k:v for k,v in source.items() if k.rsplit('/',1)[-1] in sum(phases.values(),[])}
needed={v.lower() for s in selected.values() for v in strings(s['definition']) if v.lower().endswith(('.tex','.dds','.png'))}
hashes={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p in needed or p.endswith('.subchunktoc'):hashes[int(h,16)]=p
textures={};meshes={};refs={};copies=set();missing=[];reuse=[];extracted={}
for original in needed:
 rel='textures/'+Path(original).stem+'-'+hashlib.sha1(original.encode()).hexdigest()[:6]+'.png'
 found=next((A/folder/rel for folder in ['vfx-original','vfx-expanded','vfx-mobility','vfx-yasuo'] if (A/folder/rel).exists()),None)
 if found:
  im=Image.open(found);mn,mx=im.convert('RGBA').getextrema()[3];textures[original]={'file':rel,'width':im.width,'height':im.height,'alphaMin':mn,'alphaMax':mx,'bytes':found.stat().st_size};refs[rel]=found.relative_to(A).as_posix();reuse.append(refs[rel])
pending=needed-set(textures);wadpath=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions/Vi.wad.client');wad=Wad(str(wadpath),hashes)
with wadpath.open('rb') as f:
 for e in wad.files:
  if e.path not in pending:continue
  dest=P/'source'/Path(e.path).name;dest.parent.mkdir(exist_ok=True);dest.write_bytes(e.read_data(f,wad.subchunk_toc));extracted[e.path]=dest
for original in sorted(pending):
 if original not in extracted:missing.append(original);continue
 src=extracted[original]
 if src.suffix=='.tex':subprocess.run([str(R/'tex2dds.exe'),str(src)],capture_output=True,check=True);src=src.with_suffix('.dds')
 im=Image.open(src).convert('RGBA');rel='textures/'+Path(original).stem+'-'+hashlib.sha1(original.encode()).hexdigest()[:6]+'.png';dest=O/rel;dest.parent.mkdir(exist_ok=True);im.save(dest,optimize=True);mn,mx=im.getextrema()[3];textures[original]={'file':rel,'width':im.width,'height':im.height,'alphaMin':mn,'alphaMax':mx,'bytes':dest.stat().st_size};refs[rel]='vfx-vi-charge/'+rel
m={'textures':textures,'meshes':meshes}
def finalrefs(v):
 if isinstance(v,str):
  for prefix in ['vfx-mobility/','vfx-expanded/','vfx-original/']:
   if v.startswith(prefix):return refs.get(v[len(prefix):],v)
  return v
 if isinstance(v,list):return [finalrefs(x) for x in v]
 if isinstance(v,dict):return {k:finalrefs(x) for k,x in v.items()}
 return v
out={'version':3,'source':'Original installed League16.21 Vi base charge emitter definitions. Existing textures are reused by path; newly needed TEX files decoded without recoloring.','champions':{'Vi':{'Q':{}}},'notes':['charge = Vi_Base_Q_Channel_L seven original emitters. chargeRays is alternate/additional Q_Channel_02 two-emitter system; avoid layering both blindly because source attachment sequencing is not recovered.','Suggested charge anchor L_Buffbone_Glb_Hand_Loc exists in original Vi rig. Exact gameplay bone attachment is not encoded in these VFX definitions and must be visually validated.','Keep original cast1 arm-mesh and missile6 release recipes. Charge effects must be created once on charge start, followed through hold, and stopped on release/cancel; do not recreate each frame.','Unsupported no-texture steam emitters are retained with renderable=false; do not replace them with generic particles.','Emitter lifetime differs from player hold duration. Preserve authored per-emitter timing; stop phase on release.','No charge emitter here requires an attached skinned owner mesh.'],'reuse':{'cast':'existing runtime-recipes.champions.Vi.Q.cast','missile':'existing runtime-recipes.champions.Vi.Q.missile','impact':'existing runtime-recipes.champions.Vi.Q.impact'}}
for phase,systemnames in phases.items():
 es=[]
 for name in systemnames:
  key=next(k for k in selected if k.endswith('/'+name));definition=selected[key]['definition']
  for e in definition.get('complexEmitterDefinitionData',[])+definition.get('simpleEmitterDefinitionData',[]):
   rec=recipe(e,name,phase);rec['boundToPhase']=phase.startswith('charge');rec['sourceBin']=selected[key]['sourceBin'];rec['sourceSystem']=key
   if not rec.get('texture'):rec['renderable']=False;rec['unsupportedReason']='No texture or material resolved in original source; engine default unknown.'
   es.append(finalrefs(rec))
 out['champions']['Vi']['Q'][phase]=es
existing=json.loads((A/'vfx-original/runtime-recipes.json').read_text());out['blendDefinitions']=existing.get('blendDefinitions',{})
(P/'vi-charge-recipes.json').write_text(json.dumps(out,separators=(',',':')));(P/'vi-charge-original-systems.json').write_text(json.dumps(selected,separators=(',',':')))
summary={'systems':len(selected),'phases':{k:len(v) for k,v in out['champions']['Vi']['Q'].items()},'newTextureCount':len(extracted),'newTextureBytes':sum(p.stat().st_size for p in O.rglob('*.png')),'reusedTextures':sorted(set(reuse)),'missing':missing,'unsupportedEmitters':[{'phase':phase,'name':e['name'],'reason':e.get('unsupportedReason')} for phase,es in out['champions']['Vi']['Q'].items() for e in es if not e.get('renderable')],'requiresOwnerSkinnedMesh':any(e.get('requiresOwnerSkinnedMesh') for es in out['champions']['Vi']['Q'].values() for e in es),'sourcePaths':sorted(needed),'assetPaths':refs}
(P/'vi-charge-vfx-validation.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))

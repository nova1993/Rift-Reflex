import os,sys,json,math,struct,subprocess,hashlib,ast
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent/'model-conversion';V=R/'vfx-expansion';D=X/'deliverables';O=D/'assets/vfx-enemies-expanded';O.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R);os.environ['DOTNET_ROOT']=str(R/'dotnet')
from cdtb.wad import Wad
from PIL import Image
for filename,names in [(R/'export-original-vfx.py',{'strings','clean','value','normalize'}),(R/'make-runtime-recipes.py',{'val','curve','finite','norm'}),(R/'convert-particle-meshes.py',{'vecnorm','glb','scb'}),(V/'build-threats.py',{'asset','shadervalue','shader'})]:
 tree=ast.parse(filename.read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name in names],type_ignores=[]),str(filename),'exec'))
spec={'Ezreal': {'Q': {'cast': ['Q_bow'], 'missile': ['Q_mis'], 'impact': ['Q_tar']}}, 'Blitzcrank': {'Q': {'cast': ['Q_cas'], 'missile': ['Q_mis'], 'return': ['Q_mis_return'], 'hand': ['Q_mis_01']}}, 'Thresh': {'Q': {'cast': ['Q_Cast', 'Q_Blade_Cast'], 'missile': ['Q_whip_beam'], 'pull': ['Q_whip_pull_beam'], 'break': ['Q_whip_break_beam'], 'impact': ['Q_stab_tar']}}, 'Ahri': {'E': {'cast': ['E_cas'], 'missile': ['E_mis'], 'impact': ['E_tar'], 'field': ['E_buf']}}, 'Xerath': {'E': {'missile': ['E_mis'], 'impact': ['E_tar'], 'explosion': ['E_Explosion']}}, 'Velkoz': {'Q': {'cast': ['Q_cas'], 'missile': ['Q_mis'], 'childOrbit': ['Q_mis_purple'], 'impact': ['Q_Missile_tar'], 'split': ['Q_SplitExplosion'], 'splitImplosion': ['Q_SplitImplosion'], 'splitMissile': ['Q_Split_mis'], 'splitTelegraph': ['Q_EndIndicator']}}}
sources={n:json.loads((X/'source'/(n+'-systems.json')).read_text()) for n in spec};by={n:{k.rsplit('/',1)[-1].lower():k for k in s} for n,s in sources.items()}
selected={by[n][(n+'_Base_'+s).lower()]:sources[n][by[n][(n+'_Base_'+s).lower()]] for n,spells in spec.items() for ph in spells.values() for suffs in ph.values() for s in suffs}
needed={v.lower() for s in selected.values() for v in strings(s['definition']) if v.lower().endswith(('.tex','.dds','.png','.scb','.sco','.skn','.skl','.anm'))};hashes={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p in needed or p.endswith('.subchunktoc'):hashes[int(h,16)]=p
B=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL');extracted={};origin={};raw=X/'source'
for wp in [*[B/'Champions'/(n+'.wad.client') for n in spec],B/'Global.wad.client',B/'DATA.wad.client']:
 if len(extracted)==len(needed):break
 w=Wad(str(wp),hashes)
 with wp.open('rb') as f:
  for e in w.files:
   if e.path not in needed or e.path in extracted:continue
   p=raw/e.path;p.parent.mkdir(parents=True,exist_ok=True);data=e.read_data(f,w.subchunk_toc)
   if data is None:continue
   p.write_bytes(data);extracted[e.path]=p;origin[e.path]=str(wp.relative_to(B))
textures={};meshes={};errors=[]
for original,p in extracted.items():
 try:
  name=p.stem+'-'+hashlib.sha1(original.encode()).hexdigest()[:6]
  if p.suffix in ['.tex','.dds','.png']:
   if p.suffix=='.tex':subprocess.run([str(R/'tex2dds.exe'),str(p)],check=True,capture_output=True);src=p.with_suffix('.dds')
   else:src=p
   im=Image.open(src).convert('RGBA');rel='textures/'+name+'.png';dest=O/rel;dest.parent.mkdir(exist_ok=True);im.save(dest,optimize=True);mn,mx=im.getextrema()[3];textures[original]={'file':rel,'width':im.width,'height':im.height,'alphaMin':mn,'alphaMax':mx,'bytes':dest.stat().st_size,'sourceWad':origin[original],'sourceSha256':hashlib.sha256(p.read_bytes()).hexdigest(),'channelExtrema':im.getextrema()}
  elif p.suffix=='.scb':
   rel='meshes/'+name+'.glb';dest=O/rel;dest.parent.mkdir(exist_ok=True);meta=scb(p,dest);meshes[original]={'glb':rel,'runtimeSupported':True,'conversion':meta,'bytes':dest.stat().st_size,'sourceWad':origin[original],'sourceSha256':hashlib.sha256(p.read_bytes()).hexdigest()}
  elif p.suffix=='.skn':
   rel='meshes/'+name+'.glb';dest=O/rel;dest.parent.mkdir(exist_ok=True);anm=X/'chain-animations';anm.mkdir(exist_ok=True)
   for animation in extracted.values():
    if animation.suffix=='.anm':(anm/animation.name).write_bytes(animation.read_bytes())
   subprocess.run([str(R/'lol2gltf.exe'),'skn2gltf','--skn',str(p),'--skl',str(p.with_suffix('.skl')),'-g',str(dest),'-a',str(anm)],check=True,capture_output=True)
   blob=dest.read_bytes();g=json.loads(blob[20:20+struct.unpack_from('<I',blob,12)[0]]);clips=[{'index':i,'name':a.get('name',''),'duration':max(g['accessors'][s['input']].get('max',[0])[0] for s in a['samplers'])} for i,a in enumerate(g.get('animations',[]))]
   meshes[original]={'glb':rel,'runtimeSupported':True,'bytes':dest.stat().st_size,'sourceWad':origin[original],'sourceSha256':hashlib.sha256(p.read_bytes()).hexdigest(),'animations':clips,'note':'Original rig, vertices, UVs and ANM; load Scene0 and Animation0, then assign emitter material.'}
  elif p.suffix not in ['.skl','.anm']:errors.append({'source':original,'reason':'unsupported mesh/animation type'})
 except Exception as e:errors.append({'source':original,'reason':str(e)})
m={'textures':textures,'meshes':meshes};copies=set()
def dynamic(v,default):
 t,vs=curve(v);tabs=v.get('dynamics',{}).get('probabilityTables',[]) if isinstance(v,dict) else []
 return {'constant':val(v,default),'times':t,'values':vs,'probabilityTables':tabs}
def recipe(e,system,phase):
 ne=normalize(e);ne['meshAssets']=[{'source':v.lower(),**meshes[v.lower()]} for v in strings(e.get('primitive',{})) if v.lower() in meshes];ne['uniformScale']=bool(e.get('isUniformScale',False))
 if ne['file']:
  r=norm(ne,system)
  for field in ['texture','mesh','paletteTexture']:
   if r.get(field):r[field]=r[field].replace('vfx-original/','vfx-enemies-expanded/')
  r['renderable']=not bool(e.get('disabled')) and val(e.get('particleLifetime'),3)!=0
 else:r={'system':system,'name':e.get('emitterName',''),'renderable':False}
 r['shader']=shader(e)
 def fix(v):
  if isinstance(v,str):return v.replace('vfx-expanded/','vfx-enemies-expanded/')
  if isinstance(v,list):return [fix(a) for a in v]
  if isinstance(v,dict):return {k:fix(a) for k,a in v.items()}
  return v
 r['shader']=fix(r['shader']);r['shader']['baseUv']['pivot']=e.get('uvTransformCenter',[.5,.5]);r['raw']=e;r['disabled']=bool(e.get('disabled',False));r['requiresDistortion']=bool(e.get('distortionDefinition'));r['requiresOwnerSkinnedMesh']=ne['primitive']=='VfxPrimitiveAttachedMesh'
 if r['requiresDistortion'] or r['requiresOwnerSkinnedMesh']:r['renderable']=False
 r['birthParameters']={k:dynamic(e.get(k),default) for k,default in [('birthScale0',[1,1,1]),('birthRotation0',[0,0,0]),('birthColor',[1,1,1,1]),('birthVelocity',[0,0,0]),('birthRotationalVelocity0',[0,0,0]),('birthAcceleration',[0,0,0]),('birthUVOffset',[0,0]),('birthUvScrollRate',[0,0]),('particleLifetime',3)]}
 r['lifetimeParameters']={k:dynamic(e.get(k),default) for k,default in [('scale0',[1,1,1]),('Color',[1,1,1,1]),('bindWeight',0),('velocity',[0,0,0]),('acceleration',[0,0,0]),('drag',[0,0,0]),('rotation0',[0,0,0])]}
 r['requiresBeamEndpoints']=ne['primitive']=='VfxPrimitiveBeam';r['requiresRayEndpoints']=ne['primitive']=='VfxPrimitiveRay';r['requiresPlanarProjection']=ne['primitive']=='VfxPrimitivePlanarProjection';r['childSystems']=e.get('childParticleSetDefinition',{});r['spawnShape']=e.get('SpawnShape',{});r['translationOverride']=e.get('translationOverride',[0,0,0]);r['postRotateOrientationAxis']=e.get('postRotateOrientationAxis',[0,0,0]);r['hasPostRotateOrientation']=bool(e.get('hasPostRotateOrientation',False));r['textureFlipU']=bool(e.get('TextureFlipU',False));r['textureFlipV']=bool(e.get('TextureFlipV',False));r['colorRenderFlags']=e.get('colorRenderFlags',0);r['meshRenderFlags']=e.get('meshRenderFlags',0)
 single=bool(e.get('isSingleParticle',False));duration=e.get('lifetime');rate=val(e.get('rate'),0);continuous=not single and (duration is None or duration>.2)
 r.update(leagueYUp=True,single=single,continuous=continuous,burstCount=max(0,round(rate if single else rate*(duration if duration is not None else .05))),emissionMode='single' if single else 'continuous' if continuous else 'burst',boundToPhase=phase in ['dash','field','ready','missile','bolt','avatar','pull'],alignToTravel=False,travelAxis='z',bindWeightCurve=shadervalue(e.get('bindWeight'),0))
 return r
out={'version':3,'champions':{},'notes':['Complete original base emitter sets. No invented 3D geometry or generic recoloring.','Client coordinates are Y-up; local forward convention is +Z. Keep original XYZ Euler inside effect-root yaw. Mesh dimensions are dimensionless birthScale multiplied with original client-unit vertices; apply .01 world scale once.','birthParameters are sampled once at particle birth. Their probability tables map uniform draws onto keyValues multipliers; empty tables mean multiplier1. Do not replace random bases [1,1,90] with fixed1degree rotations. Preserve negative scale and angular values.','lifetimeParameters are independent over-life partners. Color multiplies sampled birthColor; scale0 multiplies sampled birthScale0. Do not multiply constantValue twice when using a dynamics value.','SingleParticle rate denotes burst particle count. EmitterDuration is emission interval, not particle lifetime. Stop emitting when duration ends while existing particles finish.','boundToPhase only ties effect-system lifetime. Individual particles follow owner displacement by authored bindWeight (0 leaves trails in world,1 fully follows). Do not lock all particles to moving owner.','Ahri R dash uses R_mis. R_mis_02 is the automatically fired damage bolt per AhriRMissile record and must not be used as body trail.','Sylas W dash is an attached-mesh shader effect on his actual current skinned pose. requiresOwnerSkinnedMesh cannot be represented by a billboard; renderable=false until runtime implements the owner overlay.','requiresDistortion needs scene-color sampling, not direct display of normal-map RGB. Other shader parameters remain exact source values; shader equations are not fully reverse engineered.'],'sources':['https://wiki.divineskins.gg/en/docs/lol/vfx-bins/bin-dictionary','https://wiki.leaguetoolkit.dev/editor/vfx-editor/reference/']}
for name,spells in spec.items():
 out['champions'][name]={}
 for ability,phases in spells.items():
  out['champions'][name][ability]={}
  for phase,suffs in phases.items():
   es=[]
   for suff in suffs:
    key=by[name][(name+'_Base_'+suff).lower()];s=sources[name][key]['definition'];es.extend(recipe(e,key.rsplit('/',1)[-1],phase) for e in s.get('complexEmitterDefinitionData',[])+s.get('simpleEmitterDefinitionData',[]))
   out['champions'][name][ability][phase]=es
out['blendDefinitions']=json.loads((V/'deliverables/threat-recipes.json').read_text())['blendDefinitions']
(D/'enemy-expanded-recipes.json').write_text(json.dumps(out,separators=(',',':')));(D/'enemy-expanded-original-systems.json').write_text(json.dumps(selected,separators=(',',':')))
out['notes']=[n for n in out['notes'] if not n.startswith(('Ahri R','Sylas W'))]
(D/'enemy-expanded-recipes.json').write_text(json.dumps(out,separators=(',',':')))
summary={'textures':textures,'meshes':meshes,'missing':sorted(needed-set(extracted)),'errors':errors,'assetBytes':sum(p.stat().st_size for p in O.rglob('*') if p.is_file()),'systemCount':len(selected),'emitterCount':sum(len(es) for n in out['champions'].values() for ph in n.values() for es in ph.values())}
(D/'enemy-expanded-provenance.json').write_text(json.dumps(summary,indent=2));print(json.dumps({k:v for k,v in summary.items() if k not in ['textures','meshes']},indent=2))

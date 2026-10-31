import json,ast,shutil,copy,math,sys,subprocess,os,hashlib
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent;OLD=R.parent.parent/'outputs/arcane-survivors/dist/assets/vfx-original';D=X/'deliverables';O=D/'assets/vfx-expanded';O.mkdir(parents=True,exist_ok=True)
ARCHIVE=OLD.parent.parent.parent/'source-assets/vfx-original';m=json.loads((ARCHIVE/'manifest.json').read_text());textures=m['textures'];sys.path.insert(0,str(R/'pydeps'));os.environ['DOTNET_ROOT']=str(R/'dotnet')
from PIL import Image
# Reuse pure normalizers only; never execute their old output-writing entry points.
for filename,names in [('export-original-vfx.py',{'clean','value','normalize'}),('make-runtime-recipes.py',{'val','curve','finite','norm'})]:
 tree=ast.parse((R/filename).read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name in names],type_ignores=[]),filename,'exec'))
spec={
 'Jinx':{'W':{'cast':['W_Cas'],'missile':['W_Mis'],'impact':['W_Tar']},'R':{'cast':['R_Cas'],'missile':['R_Mis'],'booster':['R_Booster'],'impact':['R_Tar']}},
 'Caitlyn':{'Q':{'cast':['Q_cas'],'missile':['Q_mis'],'penetrated':['Q_mis2'],'impact':['Q_tar'],'impactAfterFirst':['Q_2_tar']}},
 'Jayce':{'Q':{'missile':['OrbLightning'],'impact':['Q_range_xp'],'empowered':['OrbLightningCharged'],'empoweredImpact':['Q_range_xp_gate']}}}
source={n:json.loads((R/'particle-data'/(n+'-systems.json')).read_text()) for n in spec};out={'version':2,'champions':{},'source':'Installed client base-skin VfxSystemDefinitionData; complete emitter sets, including original shader fields and children.','notes':['No six-emitter cap. Do not play all branch phases simultaneously.','Caitlyn Q penetrated replaces initial missile after first target hit. Jayce Q empowered replaces ordinary cannon missile after gate; hammer landing is excluded.','Jinx R booster is separate from initial missile; trigger according to original acceleration stage rather than always stacking all emitters.','sourceBlendMode maps exactly via blendDefinitions; mode0 and4 differ in source-alpha multiplication.','Runtime shader mathematics not fully reconstructed: shaderRaw is authoritative original parameter data, and documented formulas are distinguished from hypotheses in shader-audit.json.']};allsel={};copies=set();missing=set()
def strings(x):
 if isinstance(x,str):yield x
 elif isinstance(x,list):
  for v in x:yield from strings(v)
 elif isinstance(x,dict):
  for v in x.values():yield from strings(v)
def asset(path):
 p=path.lower();info=m['textures'].get(p)
 if not info:return None
 copies.add(info['file']);return 'vfx-expanded/'+info['file']
def shadervalue(v,default):
 if v is None:return {'constant':default,'times':[],'values':[]}
 t,values=curve(v);return {'constant':val(v,default),'times':t,'values':values}
def shader(e):
 er=e.get('alphaErosionDefinition',{});pal=e.get('paletteDefinition',{});mul=e.get('textureMult',{});raw={k:v for k,v in e.items() if k in ['particleColorTexture','colorLookUpTypeX','colorLookUpTypeY','colorLookUpOffsets','colorLookUpScales','paletteDefinition','alphaErosionDefinition','textureMult','birthUvScrollRate','particleUVScrollRate','emitterUvScrollRate','birthUVOffset','uvScale','uvRotation','uvTransformCenter','uvScrollClamp','uvMode','texAddressModeBase','reflectionDefinition','distortionDefinition','modulationFactor','alphaRef','miscRenderFlags','depthBiasFactors','materialOverrideDefinitions','CustomMaterial']}
 return {'colorLookup':{'texture':asset(e.get('particleColorTexture','')),'typeX':e.get('colorLookUpTypeX',1),'typeY':e.get('colorLookUpTypeY',0),'offsets':e.get('colorLookUpOffsets',[0,0]),'scales':e.get('colorLookUpScales',[1,1])},'palette':{'texture':asset(pal.get('paletteTexture','')),'data':pal},'erosion':{'texture':asset(er.get('erosionMapName','')),'drive':shadervalue(er.get('erosionDriveCurve'),0),'channelMixer':val(er.get('erosionMapChannelMixer'),[1,0,0,0]),'featherIn':er.get('erosionFeatherIn'),'featherOut':er.get('erosionFeatherOut'),'data':er},'multiply':{'texture':asset(mul.get('textureMult','')),'data':mul},'baseUv':{'scroll':shadervalue(e.get('birthUvScrollRate'),[0,0]),'scale':shadervalue(e.get('uvScale'),[1,1]),'offset':shadervalue(e.get('birthUVOffset'),[0,0]),'rotation':shadervalue(e.get('uvRotation'),0),'pivot':e.get('uvTransformCenter',[0,0]),'addressMode':e.get('texAddressModeBase',0),'clampScroll':bool(e.get('uvScrollClamp',False))},'raw':raw}
def recipe(e,system):
 tp=e.get('texture','').lower()
 if tp and tp not in m['textures']:
  src=R/'extracted'/tp
  if src.exists():
   dds=src.with_suffix('.dds')
   if not dds.exists():subprocess.run([str(R/'tex2dds.exe'),str(src)],check=True,capture_output=True)
   im=Image.open(dds).convert('RGBA');rel='textures/'+src.stem+'-'+hashlib.sha1(tp.encode()).hexdigest()[:6]+'.png';dest=O/rel;dest.parent.mkdir(exist_ok=True);im.save(dest,optimize=True);m['textures'][tp]={'file':rel,'width':im.width,'height':im.height,'alphaMin':im.getextrema()[3][0],'alphaMax':im.getextrema()[3][1]}
 ne=normalize(e);ne['meshAssets']=[{'source':v.lower(),**m['meshes'][v.lower()]} for v in strings(e.get('primitive',{})) if v.lower() in m['meshes']];ne['uniformScale']=bool(e.get('isUniformScale',False))
 if ne['file']:
  re=norm(ne,system);re['texture']=re['texture'].replace('vfx-original/','vfx-expanded/');copies.add(ne['file']);re['renderable']=True
  if re['mesh']:copies.add(re['mesh'].replace('vfx-original/',''));re['mesh']=re['mesh'].replace('vfx-original/','vfx-expanded/')
  if re.get('paletteTexture'):re['paletteTexture']=re['paletteTexture'].replace('vfx-original/','vfx-expanded/')
 else:re={'system':system,'name':e.get('emitterName',''),'renderable':False,'sourcePrimitive':e.get('primitive',{}).get('__type'),'raw':e};missing.add(e.get('texture','')) if e.get('texture') else None
 re['shader']=shader(e);re['raw']=e
 for s in strings(e):
  if s.lower() in m['textures']:copies.add(m['textures'][s.lower()]['file'])
 return re
for n,spells in spec.items():
 by={k.rsplit('/',1)[-1].lower():k for k in source[n]};out['champions'][n]={}
 for a,phases in spells.items():
  out['champions'][n][a]={}
  for ph,suffs in phases.items():
   es=[]
   for suff in suffs:
    key=by[(n+'_base_'+suff).lower()];s=source[n][key];allsel[key]=s
    for e in s['definition'].get('complexEmitterDefinitionData',[])+s['definition'].get('simpleEmitterDefinitionData',[]):
     re=recipe(e,key.rsplit('/',1)[-1]);single=bool(e.get('isSingleParticle',False));duration=e.get('lifetime');rate=val(e.get('rate'),1);continuous=ph in ['missile','booster','penetrated','empowered'] and not single and (duration is None or duration>0.2);re.update(continuous=continuous,single=single,burstCount=1 if single else max(1,round(rate*(duration if duration is not None else .05))),emissionMode='single' if single else 'continuous' if continuous else 'burst',boundToPhase=ph in ['missile','booster','penetrated','empowered'],bindWeightCurve=shadervalue(e.get('bindWeight'),0));es.append(re)
   out['champions'][n][a][ph]=es
# Preserve referenced child systems separately; runtime childParticleSetDefinition holds their timing/attachment.
todo=list(allsel);out['childSystems']={}
while todo:
 key=todo.pop();n=key.split('/')[1]
 for value in strings(allsel[key]['definition']):
  if value in source[n] and value not in allsel:
   allsel[value]=source[n][value];todo.append(value);out['childSystems'][value]=[recipe(e,value.rsplit('/',1)[-1]) for e in source[n][value]['definition'].get('complexEmitterDefinitionData',[])]
oldrt=json.loads((OLD/'runtime-recipes.json').read_text());out['blendDefinitions']=oldrt.get('blendDefinitions',{})
for file in copies:
 src=OLD/file;dest=O/file;dest.parent.mkdir(parents=True,exist_ok=True)
 if not src.exists():src=ARCHIVE/file
 if src.exists():shutil.copyfile(src,dest)
 elif not dest.exists():missing.add(file)
(D/'threat-recipes.json').write_text(json.dumps(out,separators=(',',':'))+'\n');(D/'threat-original-systems.json').write_text(json.dumps(allsel,separators=(',',':'))+'\n')
examples=[]
for n,a,ph in [('Jinx','R','impact'),('Jayce','Q','missile'),('Jayce','Q','impact'),('Jinx','W','missile')]:
 es=out['champions'][n][a][ph]
 for e in es:
  if e['shader']['erosion']['texture'] or e['shader']['multiply']['texture'] or e['shader']['palette']['texture']:
   examples.append({'champion':n,'spell':a,'phase':ph,'name':e['name'],'recipe':e})
(D/'shader-examples.json').write_text(json.dumps(examples[:8],indent=2)+'\n')
summary={'systems':len(allsel),'emitters':sum(len(es) for s in out['champions'].values() for a in s.values() for es in a.values()),'childSystems':len(out['childSystems']),'copiedAssets':len(copies),'assetBytes':sum(p.stat().st_size for p in O.rglob('*') if p.is_file()),'missing':sorted(missing)};(D/'threat-summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))


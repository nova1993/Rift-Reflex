import os,sys,json,math,subprocess,hashlib,shutil
from pathlib import Path
R=Path(__file__).resolve().parent
sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R);os.environ['DOTNET_ROOT']=str(R/'dotnet')
from cdtb.wad import Wad
from PIL import Image
OUT=R.parent.parent/'outputs/arcane-survivors/dist/assets/vfx-original'
OUT.mkdir(parents=True,exist_ok=True)
spec={
'Jinx':{
 'BA':['Q_Minigun_Cas_Short','Q_Minigun_Mis','Q_Minigun_Tar'],
 'Q':['Q_Rocket_Cas','Q_Rocket_mis','Q_Rocket_GroundAOE','Q_Rocket_Tar_Unit'],
 'W':['W_Cas','W_Mis','W_Beam','W_Tar'],
 'E':['E_Mis','E_Mine_Set','E_Mine_Idle_Green','E_Mine_Explosion','E_Fire'],
 'R':['R_Cas','R_Mis','R_Booster','R_Tar']},
'Vi':{
 'BA':['BA_1_R','BA_2_L','BA_3_R','BA_Tar'],
 'Q':['Q_Channel_01','Q_mis','Q_tar'],
 'W':['ArmorShred_Hit_1','ArmorShred_Hit_2','ArmorShred'],
 'E':['E_activate_hands_R','E_Cas','E_tar','E_Shockwave_tar'],
 'R':['R_Cas_start','R_Run','R_Jump','R_Land','R_DunkTarget_tar']},
'Ekko':{
 'BA':['BA_Trail_1','BA_hit_tar'],
 'Q':['Q_Mis_Throw','Q_Mis','Q_Mis_Return','Q_Mis_Tar','Q_Aoe_Dilation'],
 'W':['W_Indicator','W_Cas','W_Detonate','W_Shield'],
 'E':['E_Roll_Blur','E_Weapon_Glow','E_Tar','E_Appear'],
 'R':['R_Disappear','R_Tar','R_AOERing','R_RewindIndicator']},
'Caitlyn':{
 'BA':['BA_Cas','BA_mis','BA_tar'],
 'Q':['Q_cas','Q_mis','Q_mis2','Q_tar'],
 'W':['W_trap_set','W_trap_idle_ally','W_Trap_Trigger'],
 'E':['E_cas','E_mis','E_tar'],
 'R':['R_targetting_beam','R_Tar_Indicator_Floor','R_mis','R_tar']},
'Jayce':{
 'BA':['BA_ranged','Range_Basic_Mis','P_charged_hit_ranged','BA_1','BA_2'],
 'Q':['OrbLightning','OrbLightningCharged','Q_range_xp','Q_jump_land'],
 'W':['StaticStorm_aura','StaticStormShock','W_Attk1_Hex_Buff_01'],
 'E':['accel_gate_start','accel_gate_end','ThunderingBlow_Hit'],
 'R':['Stance_Melee','Stance_Range','Model_Swap']},
'Viktor':{
 'BA':['BA_mis','BA_tar'],
 'Q':['Q_mis','Q_tar','Q_shield','Q_Empowered_BA'],
 'W':['W_Cast_Swipe','W_AOE_green','W_Stun'],
 'E':['E_Beam_Origin','E_Beam','E_tar','E_Aug_Mis2'],
 'R':['R_Cas_Halo','R_AOE_Friendly','R_Droid','R_beam','R_AOE_hit']}}
all_systems={n:json.loads((R/'particle-data'/(n+'-systems.json')).read_text()) for n in spec}
selected={};want={};mesh_want={}
def strings(v):
 if isinstance(v,str):yield v
 elif isinstance(v,dict):
  for x in v.values():yield from strings(x)
 elif isinstance(v,list):
  for x in v:yield from strings(x)
for n,abilities in spec.items():
 by={k.rsplit('/',1)[-1].lower():k for k in all_systems[n]};selected[n]={}
 for ability,suffixes in abilities.items():
  keys=[by[(n+'_Base_'+s).lower()] for s in suffixes];selected[n][ability]=keys
  for key in keys:
   for val in strings(all_systems[n][key]['definition']):
    v=val.lower()
    if v.endswith(('.tex','.dds','.png')):want.setdefault(v,set()).add(n)
    elif v.endswith(('.skn','.skl','.scb','.sco','.anm')):mesh_want.setdefault(v,set()).add(n)
# Only these exact assets and subchunk indexes are looked up in the installed WADs.
hashes={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p in want or p in mesh_want or p.endswith('.subchunktoc'):hashes[int(h,16)]=p
final=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL')
wads=[]
for n in spec:wads.append((n,final/'Champions'/(n+'.wad.client')))
for p in [final/'Global.wad.client',final/'DATA.wad.client',final/'Maps/Shipping/Map11.wad.client']:wads.append(('shared',p))
needed=set(want)|set(mesh_want);sources={};extracted={}
for p in needed:
 f=R/'extracted'/p
 if f.exists():extracted[p]=f;sources[p]='previous selective extraction from installed client'
for n,wp in wads:
 missing=needed-set(extracted)
 if not missing:break
 w=Wad(str(wp),hashes)
 with wp.open('rb') as f:
  for e in w.files:
   if e.path not in missing:continue
   p=R/'particle-data/selected-assets'/e.path;p.parent.mkdir(parents=True,exist_ok=True)
   data=e.read_data(f,w.subchunk_toc)
   if data:p.write_bytes(data);extracted[e.path]=p;sources[e.path]=str(wp.relative_to(final.parent.parent))
textures={};fail=[]
for original in sorted(want):
 if original not in extracted:fail.append({'asset':original,'reason':'not present in selected champion/shared WADs'});continue
 src=extracted[original]
 rel=Path('textures')/(src.stem+'-'+hashlib.sha1(original.encode()).hexdigest()[:6]+'.png');dest=OUT/rel;dest.parent.mkdir(parents=True,exist_ok=True)
 try:
  if src.suffix=='.tex':
   dds=src.with_suffix('.dds')
   if not dds.exists():subprocess.run([str(R/'tex2dds.exe'),str(src)],check=True,capture_output=True)
   src=dds
  im=Image.open(src).convert('RGBA');im.save(dest,optimize=True)
  mn,mx=im.getextrema()[3]
  textures[original]={'file':rel.as_posix(),'width':im.width,'height':im.height,'alphaMin':mn,'alphaMax':mx,'bytes':dest.stat().st_size,'sourceWad':sources[original]}
 except Exception as ex:fail.append({'asset':original,'reason':str(ex)})
meshes={}
for original in sorted(mesh_want):
 if original not in extracted:meshes[original]={'available':False,'runtimeSupported':False};continue
 src=extracted[original];rel=Path('meshes')/(src.stem+'-'+hashlib.sha1(original.encode()).hexdigest()[:6]+src.suffix);dst=OUT/rel;dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(src,dst)
 meshes[original]={'file':rel.as_posix(),'bytes':dst.stat().st_size,'format':src.suffix[1:],'available':True,'runtimeSupported':False,'note':'Original mesh/animation dependency; requires mesh converter or League mesh loader.'}
def clean(v):
 if isinstance(v,float):return round(v,6)
 if isinstance(v,dict):return {k:clean(x) for k,x in v.items() if k!='__type'}
 if isinstance(v,list):return [clean(x) for x in v]
 return v
def value(v):
 if not isinstance(v,dict):return clean(v)
 ret={}
 if 'constantValue' in v:ret['constant']=clean(v['constantValue'])
 d=v.get('dynamics',{})
 for key in ['times','values','probabilityTables']:
  if key in d:ret[key]=clean(d[key])
 return ret or clean(v)
def normalize(e):
 texture=e.get('texture','').lower();primitive=e.get('primitive',{});typ=primitive.get('__type','VfxPrimitiveCameraQuad');td=e.get('texDiv',[1,1]);tex=textures.get(texture,{})
 ret={'name':e.get('emitterName',''),'primitive':typ,'texture':texture,'file':tex.get('file'),'blendMode':e.get('blendMode',0),'atlas':{'columns':td[0],'rows':td[1],'frames':e.get('numFrames',1),'fps':e.get('frameRate'),'startFrame':e.get('startFrame',0)},'rate':value(e.get('rate',{})),'particleLifetime':value(e.get('particleLifetime',{})),'lifetime':e.get('lifetime'),'singleParticle':bool(e.get('isSingleParticle',False)),'ground':bool(e.get('isGroundLayer',False)),'directionOriented':bool(e.get('isDirectionOriented',False)),'localOrientation':bool(e.get('particleIsLocalOrientation',False)),'birthScale':value(e.get('birthScale0',{})),'scaleCurve':value(e.get('scale0',{})),'birthVelocity':value(e.get('birthVelocity',{})),'birthColor':value(e.get('birthColor',{})),'color':value(e.get('Color',{})),'birthRotation':value(e.get('birthRotation0',{})),'delay':e.get('timeBeforeFirstEmission',0),'primitiveDefinition':primitive,'raw':e}
 return clean(ret)|{'primitiveDefinition':primitive}
manifest={'schemaVersion':1,'provenance':'Exact base-skin VfxSystemDefinitionData parsed from the user-authorized installed League client; textures decoded from original TEX files without recoloring.','units':'All positions, sizes and velocities remain in League client units. Apply the same scale as the champion model. Time is seconds; rotations are degrees. Curves retain original values.','rendererNotes':['Default primitive without an explicit primitive field is a camera-facing quad. Ground arbitrary quads must lie on XZ; trails need a ribbon along motion.','blendMode is original numeric enum, not asserted equivalent to Bevy AlphaMode. Preserve original colors and texture alpha; check the runtime blend mapping.','texDiv gives atlas columns/rows. numFrames is authored count; fps may be omitted in source. Do not display an entire atlas as one particle.','singleParticle is a one-shot emitter; otherwise rate is particles/second. Lifetime limits the emitter; particleLifetime limits each particle.','Color and birthColor curves are distinct multipliers, not a replacement tint. Missing values mean engine defaults, not zero.','Mesh emitter dependencies are supplied as original files and flagged unsupported until converted. Some systems reference child effects not exported in this selected recipe set.','raw retains all original emitter fields, including palette/erosion/multiply textures, probability tables, UV animation, alpha curves, attachment and render flags.'], 'textures':textures,'meshes':meshes,'champions':{},'unresolvedAssets':fail}
for n,abilities in selected.items():
 manifest['champions'][n]={}
 for ability,keys in abilities.items():
  systems=[]
  for k in keys:
   s=all_systems[n][k];d=s['definition'];systems.append({'name':k.rsplit('/',1)[-1],'path':k,'sourceBin':s['sourceBin'],'emitters':[normalize(e) for e in d.get('complexEmitterDefinitionData',[])+d.get('simpleEmitterDefinitionData',[])]})
  manifest['champions'][n][ability]={'systems':systems}
(OUT/'manifest.json').write_text(json.dumps(manifest,separators=(',',':'))+'\n')
summary={'textures':len(textures),'meshesAndAnimations':len(meshes),'systems':sum(len(v) for a in selected.values() for v in a.values()),'emitters':sum(len(s['emitters']) for c in manifest['champions'].values() for a in c.values() for s in a['systems']),'textureBytes':sum(t['bytes'] for t in textures.values()),'missing':fail}
(OUT/'export-summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))

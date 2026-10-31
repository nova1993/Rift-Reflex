import json,math,re
from pathlib import Path
R=Path(__file__).resolve().parent;O=R.parent.parent/'outputs/arcane-survivors/dist/assets/vfx-original';m=json.loads((O/'manifest.json').read_text())
# Deliberate base-skin phase selection. Multiple form variants are kept out of the same missile phase.
phases={
'Jinx':{
 'BA':{'cast':['Q_Minigun_Cas_Short'],'missile':['Q_Minigun_Mis'],'impact':['Q_Minigun_Tar']},
 'Q':{'cast':['Q_Rocket_Cas'],'missile':['Q_Rocket_mis'],'impact':['Q_Rocket_GroundAOE','Q_Rocket_Tar_Unit']},
 'W':{'cast':['W_Cas'],'missile':['W_Mis'],'impact':['W_Tar']},
 'E':{'cast':['E_Mine_Set'],'missile':['E_Mis'],'field':['E_Mine_Idle_Green'],'impact':['E_Mine_Explosion','E_Fire']},
 'R':{'cast':['R_Cas'],'missile':['R_Mis','R_Booster'],'impact':['R_Tar']}},
'Vi':{
 'BA':{'cast':['BA_1_R'],'impact':['BA_Tar']},
 'Q':{'cast':['Q_Channel_01'],'missile':['Q_mis'],'impact':['Q_tar']},
 'W':{'impact':['ArmorShred_Hit_2'],'field':['ArmorShred']},
 'E':{'cast':['E_activate_hands_R','E_Cas'],'impact':['E_tar','E_Shockwave_tar']},
 'R':{'cast':['R_Cas_start'],'missile':['R_Run','R_Jump'],'impact':['R_Land','R_DunkTarget_tar']}},
'Ekko':{
 'BA':{'cast':['BA_Trail_1'],'impact':['BA_hit_tar']},
 'Q':{'cast':['Q_Mis_Throw'],'missile':['Q_Mis'],'return':['Q_Mis_Return'],'impact':['Q_Mis_Tar'],'field':['Q_Aoe_Dilation']},
 'W':{'cast':['W_Cas'],'field':['W_Indicator'],'impact':['W_Detonate']},
 'E':{'cast':['E_Weapon_Glow'],'missile':['E_Roll_Blur'],'impact':['E_Tar','E_Appear']},
 'R':{'cast':['R_Disappear'],'field':['R_AOERing'],'impact':['R_Tar']}},
'Caitlyn':{
 'BA':{'cast':['BA_Cas'],'missile':['BA_mis'],'impact':['BA_tar']},
 'Q':{'cast':['Q_cas'],'missile':['Q_mis'],'impact':['Q_tar']},
 'W':{'cast':['W_trap_set'],'field':['W_trap_idle_ally'],'impact':['W_Trap_Trigger']},
 'E':{'cast':['E_cas'],'missile':['E_mis'],'impact':['E_tar']},
 'R':{'cast':['R_targetting_beam'],'field':['R_Tar_Indicator_Floor'],'missile':['R_mis'],'impact':['R_tar']}},
'Jayce':{
 'BA':{'cast':['BA_ranged'],'missile':['Range_Basic_Mis'],'impact':['P_charged_hit_ranged'],'melee':['BA_1']},
 'Q':{'missile':['OrbLightning'],'impact':['Q_range_xp'],'melee':['Q_jump_land']},
 'W':{'cast':['W_Attk1_Hex_Buff_01'],'field':['StaticStorm_aura'],'impact':['StaticStormShock']},
 'E':{'cast':['accel_gate_start'],'field':['accel_gate_end'],'impact':['ThunderingBlow_Hit']},
 'R':{'cast':['Stance_Melee'],'impact':['Stance_Range']}},
'Viktor':{
 'BA':{'missile':['BA_mis'],'impact':['BA_tar']},
 'Q':{'missile':['Q_mis'],'impact':['Q_tar'],'field':['Q_shield'],'empowered':['Q_Empowered_BA']},
 'W':{'cast':['W_Cast_Swipe'],'field':['W_AOE_green'],'impact':['W_Stun']},
 'E':{'cast':['E_Beam_Origin'],'missile':['E_Beam'],'impact':['E_tar']},
 'R':{'cast':['R_Cas_Halo'],'field':['R_AOE_Friendly','R_Droid'],'missile':['R_beam'],'impact':['R_AOE_hit']}}}
def val(v,default):
 if isinstance(v,(float,int,list)):return v
 if not isinstance(v,dict):return default
 if 'constantValue' in v:return v['constantValue']
 vs=v.get('dynamics',{}).get('values',[])
 return vs[0] if vs else default
def curve(v):
 d=v.get('dynamics',{}) if isinstance(v,dict) else {};return d.get('times',[]),d.get('values',[])
def finite(v):
 if isinstance(v,float):return round(v,6) if math.isfinite(v) else 0
 if isinstance(v,dict):return {k:finite(x) for k,x in v.items()}
 if isinstance(v,list):return [finite(x) for x in v]
 return v
def rank(e):
 n=e['name'].lower();t=e['texture'].lower();p=e['primitive'];score=0
 if not e['file']:return -100
 if any(x in n for x in ['sound','audio','invisible','placeholder','empty','_parent']):return -100
 if any(x in t for x in ['whitesquare','empty','black.tex']):score-=20
 if e.get('meshAssets') and any(x.get('glb') for x in e['meshAssets']):score+=10
 if any(x in n for x in ['rocket','bullet','net1','device','ring','laser','beam','shockwave','weapontrail','trench','swipe','orb','main','flash','core','explosion','trap']):score+=9
 if any(x in t for x in ['rocket','bullet','device','net.','ring','beam','weapontrail','laser','shockwave']):score+=5
 if 'trail' in p.lower():score+=6
 if any(x in n for x in ['spark','lightning','fire']):score+=4
 if any(x in n for x in ['groundao','groundlight','shadow','flicker','backdrop']):score-=7
 if e.get('ground'):score+=2
 return score
def norm(e,system):
 r=e['raw'];p=e['primitive'];mesh=next((a for a in e.get('meshAssets',[]) if a.get('glb')),None);size=val(r.get('birthScale0'),[1,1,1]);color=val(r.get('Color'),[1,1,1,1]);bc=val(r.get('birthColor'),[1,1,1,1]);rot=val(r.get('birthRotation0'),[0,0,0]);orient='mesh' if mesh else ('ribbon' if 'Trail' in p else 'beam' if p.endswith(('Beam','Ray')) else 'ground' if e.get('ground') else 'oriented' if 'ArbitraryQuad' in p else 'billboard')
 t=m['textures'][e['texture']];palette=r.get('paletteDefinition',{}).get('paletteTexture','').lower();pr=r.get('primitive',{});shape=r.get('SpawnShape',{});offset=val(r.get('EmitterPosition'),[0,0,0]);shapeoff=val(shape.get('emitOffset'),[0,0,0]);ret={'system':system,'name':e['name'],'texture':'vfx-original/'+e['file'],'primitive':orient,'sourcePrimitive':p,'mesh':('vfx-original/'+mesh['glb']) if mesh else None,'meshAnimated':bool(mesh and mesh.get('animations')),'sourceBlendMode':e['blendMode'],'rate':val(r.get('rate'),1),'lifetime':val(r.get('particleLifetime'),1),'emitterDuration':r.get('lifetime',None),'delay':r.get('timeBeforeFirstEmission',0),'single':bool(r.get('isSingleParticle',False)),'size':size,'scale':val(r.get('scale0'),[1,1,1]),'color':color,'birthColor':bc,'velocity':val(r.get('birthVelocity'),[0,0,0]),'acceleration':val(r.get('acceleration'),[0,0,0]),'rotation':rot,'angularVelocity':val(r.get('birthRotationalVelocity0'),[0,0,0]),'offset':offset,'shapeOffset':shapeoff,'atlas':r.get('texDiv',[1,1]),'frames':r.get('numFrames',1),'fps':r.get('frameRate',None),'startFrame':r.get('startFrame',0),'randomFrame':bool(r.get('isRandomStartFrame',False)),'ground':bool(e.get('ground')),'uniformScale':bool(e.get('uniformScale')),'local':bool(e.get('localOrientation')),'directionOriented':bool(e.get('directionOriented')),'binding':val(r.get('bindWeight'),0),'uvScroll':val(r.get('birthUvScrollRate'),[0,0]),'textureSize':[t['width'],t['height']],'textureAlpha':[t['alphaMin'],t['alphaMax']],'paletteTexture':('vfx-original/'+m['textures'][palette]['file']) if palette in m['textures'] else None}
 for field,raw in [('rate','rate'),('life','particleLifetime'),('size','birthScale0'),('scale','scale0'),('color','Color'),('birthColor','birthColor'),('velocity','birthVelocity'),('rotation','birthRotation0'),('binding','bindWeight')]:
  times,values=curve(r.get(raw,{}));ret[field+'Times']=times;ret[field+'Values']=values
 # Birth random ranges stay explicit, rather than replacing the original mean with an arbitrary style.
 ret['randomRanges']={k:r[k]['dynamics']['probabilityTables'] for k in ['particleLifetime','birthScale0','birthVelocity','birthRotation0','birthColor'] if isinstance(r.get(k),dict) and r[k].get('dynamics',{}).get('probabilityTables')}
 return finite(ret)
out={'version':1,'source':'Selected exact base-skin emitters from installed League client. Full unabridged source fields are in manifest.json.','notes':[
'Keys BA/Q/W/E/R are champion kits; each phase holds at most six visible emitter recipes. return is Ekko Q return; melee is Jayce hammer alternative; empowered is Viktor Q attack.',
'Textures are original PNG decodes with original RGB/alpha. Do not add a generic champion tint. sourceBlendMode is the original number; renderer must map it appropriately.',
'Curve times are authored normalized lifetime samples. A non-empty Values array overrides the corresponding constant within that Value field; do not multiply it by the constant. birthColor and Color are separate multipliers. scale multiplies birthScale.',
'Positions, sprite dimensions and velocity use League units. Mesh size is a dimensionless multiplier of the original mesh. Apply game world conversion once. Rotations and angularVelocity use degrees.',
'Respect uniformScale: x controls all axes. Quad size z=0 is normal; do not collapse its x/y. For ground/oriented sprites use original Euler rotation, generally x=90. For missiles rotate the complete effect root along travel, with y up.',
'A mesh is exact original GLB. Static: #Mesh0/Primitive0 and emitter texture. Animated: #Scene0 and original Animation0. Ekko Q device and Caitlyn net have real animation clips.',
'ribbon needs historical positions; beam/ray is a length-oriented primitive. Do not show the full atlas; use atlas grid/frames and original fps when set. randomFrame selects a source frame, not a new particle shape.',
'emitterDuration=null means omitted source duration; tie it to gameplay event. Particle lifetime may be long for bound missile/field particles and should end when that gameplay object ends.',
'Some original shaders use palette/erosion/multiply masks and distortions. These are in manifest raw fields; compact recipes retain palette refs but do not pretend generic material reproduces those shaders.'
], 'champions':{}}
for champ,abilities in phases.items():
 out['champions'][champ]={}
 for ability,ph in abilities.items():
  systems=m['champions'][champ][ability]['systems'];by={s['name'].lower():s for s in systems};out['champions'][champ][ability]={}
  for phase,suffixes in ph.items():
   groups=[]
   for suffix in suffixes:
    s=by[(champ+'_base_'+suffix).lower()];es=sorted([e for e in s['emitters'] if rank(e)>-10],key=rank,reverse=True);groups.append((s,es))
   picked=[];cap=max(1,6//len(groups))
   for s,es in groups:
    for e in es[:cap]:picked.append(norm(e,s['name']))
   for e in picked:
    moving=phase in ['missile','return'];field=phase=='field';duration=e['emitterDuration'];short=duration is not None and duration<=0.2
    e['continuous']=(moving or field) and not e['single'] and not short
    e['burstCount']=1 if e['single'] else max(1,min(64,round(e['rate']*(duration if duration is not None else 0.05))))
    e['boundToPhase']=moving or field
    e['alignToTravel']=moving and (e['primitive'] in ['mesh','ribbon','beam','oriented'] or e['directionOriented']) and not e['ground']
    e['travelAxis']='x' if abs(e['size'][0])>=abs(e['size'][1]) else 'y'
    e['emissionMode']='single' if e['single'] else 'continuous' if e['continuous'] else 'burst'
   out['champions'][champ][ability][phase]=picked[:6]
out['blendDefinitions']={'0':{'src':'ONE','dst':'ONE','op':'ADD','depthWrite':False},'1':{'src':'SRC_ALPHA','dst':'INV_SRC_ALPHA','op':'ADD','depthWrite':False},'2':{'src':'ZERO','dst':'INV_SRC_COLOR','op':'ADD','depthWrite':False},'3':{'blend':False,'depthWrite':True},'4':{'src':'SRC_ALPHA','dst':'ONE','op':'ADD','depthWrite':False},'5':{'src':'ONE','dst':'INV_SRC_ALPHA','op':'ADD','depthWrite':False},'6':{'src':'ONE','dst':'ONE','op':'MIN','depthWrite':False},'7':{'src':'ONE','dst':'ONE','op':'MAX','depthWrite':False},'8':{'src':'INV_DEST_ALPHA','dst':'DEST_ALPHA','op':'ADD','depthWrite':False}}
out['blendSource']='https://wiki.divineskins.gg/en/docs/lol/vfx-bins/bin-dictionary (DAKA original registered-engine-layout/runtime research, patch16.16)'
out['notes'].append('continuous/burstCount/emissionMode/boundToPhase/alignToTravel/travelAxis are explicit adapter recommendations, not authored League fields. Bound missile cores spawn once and follow their gameplay shot; do not respawn the entire source system every frame. Emitters with authored <=0.2s duration are bursts; continuous particles stop when their parent gameplay object expires. Cap counts per performance tier, not by replacing art.')
out['notes'].append('travelAxis is inferred from sprite size before original Euler rotation. For oriented particles preserve the source Euler within an effect root aligned to travel. A renderer using a different quad basis may need a basis rotation; validate one Jinx bullet against its long axis. Mesh vertices retain client coordinates and original local orientation.')
(O/'runtime-recipes.json').write_text(json.dumps(out,separators=(',',':'))+'\n')
stats={'phases':sum(len(a) for c in out['champions'].values() for a in c.values()),'emitters':sum(len(es) for c in out['champions'].values() for a in c.values() for es in a.values()),'bytes':(O/'runtime-recipes.json').stat().st_size,'meshes':sum(bool(e['mesh']) for c in out['champions'].values() for a in c.values() for es in a.values() for e in es)}
print(json.dumps(stats));print(json.dumps(out['champions']['Jinx']['BA']['missile'][:1],indent=2))

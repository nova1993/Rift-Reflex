import json, hashlib
from pathlib import Path

X=Path(__file__).resolve().parent
D=X/'deliverables'
S=X/'source'
G=X/'gap-research'
I=X.parent/'model-conversion/vfx-expansion/inputs'
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p): return json.loads(p.read_text(encoding='utf8'))
def source_spell(c, suffix):
    p=S/f'{c}-spells.json'
    for k,v in load(p).items():
        if k.endswith('/'+suffix):
            return k,v['definition']['mSpell'],{'parsedFile':str(p.relative_to(X)), 'parsedSha256':sha(p),'sourceBin':v['sourceBin']}
    raise KeyError((c,suffix))
def prior_spell(c, suffix):
    p=I/f'{c}-gameplay.json'; d=load(p)
    for k,v in d['objects'].items():
        if k.endswith('/'+suffix):
            return k,v['mSpell'],{'parsedFile':str(p.relative_to(X.parent)), 'parsedSha256':sha(p),'sourceBin':d['objectSources'][k], 'sourceWad':d['sourceWad']}
    raise KeyError((c,suffix))

report={'patch':'16.21.829.8620','dataDragonVersion':'16.21.1','units':{'distance':'original client units; world conversion0.01 applied once','timing':'seconds'},'cooldowns':{},'hostileWindups':{},'scope':'Original authored data and explicit adapter recommendations. No live-client release-frame/collision equivalence test.'}
for c,suffix in [('Lux','LuxLightBinding'),('Morgana','MorganaQ')]:
    key,s,provenance=source_spell(c,suffix)
    p=G/f'{c}-ddragon16.21.1.json'; d=load(p)['data'][c]['spells'][0]
    report['cooldowns'][c+'Q']={'rank1To5Seconds':d['cooldown'],'recommendedSeconds':10.0,'verification':'current official Riot Data Dragon','url':f'https://ddragon.leagueoflegends.com/cdn/16.21.1/data/en_US/champion/{c}.json','snapshot':str(p.relative_to(X)),'snapshotSha256':sha(p),'binObject':key, 'binCooldownFieldPresent':'cooldownTime' in s,'binCalculationKeys':list(s.get('mSpellCalculations',{})), 'binProvenance':provenance,'inheritanceConclusion':'No cooldown parent or cooldown calculation is present in the parsed root spell. Omitted default10 is a plausible serialization explanation, not a verified engine-default declaration.','modeCaveat':'Use standard Summoners Rift base. Morgana cherry/Arena cooldown14 override is not the base cooldown.'}

spec=[('JinxW','Jinx','JinxWMissile',prior_spell),('CaitlynQ','Caitlyn','CaitlynQ',prior_spell),('JayceQ','Jayce','JayceShockBlast',prior_spell),('JinxR','Jinx','JinxR',prior_spell),('LuxQ','Lux','LuxLightBinding',source_spell),('MorganaQ','Morgana','MorganaQ',source_spell),('AsheR','Ashe','EnchantedCrystalArrow',source_spell),('EzrealQ','Ezreal','EzrealQ',source_spell),('BlitzcrankQ','Blitzcrank','RocketGrab',source_spell),('ThreshQ','Thresh','ThreshQInternal',source_spell),('AhriE','Ahri','AhriE',source_spell),('XerathE','Xerath','XerathMageSpear',source_spell),('VelkozQ','Velkoz','VelkozQ',source_spell)]
for id,c,suffix,reader in spec:
    key,s,prov=reader(c,suffix)
    fields={k:s[k] for k in ['mCastTime','spellCastTime','spellTotalTime','castFrame','useAnimatorFramerate','mAnimationName'] if k in s}
    v=s.get('mCastTime',s.get('spellCastTime'))
    report['hostileWindups'][id]={'sourceObject':key,'source':prov,'fields':fields,'recommendedReleaseSeconds':v,'recommendationBasis':'Explicit mCastTime when present, otherwise spellCastTime. Authored value; engine precedence and live tick rounding not independently verified.','doNotUse':'ANM clip total duration, spellTotalTime recovery duration, or castFrame divided by an assumed30fps.'}
w=report['hostileWindups']['JinxW']; key,wrapper,prov=prior_spell('Jinx','JinxW')
w.update(recommendedReleaseSeconds=None,minimumSeconds=0.4,zeroBonusAttackSpeedSeconds=0.6,sourceWrapperObject=key,sourceWrapper=prov,wrapperTimingFields={k:wrapper[k] for k in ['mCastTime','spellCastTime','castFrame'] if k in wrapper},sourceDataValues={d['name']:d['values'] for d in wrapper['DataValues'] if 'CastTime' in d['name']},formulaAdapter='max(0.4, 0.6 - 0.08 * bonusAttackSpeedFraction)',formulaStatus='Continuous adapter inferred from original constants and official0.6-to0.4 range/cap at250% bonusAS; script quantization not recovered.',officialSource='https://www.leagueoflegends.com/en-us/news/game-updates/patch-9-1-notes/',level6Caveat='Zero item/rune attack speed does not imply zero total bonusAS. Installed Jinx and current DDragon both have1% AS growth; level6 growth and Switcheroo stacks must be accounted for. Do not label fixed0.6s as exact level6 windup.')
key,jr,prov=prior_spell('Jinx','JinxR')
report['jinxRMovement']={'sourceObject':key,'source':prov,'originalMovement':jr['mMissileSpec']['movementComponent'],'luaOnMissileUpdateDistanceInterval':jr['luaOnMissileUpdateDistanceInterval'],'verifiedInitialSpeed':1700,'verifiedAcceleration':None,'verifiedMaximumSpeed':None,'verifiedChangeDistance':None,'status':'Incomplete script-driven movement. Interval1350 is an update-callback field, not sufficient proof of a speed-transition threshold. FixedSpeedMovement1700 alone is not proof of constant whole-flight speed.','scriptProbe':'gap-research/script-availability.json','recommendation':'Keep acceleration/cap explicitly unverified; do not invent2200/2500 as source-extracted values. A direct original-script or frame-measured live-client verification is needed.'}
widths={}
for id,c,suffix,reader in [('JinxW','Jinx','JinxWMissile',prior_spell),('JinxR','Jinx','JinxR',prior_spell),('CaitlynQ','Caitlyn','CaitlynQ',prior_spell),('JayceQ','Jayce','JayceShockBlastMis',prior_spell),('LuxQ','Lux','LuxLightBindingMis',source_spell),('MorganaQ','Morgana','MorganaQ',source_spell),('AsheR','Ashe','EnchantedCrystalArrow',source_spell),('EzrealQ','Ezreal','EzrealQ',source_spell),('BlitzcrankQ','Blitzcrank','RocketGrabMissile',source_spell),('ThreshQ','Thresh','ThreshQMissile',source_spell),('AhriE','Ahri','AhriEMissile',source_spell),('XerathE','Xerath','XerathMageSpearMissile',source_spell),('VelkozQ','Velkoz','VelkozQMissile',source_spell)]:
    key,s,prov=reader(c,suffix)
    widths[id]={'sourceObject':key,'mMissileWidth':s['mMissileSpec']['mMissileWidth'],'mLineWidth':s.get('mLineWidth')}
report['widthSemantics']={'verifiedRawFields':widths,'collisionRadiusSemanticsVerified':False,'reason':'Client BIN stores mMissileWidth, usually identical mLineWidth/targeter lineWidth. These names and values alone do not expose server collision math or prove diameter versus radius. No original collision implementation recovered.','integrationRecommendation':'Keep raw field separate from visual full width and player radius. Radius=raw field is an explicit adapter assumption until verified, not an extracted engine equation. Do not silently divide raw width by2 or claim exact collision.','visualNote':'Authored particle extents are independent of gameplay hitbox and cannot be used to infer it.'}
key,jq,prov=prior_spell('Jayce','JayceShockBlast');mk,jm,_=prior_spell('Jayce','JayceShockBlastMis');wk,jw,_=prior_spell('Jayce','JayceShockBlastWallMis')
report['rangeCaveat']={'JayceQ':{'castObject':key,'castDisplayRange':jq['castRangeDisplayOverride'][1],'normalMissileObject':mk,'normalMissileCastRange':jm['castRange'][1],'normalMissileDisplayRange':jm['castRangeDisplayOverride'][1],'empoweredMissileObject':wk,'empoweredMissileCastRange':jw['castRange'][1],'status':'These are distinct authored fields. Actual script travel endpoint not recovered; missile castRange1300/2000 must not be presented as live-verified range1050/1600. Data Dragon exposes hammerQ only and does not settle cannonQ.'}}
(D/'gameplay-gap-evidence.json').write_text(json.dumps(report,indent=2))

r=load(D/'enemy-expanded-recipes.json')
audit={'patch':report['patch'],'recipe':'enemy-expanded-recipes.json','recipeSha256':sha(D/'enemy-expanded-recipes.json'),'families':{},'gatingRules':['An optional shader object with texture:null and empty data is absence of that feature, not a missing material.','Gate actual missing asset references, unsupported sourcePrimitive, distortion, or owner-skinned-overlay requirements separately.','A colorLookup type enum without a colorLookup texture does not require palette/lookup sampling.','renderable=true in extraction means assets are ready; it does not assert runtime support for rays, trails, or mesh bindings.','Original cross-champion texture paths are valid dependencies; do not reject them by champion name.']}
def strings(v):
    if isinstance(v,str):yield v
    elif isinstance(v,list):
        for a in v:yield from strings(a)
    elif isinstance(v,dict):
        for a in v.values():yield from strings(a)
for c,slot in [('Ezreal','Q'),('Ahri','E'),('Xerath','E')]:
    fam={'missingAssets':[],'customMaterialFields':[],'emitterRequirements':[]}
    for phase,es in r['champions'][c][slot].items():
        for e in es:
            refs=sorted(set(v for v in strings({k:v for k,v in e.items() if k!='raw'}) if v.startswith('vfx-enemies-expanded/') and v.endswith(('.png','.glb'))))
            missing=[v for v in refs if not (D/'assets'/v).is_file()]
            fam['missingAssets']+=missing
            materialKeys=[k for k in e['raw'] if 'material' in k.lower() or 'shader' in k.lower()]
            if materialKeys:fam['customMaterialFields'].append({'phase':phase,'name':e['name'],'keys':materialKeys})
            sh=e.get('shader',{}); features=[]
            for f in ['colorLookup','palette','erosion','multiply']:
                if sh.get(f,{}).get('texture'):features.append(f)
            if e.get('requiresOwnerSkinnedMesh'):features.append('ownerSkinnedOverlay')
            if e.get('requiresDistortion'):features.append('sceneColorDistortion')
            p=e.get('sourcePrimitive')
            if p=='VfxPrimitiveCameraTrail':features.append('ribbonHistory')
            if e.get('requiresRayEndpoints'):features.append('rayGeometry')
            if e.get('mesh'):features.append('originalMesh')
            if features or missing:
                fam['emitterRequirements'].append({'phase':phase,'system':e['system'],'name':e.get('name'),'sourcePrimitive':p,'texture':e.get('texture'),'mesh':e.get('mesh'),'sourceBlendMode':e.get('sourceBlendMode'),'extractionRenderable':e.get('renderable'),'features':features,'missingAssets':missing,'shader':{f:sh[f] for f in ['colorLookup','palette','erosion','multiply'] if sh.get(f,{}).get('texture')}})
    fam['missingAssets']=sorted(set(fam['missingAssets']));audit['families'][c+slot]=fam
audit['notes']={'EzrealQ':'Mesh_cone legitimately references Kayn_Base_Primary_Q1_meshtex erosion sprite; this is not an incorrect material fallback. Erosion constant drive0 is authored.','AhriE':'Avatar1 cast and Avatar field require animated skinned-pose overlays. Field owner/target binding must be resolved by phase caller, not inferred from caster overlay. Do not substitute a rectangle.','XerathE':'Energy/EnergyWisps require original textureMult sampling and authored random UV/scroll parameters. Pulse explosion has real colorLookup typeY3; other typeY3 fields without lookup texture are inert. Unknown lookup Y selector semantics remain a shader-fidelity limitation.'}
(D/'emitter-material-gap-evidence.json').write_text(json.dumps(audit,indent=2))
print(json.dumps({'files':['gameplay-gap-evidence.json','emitter-material-gap-evidence.json'],'cooldowns':{k:v['recommendedSeconds'] for k,v in report['cooldowns'].items()},'releaseSeconds':{k:v['recommendedReleaseSeconds'] for k,v in report['hostileWindups'].items()},'missingAssets':{k:v['missingAssets'] for k,v in audit['families'].items()}},indent=2))

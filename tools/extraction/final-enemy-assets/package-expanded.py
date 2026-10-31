import json,hashlib,gzip,struct,shutil
from pathlib import Path
X=Path(__file__).resolve().parent;D=X/'deliverables';M=D/'models-expanded';M.mkdir(exist_ok=True);B=X/'model-build-expanded'
idx=json.loads((B/'model-index.json').read_text());append=json.loads((D/'Ahri-E-append.json').read_text());animations={}
for c,v in idx.items():
 p=M/v['file']
 if c!='Ahri':shutil.copyfile(B/'models'/v['file'],p)
 b=gzip.decompress(p.read_bytes());assert b[:4]==b'glTF' and struct.unpack_from('<I',b,8)[0]==len(b);g=json.loads(b[20:20+struct.unpack_from('<I',b,12)[0]]);assert g.get('skins') and g.get('animations')
 v.update(bytes=len(b),gzipBytes=p.stat().st_size,sha256=hashlib.sha256(p.read_bytes()).hexdigest());v['animations']=[{'index':i,'name':a.get('name'),'duration':max(g['accessors'][s['input']].get('max',[0])[0] for s in a['samplers'])} for i,a in enumerate(g['animations'])];v['sourceFiles']=[]
 for p in (B/'extracted/assets/characters'/c.lower()/'skins/base').rglob('*'):
  if p.suffix in ['.skn','.skl','.anm','.tex'] and (p.suffix!='.tex' or p.stem+'.dds' in v['materials'].values()):v['sourceFiles'].append({'path':p.relative_to(B/'extracted').as_posix(),'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()})
 v['recommendedClipIndices']={'Ezreal':{'idle':0,'run':1,'Q':2},'Xerath':{'idle':0,'run':1,'E':2},'Ahri':{'idle':0,'run':1,'R':2,'Eeast':5,'Enorth':6,'Esouth':7,'Ewest':8},'Blitzcrank':{'idle':0,'run':1,'Q':2},'Thresh':{'idle':0,'run':1,'QrecastDash':2,'Qgrab':3,'Qcast':4,'Qout':5,'Qpull1':6,'Qpull2':7},'Velkoz':{'idle':0,'run':1,'Q':2}}[c]
 v['runtimeGates']={'Ezreal':['Original cast/hand attachment and source VFX shader compatibility must be validated in runtime.'],'Xerath':['Use root E cast Spell3 clip2; actual DataValue range1125, not wrapper25000.'],'Ahri':['Existing clips0..4, original geometry/rig/materials/textures and binary prefix preserved. E facing variant selection and owner overlay require runtime support.'],'Blitzcrank':['Owner-hand beam endpoints, hand-return and target pull states required. Original gloss/cubemap reflection not included in diffuse-only GLB material.'],'Thresh':['Hook beam endpoints, target pulling, recast dash, line break and cast/pull/out animation transitions required.'],'Velkoz':['Original layered casting mask/additive blend and displacement-dependent run speed not represented by raw single-clip playback. Q branch motion, orbital child systems and planar projection required. Original gloss/cubemap reflections not included in diffuse-only GLB material.']}[c]
 if c=='Ahri':v['appendPreservation']=append;v['materialProvenance']='Current captured dist GLB materials/images retained exactly, not replaced by donor model export.'
(D/'expanded-model-index.json').write_text(json.dumps(idx,indent=2))
r=json.loads((D/'enemy-expanded-recipes.json').read_text());missing=[];requirements=[]
for c,sp in r['champions'].items():
 for slot,ps in sp.items():
  for phase,es in ps.items():
   for e in es:
    needed=[k for k in ['requiresOwnerSkinnedMesh','requiresDistortion','requiresBeamEndpoints','requiresRayEndpoints','requiresPlanarProjection'] if e.get(k)]
    if e.get('childSystems'):needed.append('childSystems')
    if needed:requirements.append({'champion':c,'slot':slot,'phase':phase,'emitter':e['name'],'requires':needed})
    def walk(x):
     if isinstance(x,str) and x.startswith('vfx-enemies-expanded/') and not (D/'assets'/x).exists():missing.append(x)
     elif isinstance(x,dict):
      for y in x.values():walk(y)
     elif isinstance(x,list):
      for y in x:walk(y)
    walk(e)
a=json.loads((D/'audio-expanded/audio-manifest.json').read_text());v={'missingAssetReferences':sorted(set(missing)),'models':{c:{'gzipBytes':v['gzipBytes'],'clips':len(v['animations'])} for c,v in idx.items()},'modelGzipBytes':sum(v['gzipBytes'] for v in idx.values()),'audioEvents':len(a['events']),'audioBytes':a['totalAudioBytes'],'audioMissing':a['missingEventNames'],'audioDecodeFailures':a['decodeFailures'],'primitiveRequirements':requirements,'browserAndLiveClientComparisonVerified':False};(D/'expanded-validation.json').write_text(json.dumps(v,indent=2));assert not missing
print(json.dumps({k:x for k,x in v.items() if k!='primitiveRequirements'},indent=2))

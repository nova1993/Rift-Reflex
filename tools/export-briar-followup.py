"""Extend the existing read-only client export with Briar's hit-to-landing phases."""
from pathlib import Path
import json, runpy, shutil, gzip, struct, hashlib
ROOT=Path(__file__).resolve().parents[1]
WORK=ROOT.parents[1]/'work'; X=WORK/'final-enemy-assets'
source=(X/'export-ultimate-vfx.py').read_text(encoding='utf8')
spec={'Briar':{'R':{'mark':['R_warning'],'targetMark':['R_Berserk_Target'],'lunge':['R_BackJets'],'landing':['R_AoE','R_tar']}}}
source=source.replace("D=X/'ultimate-deliverables'","D=X/'briar-followup-deliverables'")
lines=source.splitlines();lines=[('spec='+repr(spec)) if line.startswith('spec=') else line for line in lines]
script=X/'export-briar-followup.generated.py';script.write_text('\n'.join(lines)+'\n',encoding='utf8')
runpy.run_path(str(script),run_name='__main__')
D=X/'briar-followup-deliverables'; extra=json.loads((D/'enemy-expanded-recipes.json').read_text())
manifest=ROOT/'source-assets/runtime-recipes.json';runtime=json.loads(manifest.read_text(encoding='utf8'))
deps=set()
for phase,recipes in extra['champions']['Briar']['R'].items():
 for recipe in recipes:
  if recipe.get('requiresDistortion') or recipe.get('requiresOwnerSkinnedMesh'):
   recipe['disabled']=True
  if phase in ['mark','targetMark','lunge']:
   recipe['boundToPhase']=True
   if recipe.get('lifetime',0)<0:recipe['sourceLifetime']=recipe['lifetime'];recipe['lifetime']=3
  tint=recipe.get('raw',{}).get('primitive',{}).get('mProjection',{}).get('colorModulate')
  if tint:
   recipe['color']=tint.get('constantValue',[1,1,1,1]);d=tint.get('dynamics',{});recipe['colorTimes']=d.get('times',[]);recipe['colorValues']=d.get('values',[]);recipe['projectionTintAdapted']=True
  for f in [recipe.get('texture'),recipe.get('mesh'),*[v.get('texture') for v in recipe.get('shader',{}).values() if isinstance(v,dict)]]:
   if f:deps.add(f)
runtime['champions']['Briar']['R'].update(extra['champions']['Briar']['R'])
for f in deps:
 dst=ROOT/'dist/assets'/f
 if dst.exists() or (dst.suffix=='.glb' and dst.with_suffix('.glb.gz').exists()):continue
 dst.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(D/'assets'/f,dst)
# Keep original decoded pixels while fitting the existing archive budget.
from PIL import Image
mapping=json.loads((ROOT/'docs/vfx-source/briar-lossless-textures.json').read_text())['files']
text=json.dumps(runtime,separators=(',',':'))
for old,new in mapping.items():
 src=ROOT/'dist/assets'/old;dst=ROOT/'dist/assets'/new
 if src.exists():
  im=Image.open(src).convert('RGBA');im.save(dst,format='WEBP',lossless=True,exact=True,quality=100,method=6)
  assert im.tobytes()==Image.open(dst).convert('RGBA').tobytes()
  src.unlink()
 text=text.replace(old,new)
manifest.write_text(text,encoding='utf8')
object_manifest=ROOT/'dist/assets/vfx-original/jinx-chomper-object.json'
object_text=object_manifest.read_text()
for old,new in mapping.items():object_text=object_text.replace(old,new)
object_manifest.write_text(object_text)
(ROOT/'docs/vfx-source/briar-followup-effects.json').write_text((D/'enemy-expanded-provenance.json').read_text(),encoding='utf8')
# Reuse the character exporter with the same original skin/material selection.
specfile=X/'model-build-expanded/extra-model-specs.json'; models=json.loads(specfile.read_text())
models['Briar']['animations']=['idle2','run1','spell4_cast_in','spell4_dash_enter','spell4_dash_exit','spell4_exit_toidle']
specfile.write_text(json.dumps(models));import subprocess,sys
subprocess.run([sys.executable,str(X/'export-expanded-models.py'),'Briar'],check=True)
index=json.loads((X/'model-build-expanded/model-index.json').read_text())['Briar'];assert index['status']=='exported',index
raw=gzip.decompress((X/'model-build-expanded/models/Briar.glb.gz').read_bytes());n=struct.unpack_from('<I',raw,12)[0];g=json.loads(raw[20:20+n]);binary=bytearray(raw[28+n:])
for mesh in g['meshes']:
 mesh['primitives']=[p for p in mesh['primitives'] if g['materials'][p['material']]['name'] not in index['hiddenMaterials']]
 for p in mesh['primitives']:
  a=g['accessors'][p['attributes']['COLOR_0']];v=g['bufferViews'][a['bufferView']]
  assert a['componentType']==5121 and a['type']=='VEC4'
  for i in range(a['count']):
   at=v.get('byteOffset',0)+a.get('byteOffset',0)+i*v.get('byteStride',4)
   assert list(binary[at:at+4]) in ([1]*4,[255]*4)
   binary[at:at+4]=bytes([255]*4)
js=json.dumps(g,separators=(',',':')).encode();js+=b' '*((-len(js))%4)
blob=struct.pack('<III',0x46546c67,2,28+len(js)+len(binary))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(binary),0x004e4942)+binary
path=ROOT/'dist/assets/models/Briar.glb.gz';path.write_bytes(gzip.compress(blob,compresslevel=9,mtime=0))
packs=ROOT/'dist/asset-packs.json';p=json.loads(packs.read_text());p['files']['assets/models/Briar.glb'].update(bytes=len(blob),sha256=hashlib.sha256(blob).hexdigest());packs.write_text(json.dumps(p,separators=(',',':')))
(ROOT/'docs/vfx-source/briar-followup-model.json').write_text(json.dumps(index,indent=2))
print('Briar clips:',[(a['index'],a['name'])for a in index['animations']])

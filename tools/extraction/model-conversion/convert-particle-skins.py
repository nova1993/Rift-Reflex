import json,struct,os,subprocess,shutil
from pathlib import Path
R=Path(__file__).resolve().parent;os.environ['DOTNET_ROOT']=str(R/'dotnet')
OUT=R.parent.parent/'outputs/arcane-survivors/dist/assets/vfx-original';m=json.loads((OUT/'manifest.json').read_text());results=[]
def getrefs(v):
 if isinstance(v,str) and v.lower() in m['meshes']:yield v.lower()
 elif isinstance(v,dict):
  for x in v.values():yield from getrefs(x)
 elif isinstance(v,list):
  for x in v:yield from getrefs(x)
for source,info in m['meshes'].items():
 if info.get('format')!='skn':continue
 refs=set();texture=None
 for c in m['champions'].values():
  for a in c.values():
   for s in a['systems']:
    for e in s['emitters']:
     rr=set(getrefs(e['primitiveDefinition']))
     if source in rr:refs|=rr;texture=texture or e['texture']
 skl=next(x for x in refs if x.endswith('.skl'));src=OUT/info['file'];dst=src.with_suffix('.glb');ad=R/'particle-data/animations'/src.stem;ad.mkdir(parents=True,exist_ok=True)
 for p in refs:
  if p.endswith('.anm'):shutil.copyfile(OUT/m['meshes'][p]['file'],ad/Path(p).name)
 args=[str(R/'lol2gltf.exe'),'skn2gltf','--skn',str(src),'--skl',str(OUT/m['meshes'][skl]['file']),'-g',str(dst),'-a',str(ad)]
 r=subprocess.run(args,capture_output=True,text=True)
 if r.returncode:print('FAIL',source,r.stderr[:1000]);continue
 b=dst.read_bytes();g=json.loads(b[20:20+struct.unpack_from('<I',b,12)[0]]);animations=[{'index':i,'name':a.get('name',''),'duration':max(g['accessors'][s['input']].get('max',[0])[0] for s in a['samplers'])} for i,a in enumerate(g.get('animations',[]))]
 info.update(glb=dst.relative_to(OUT).as_posix(),runtimeSupported=True,animations=animations,meshCount=len(g.get('meshes',[])),skinCount=len(g.get('skins',[])),texture=m['textures'][texture]['file'],note='Original skinned mesh + skeleton + animation clips. Scene0 preserves skeleton; assign original emitter texture/material. Mesh0/Primitive0 can also be used for a static pose.')
 results.append({'source':source,'glb':info['glb'],'animations':animations})
for c in m['champions'].values():
 for a in c.values():
  for s in a['systems']:
   for e in s['emitters']:
    e['meshAssets']=[{'source':x,**m['meshes'][x]} for x in getrefs(e['primitiveDefinition'])]
(OUT/'manifest.json').write_text(json.dumps(m,separators=(',',':'))+'\n');print(json.dumps(results,indent=2))

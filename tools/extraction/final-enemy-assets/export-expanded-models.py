import os,sys,json,re,struct,subprocess,shutil,gzip,io
from pathlib import Path
OUT=Path(__file__).resolve().parent/'model-build-expanded';OUT.mkdir(exist_ok=True);ROOT=OUT.parent.parent/'model-conversion'
sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT);os.environ['DOTNET_ROOT']=str(ROOT/'dotnet')
from cdtb.wad import Wad
from cdtb.binfile import BinReader
from PIL import Image
SPECS={'Ezreal': {'animations': ['ezreal_idle', 'ezreal_run', 'ezreal_spell1']}, 'Xerath': {'animations': ['xerath_idle1', 'xerath_run', 'xerath_spell3']}, 'Ahri': {'animations': ['spell3_east', 'spell3_north', 'spell3_south', 'spell3_west']}, 'Blitzcrank': {'animations': ['blitzcrank_idle1', 'blitzcrank_run', 'blitzcrank_spell1']}, 'Thresh': {'animations': ['thresh_idle1', 'thresh_run', 'thresh_spell1_in', 'thresh_spell1_grab', 'thresh_spell1_out', 'thresh_spell1_pull1', 'thresh_spell1_pull2', 'thresh_spell1_dash']}, 'Velkoz': {'animations': ['velkoz_idle1v2', 'velkoz_run', 'velkoz_spell1']}}
if (OUT/'extra-model-specs.json').exists():SPECS.update(json.loads((OUT/'extra-model-specs.json').read_text()))
names=sys.argv[1:] or list(SPECS)
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or any(p.startswith(f'assets/characters/{n.lower()}/') or (p.startswith(f'data/characters/{n.lower()}/') and p.endswith('.bin')) for n in names):hashes[int(h,16)]=p
def partial(data):
 f=io.BytesIO(data);magic=f.read(4)
 if magic==b'PTCH':f.read(8);magic=f.read(4)
 assert magic==b'PROP';r=BinReader(f,btype_version=1600);ver,linked,types=r.read_binfile_header();o={'__linked':linked}
 for typ in types:
  pos=f.tell();length=struct.unpack('<I',f.read(4))[0];f.seek(pos)
  try:
   e=r.read_binfile_entry(typ);o[e.path.to_serializable()]=e.to_serializable()
  except Exception:pass
  f.seek(pos+4+length)
 return json.loads(json.dumps(o,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)))
def readglb(p):
 b=p.read_bytes();return json.loads(b[20:20+struct.unpack_from('<I',b,12)[0]])
report=json.loads((OUT/'model-index.json').read_text()) if (OUT/'model-index.json').exists() else {}
(OUT/'models').mkdir(exist_ok=True)
for name in names:
 spec=SPECS.get(name,{})
 try:
  wp=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions')/(spec.get('wad',name)+'.wad.client');w=Wad(str(wp),hashes)
  base=OUT/'extracted'/'assets'/'characters'/name.lower()/'skins'/'base';prefix=f'assets/characters/{name.lower()}/skins/base/'
  allpaths=[e.path for e in w.files if e.path and e.path.startswith(prefix)]
  props={};skinobjs={};by={e.path:e for e in w.files if e.path}
  with wp.open('rb') as f:
   queue=[f'data/characters/{name.lower()}/skins/skin0.bin'];seen=set()
   while queue:
    p=queue.pop(0).lower()
    if p in seen or p not in by or '/animations/' in p:continue
    seen.add(p)
    try:
     o=partial(by[p].read_data(f,w.subchunk_toc));skinobjs.update(o);queue.extend(o.get('__linked',[]))
    except Exception:pass
  for k,v in skinobjs.items():
   if k.lower()==f'characters/{name.lower()}/skins/skin0':props=v.get('skinMeshProperties',{})
  (OUT/(name+'-skin-mesh.json')).write_text(json.dumps(props,indent=2))
  (OUT/(name+'-basepaths.json')).write_text(json.dumps(allpaths))
  with wp.open('rb') as f:
   for e in w.files:
    p=e.path
    if not p or not p.startswith(prefix) or '/particles/' in p:continue
    if not p.endswith(('.skn','.skl','.tex','.dds','.anm')):continue
    if 'loadscreen' in p:continue
    if p.endswith('.anm') and spec.get('animations') and Path(p).stem not in spec['animations']:continue
    if p.endswith(('.tex','.dds')) and Path(p).parent.as_posix() != prefix.rstrip('/'):continue
    d=OUT/'extracted'/p;d.parent.mkdir(parents=True,exist_ok=True);d.write_bytes(e.read_data(f,w.subchunk_toc))
  skns=list(base.glob('*.skn'));skls=list(base.glob('*.skl'))
  mesh=base/(spec['mesh']+'.skn') if spec.get('mesh') else (OUT/'extracted'/props['simpleSkin'].lower() if props.get('simpleSkin') else max(skns,key=lambda p:p.stat().st_size))
  rig=base/(spec['mesh']+'.skl') if spec.get('mesh') else (OUT/'extracted'/props['skeleton'].lower() if props.get('skeleton') else (mesh.with_suffix('.skl') if mesh.with_suffix('.skl').exists() else max(skls,key=lambda p:p.stat().st_size)))
  if not mesh.exists() and skns:mesh=max(skns,key=lambda p:p.stat().st_size)
  if not rig.exists() and skls:rig=max(skls,key=lambda p:p.stat().st_size)
  for tex in base.glob('*.tex'):
   subprocess.run([str(ROOT/'tex2dds.exe'),str(tex)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,check=True)
  raw=OUT/(name+'-raw.glb');args=[str(ROOT/'lol2gltf.exe'),'skn2gltf','--skn',str(mesh),'--skl',str(rig),'-g',str(raw)]
  r=subprocess.run(args,text=True,capture_output=True)
  if r.returncode:raise RuntimeError(r.stdout+r.stderr)
  g=readglb(raw);mats=[m['name'] for m in g.get('materials',[])];textures=[]
  default=spec.get('texture') or (Path(props['texture']).stem if props.get('texture') else None)
  if not default:
   candidates=[p for p in base.glob('*.dds') if any(t in p.stem.lower() for t in ['tx_cm','txcm','diffuse'])]
   if not candidates:candidates=list(base.glob('*.dds'))
   default=max(candidates,key=lambda p:p.stat().st_size).stem
  for mat in mats:
   selected=spec.get('materials',{}).get(mat,default)
   override=next((v for v in props.get('materialOverride',[]) if v.get('submesh')==mat),{})
   if override.get('texture'):selected=Path(override['texture']).stem
   if override.get('Material') in skinobjs:
    material=skinobjs[override['Material']]
    for sampler in material.get('samplerValues',[]):
     if any(t in sampler.get('samplerName','').lower() for t in ['diffuse','basetexture','colortexture']):selected=Path(sampler.get('textureName',default)).stem
   if name=='Ahri' and 'tail' in mat.lower():selected='ahri_base_tails_tx_cm'
   if name=='Sylas' and any(s in mat.lower() for s in ['shackle','gauntlet','chain']):selected='sylas_base_shackles_tx_cm'
   if name=='Sylas' and 'lock' in mat.lower():selected='sylas_base_chain_lock_tx_cm'
   tex=base/(selected+'.dds')
   if not tex.exists():raise FileNotFoundError(str(tex))
   textures.append(str(tex))
  anmdir=OUT/'animations'/name;anmdir.mkdir(parents=True,exist_ok=True)
  for old in anmdir.glob('*.anm'):old.unlink()
  candidates=list((base/'animations').glob('*.anm'))
  chosen=[p for p in candidates if p.stem in spec['animations']] if spec.get('animations') else [p for p in candidates if re.search(r'(idle[01]?$|run[01]?$|spell[1234](?:[abc]?|_dash|_in|_out|_cast|_start|_end|_loop)?$)',p.stem)]
  for p in chosen:shutil.copy2(p,anmdir/p.name)
  dest=OUT/'models'/(name+'.glb');args[-1]=str(dest);args+=['-a',str(anmdir),'--materials',*mats,'--textures',*textures]
  r=subprocess.run(args,text=True,capture_output=True)
  if r.returncode:raise RuntimeError(r.stdout+r.stderr)
  g=readglb(dest);animations=[]
  for i,a in enumerate(g.get('animations',[])):
   ts=[g['accessors'][s['input']] for s in a['samplers']];animations.append({'index':i,'name':a.get('name',''),'duration':max((t.get('max',[0])[0] for t in ts),default=0)})
  positions=[g['accessors'][p['attributes']['POSITION']] for m in g['meshes'] for p in m['primitives']]
  gz=dest.with_suffix('.glb.gz');gz.write_bytes(gzip.compress(dest.read_bytes(),compresslevel=9,mtime=0))
  report[name]={'status':'exported','file':gz.name,'bytes':dest.stat().st_size,'gzipBytes':gz.stat().st_size,'scale':0.01,'animations':animations,'materials':dict(zip(mats,[Path(x).name for x in textures])),'skinCount':len(g.get('skins',[])),'meshBounds':{'min':[min(a['min'][i] for a in positions) for i in range(3)],'max':[max(a['max'][i] for a in positions) for i in range(3)]},'sourceWad':str(wp),'sourceMesh':str(mesh.relative_to(OUT/'extracted'))}
  report[name]['hiddenMaterials']=[s for s in re.split(r'[,\s]+',props.get('initialSubmeshToHide','')) if s] or {'Ahri':['Tail_Large','Body_Proxy'],'Sylas':['Sylas_Base_ChainLock_Mat']}.get(name,[])
  report[name]['skinScale']=props.get('skinScale',{'Sylas':1.100000023841858}.get(name,1))
  print('OK',name,report[name]['gzipBytes'],[(a['index'],a['name']) for a in animations],mats,flush=True)
 except Exception as ex:
  report[name]={'status':'failed','reason':str(ex)};print('FAIL',name,str(ex)[:700],flush=True)
 (OUT/'model-index.json').write_text(json.dumps(report,indent=2))

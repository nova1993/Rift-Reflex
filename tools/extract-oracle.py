"""Read-only export of the installed client's Oracle device, rig and animation."""
import os, sys, json, struct, subprocess, hashlib, ast, math
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
WORK=ROOT.parents[1]/'work'
R=WORK/'model-conversion'
RAW=WORK/'brush-oracle'; RAW.mkdir(exist_ok=True)
OUT=ROOT/'dist/assets/oracle'; OUT.mkdir(exist_ok=True)
sys.path.insert(0,str(R/'pydeps'))
os.environ['CDTB_HASHES_DIR']=str(R)
os.environ['DOTNET_ROOT']=str(R/'dotnet')
from cdtb.wad import Wad
from PIL import Image
prefix='assets/items/3364/particles/'
needed={prefix+'global_trinket_greaterspotter'+ext for ext in ('.skn','.skl','.anm','.tex')}
needed.update(prefix+'global_trinket_spotter_corelaser'+ext for ext in ('.scb','.tex'))
hashes={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p in needed or p.endswith('.subchunktoc'): hashes[int(h,16)]=p
sources=[]
for name in ['Global.wad.client','DATA.wad.client','Maps/Shipping/Map11.wad.client']:
 wp=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL')/name
 wad=Wad(str(wp),hashes)
 with wp.open('rb') as f:
  for e in wad.files:
   if e.path not in needed: continue
   data=e.read_data(f,wad.subchunk_toc)
   if data is None: continue
   (RAW/Path(e.path).name).write_bytes(data)
   sources.append(dict(path=e.path,wad=name,sha256=hashlib.sha256(data).hexdigest()))
   needed.remove(e.path)
 if not needed: break
assert not needed, needed
base=RAW/'global_trinket_greaterspotter'
subprocess.run([str(R/'tex2dds.exe'),str(base.with_suffix('.tex'))],check=True,capture_output=True)
Image.open(base.with_suffix('.dds')).convert('RGBA').save(OUT/'device.png',optimize=True)
anims=RAW/'device-animation'; anims.mkdir(exist_ok=True)
(anims/'scan.anm').write_bytes(base.with_suffix('.anm').read_bytes())
dst=OUT/'device.glb'
subprocess.run([str(R/'lol2gltf.exe'),'skn2gltf','--skn',str(base.with_suffix('.skn')),'--skl',str(base.with_suffix('.skl')),'-g',str(dst),'-a',str(anims)],check=True,capture_output=True)
blob=dst.read_bytes(); jlen=struct.unpack_from('<I',blob,12)[0]; gltf=json.loads(blob[20:20+jlen]); binary=blob[28+jlen:]
gltf['images']=[{'uri':'device.png'}]; gltf['textures']=[{'source':0}]
gltf['materials']=[{'name':'Original Oracle Lens','pbrMetallicRoughness':{'baseColorTexture':{'index':0},'metallicFactor':0,'roughnessFactor':1},'extensions':{'KHR_materials_unlit':{}},'doubleSided':True}]
gltf['extensionsUsed']=list(set(gltf.get('extensionsUsed',[])+['KHR_materials_unlit']))
for mesh in gltf['meshes']:
 for primitive in mesh['primitives']: primitive['material']=0
js=json.dumps(gltf,separators=(',',':')).encode(); js+=b' '*((-len(js))%4)
dst.write_bytes(struct.pack('<III',0x46546c67,2,28+len(js)+len(binary))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(binary),0x004e4942)+binary)
bounds=[gltf['accessors'][p['attributes']['POSITION']] for m in gltf['meshes'] for p in m['primitives']]
beam=RAW/'global_trinket_spotter_corelaser'
subprocess.run([str(R/'tex2dds.exe'),str(beam.with_suffix('.tex'))],check=True,capture_output=True)
Image.open(beam.with_suffix('.dds')).convert('RGBA').save(OUT/'beam.png',optimize=True)
tree=ast.parse((R/'convert-particle-meshes.py').read_text(encoding='utf8'))
exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name in {'vecnorm','glb','scb'}],type_ignores=[]),'original-scb','exec'))
beam_meta=scb(beam.with_suffix('.scb'),OUT/'beam.glb')
# This SCB's RGB vertices are all zero and are not a diffuse multiplier in
# the client effect shader. Omit that unused attribute for Bevy's material.
beam_blob=(OUT/'beam.glb').read_bytes(); size=struct.unpack_from('<I',beam_blob,12)[0]
beam_gltf=json.loads(beam_blob[20:20+size]); beam_bin=beam_blob[28+size:]
for mesh in beam_gltf['meshes']:
 for primitive in mesh['primitives']: primitive['attributes'].pop('COLOR_0',None)
beam_json=json.dumps(beam_gltf,separators=(',',':')).encode();beam_json+=b' '*((-len(beam_json))%4)
(OUT/'beam.glb').write_bytes(struct.pack('<III',0x46546c67,2,28+len(beam_json)+len(beam_bin))+struct.pack('<II',len(beam_json),0x4e4f534a)+beam_json+struct.pack('<II',len(beam_bin),0x004e4942)+beam_bin)
beam_meta['adapter']='Omit unused all-zero vertex RGB from the PBR diffuse multiplier; preserve original positions and UVs.'
meta={'sources':sources,'animationCount':len(gltf.get('animations',[])),'bounds':[{'min':b.get('min'),'max':b.get('max')} for b in bounds],'beam':beam_meta,'note':'Original vertices, rig, animation and diffuse; browser unlit material adapter.'}
(OUT/'device-source.json').write_text(json.dumps(meta,indent=2)+'\n')
print(json.dumps(meta))

import sys,os,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.wad import Wad
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or p.startswith('data/maps/mapgeometry/map12/crepe.') or (p.startswith('assets/maps/kitpieces/howling_abyss/crepe/textures/') and p.endswith('.tex')): hashes[int(h,16)]=p
wadpath='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map12.wad.client'
wad=Wad(wadpath,hashes)
out=ROOT/'map-conversion';out.mkdir(exist_ok=True)
rows=[]
with open(wadpath,'rb') as f:
 for e in wad.files:
  if not e.path or not (e.path.startswith('data/maps/mapgeometry/map12/crepe.') or 'crepe/textures/' in e.path):continue
  p=out/e.path;p.parent.mkdir(exist_ok=True,parents=True);p.write_bytes(e.read_data(f,wad.subchunk_toc))
  rows.append({'path':e.path,'bytes':p.stat().st_size})
print(json.dumps({'files':len(rows),'bytes':sum(r['bytes'] for r in rows),'mapFiles':[r for r in rows if r['path'].startswith('data/')]}))
os.environ['DOTNET_ROOT']=str(ROOT/'dotnet')
args=[str(ROOT/'lol2gltf.exe'),'mapgeo2gltf','-m',str(out/'data/maps/mapgeometry/map12/crepe.mapgeo'),'-b',str(out/'data/maps/mapgeometry/map12/crepe.materials.bin'),'-g',str(out/'bridge-of-progress.glb'),'-d',str(out),'-q','Low']
r=subprocess.run(args,capture_output=True,text=True,timeout=90)
(ROOT/'map-conversion.log').write_text(r.stdout+'\n'+r.stderr)
print('returncode',r.returncode,(r.stdout+'\n'+r.stderr)[-5000:])

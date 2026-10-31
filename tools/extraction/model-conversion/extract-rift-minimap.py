import sys,os,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.wad import Wad
from PIL import Image
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or p in ['assets/maps/info/map11/2dlevelminimap.dds','assets/maps/info/map11/2dlevelminimap_base_baron1.tex']:hashes[int(h,16)]=p
wadpath='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map11.wad.client';wad=Wad(wadpath,hashes)
out=ROOT/'rift-data';dest=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/rift')
with open(wadpath,'rb') as f:
 for e in wad.files:
  if not e.path or not e.path.startswith('assets/maps/info/map11'):continue
  p=out/e.path;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(e.read_data(f,wad.subchunk_toc))
  if p.suffix=='.tex':subprocess.run([str(ROOT/'tex2dds.exe'),str(p)],check=True,stdout=subprocess.DEVNULL)
  im=Image.open(p.with_suffix('.dds')).convert('RGB');im.save(dest/'minimap.png',optimize=True)
  print(e.path,im.size)

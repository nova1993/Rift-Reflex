import sys,os,json
from pathlib import Path
R=Path(__file__).resolve().parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinFile
h={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 hh,p=line.rstrip().split(' ',1)
 if p.startswith('assets/characters/jinxmine/skins/base/') or p=='data/characters/jinxmine/skins/skin0.bin' or p.endswith('.subchunktoc'):h[int(hh,16)]=p
wp=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions/Jinx.wad.client');w=Wad(str(wp),h);rows=[]
with wp.open('rb') as f:
 for e in w.files:
  if not e.path or e.path.endswith('.subchunktoc'):continue
  p=R/'particle-data/jinxmine'/e.path;p.parent.mkdir(parents=True,exist_ok=True);data=e.read_data(f,w.subchunk_toc);p.write_bytes(data);rows.append([e.path,len(data)])
  if p.suffix=='.bin':
   b=BinFile(str(p),btype_version=1600);obj=b.to_serializable();(R/'particle-data/JinxMine-skin0.json').write_text(json.dumps(obj,indent=2,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)))
print(json.dumps(rows,indent=2))

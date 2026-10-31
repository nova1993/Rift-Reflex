import sys,os,json
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.wad import Wad
OUT=ROOT/'rift-data';OUT.mkdir(exist_ok=True)
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or p.startswith(('data/maps/mapgeometry/map11/base.','data/maps/mapgeometry/map11/base_srx.','assets/maps/navgrid/map11/','assets/maps/navigationmesh/map11/')) or ('assets/maps/kitpieces/' in p and p.endswith('.tex')):hashes[int(h,16)]=p
wadpath='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map11.wad.client'
wad=Wad(wadpath,hashes);rows=[]
with open(wadpath,'rb') as f:
 for e in wad.files:
  if not e.path:continue
  p=e.path
  if not (p.startswith(('data/maps/mapgeometry/map11/base.','data/maps/mapgeometry/map11/base_srx.','assets/maps/navgrid/map11/','assets/maps/navigationmesh/map11/')) or ('kitpieces/' in p and p.endswith('.tex'))):continue
  dest=OUT/p;dest.parent.mkdir(exist_ok=True,parents=True);dest.write_bytes(e.read_data(f,wad.subchunk_toc));rows.append({'path':p,'bytes':dest.stat().st_size})
(ROOT/'rift-extracted-index.json').write_text(json.dumps(rows,indent=2))
print(json.dumps({'files':len(rows),'bytes':sum(r['bytes'] for r in rows),'core':[r for r in rows if not 'kitpieces/' in r['path']]}))

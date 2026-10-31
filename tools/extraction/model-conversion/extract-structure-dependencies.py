import sys,os,json
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.binfile import BinFile
from cdtb.wad import Wad
DATA=ROOT/'structures-data';wanted=set();animdirs=set()
for p in (DATA/'data/characters').glob('*/skins/*.bin'):
 b=BinFile(str(p),btype_version=1600);meta=next(e.to_serializable() for e in b.entries if e.type=='SkinCharacterDataProperties');props=meta['skinMeshProperties']
 for key in ['skeleton','simpleSkin','texture']:wanted.add(str(props[key]).lower())
 animdirs.add(str(Path(str(props['simpleSkin']).lower()).parent).replace('\\','/')+'/animations/')
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or p in wanted or (p.endswith('.anm') and 'idle' in p and any(p.startswith(d) for d in animdirs)):hashes[int(h,16)]=p
wadpath='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map11.wad.client';wad=Wad(wadpath,hashes);copied=[]
with open(wadpath,'rb') as f:
 for e in wad.files:
  if not e.path or e.path.endswith('.subchunktoc'):continue
  dest=DATA/e.path;dest.parent.mkdir(parents=True,exist_ok=True)
  if not dest.exists():dest.write_bytes(e.read_data(f,wad.subchunk_toc));copied.append(e.path)
print('new',copied,'missing',[p for p in wanted if not (DATA/p).exists()])

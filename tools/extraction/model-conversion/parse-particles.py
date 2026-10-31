import sys,os,json,concurrent.futures
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
import requests
NAMES=['Jinx','Vi','Ekko','Caitlyn','Jayce','Viktor']
need=['hashes.binentries.txt','hashes.binhashes.txt','hashes.binfields.txt','hashes.bintypes.txt']
def fetch(name):
 p=ROOT/name
 if not p.exists():
  r=requests.get('https://raw.communitydragon.org/data/hashes/lol/'+name,timeout=60);r.raise_for_status();p.write_bytes(r.content)
 return (name,p.stat().st_size)
print(list(concurrent.futures.ThreadPoolExecutor().map(fetch,need)))
from cdtb.wad import Wad
from cdtb.binfile import BinFile
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or any(p==f'data/characters/{n.lower()}/skins/skin0.bin' for n in NAMES):hashes[int(h,16)]=p
out=ROOT/'particle-data';out.mkdir(exist_ok=True)
for name in NAMES:
 wadpath=f'C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions/{name}.wad.client';wad=Wad(wadpath,hashes)
 with open(wadpath,'rb') as f:
  for e in wad.files:
   if e.path==f'data/characters/{name.lower()}/skins/skin0.bin':
    p=out/(name+'.bin');p.write_bytes(e.read_data(f,wad.subchunk_toc));print(name,p.stat().st_size)
    try:
     bf=BinFile(str(p),btype_version=1600);obj=bf.to_serializable();(out/(name+'.json')).write_text(json.dumps(obj,indent=2,default=lambda v:v.to_serializable() if hasattr(v,"to_serializable") else str(v)));print('Parsed',len(bf.entries),'entries',bf.linked_files)
    except Exception as ex:print('PARSE FAILED',name,type(ex).__name__,str(ex))

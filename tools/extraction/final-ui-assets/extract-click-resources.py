import json,sys,os,re,hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parent;TOOLS=ROOT.parent/'model-conversion';sys.path.insert(0,str(TOOLS/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(TOOLS)
from cdtb.wad import Wad
from cdtb.binfile import BinFile
d=json.loads((ROOT/'click-effects-source.json').read_text());paths={'data/globals/globals.bin','ux/globals.bin','ux/hud/globals','clientstates/gameplay/ux/lol/lolminimap/uibase','clientstates/gameplay/ux/lol/lolminimap/uiflipped'}
for path in re.findall(r'DATA/[^" ,]+\.(?:dds|scb)',json.dumps(d),re.I):
 p=path.lower();paths.add(p);paths.add(p.replace('data/','assets/',1));paths.add(p.replace('data/','assets/',1).replace('.dds','.tex'))
hashes={}
for line in (TOOLS/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p in paths or p.endswith('.subchunktoc'):hashes[int(h,16)]=p
rows=[]
for name in ['DATA.wad.client','Global.wad.client','UI.wad.client']:
 archive=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL')/name;wad=Wad(str(archive),hashes)
 with archive.open('rb') as f:
  for e in wad.files:
   if e.path not in paths:continue
   data=e.read_data(f,wad.subchunk_toc);dest=ROOT/'source'/e.path;dest.parent.mkdir(exist_ok=True,parents=True);dest.write_bytes(data);rows.append({'source':e.path,'wadHash':f'{e.path_hash:016x}','archive':'Game/DATA/FINAL/'+name,'sha256Source':hashlib.sha256(data).hexdigest(),'bytes':len(data)})
   if e.path in ['data/globals/globals.bin','ux/globals.bin','ux/hud/globals']:
    try:
     b=BinFile(str(dest),btype_version=1600);out={str(e.path):e.to_serializable() for e in b.entries if 'cursor' in str(e.type).lower() or 'cursor' in str(e.path).lower()};(ROOT/'cursor-config-source.json').write_text(json.dumps(out,indent=2,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)));print('CursorConfig',list(out))
    except Exception as ex:print('Globals parse failed',str(ex))
(ROOT/'click-extraction-manifest.json').write_text(json.dumps(rows,indent=2)+'\n');print('Extracted',[(r['source'],r['bytes']) for r in rows])

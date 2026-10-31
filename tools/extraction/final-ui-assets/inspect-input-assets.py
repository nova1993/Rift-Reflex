import sys,os,json,io
from pathlib import Path
ROOT=Path(__file__).resolve().parent;TOOLS=ROOT.parent/'model-conversion';sys.path.insert(0,str(TOOLS/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(TOOLS)
from cdtb.wad import Wad
from cdtb.binfile import BinFile
targets={'gameplay.lolminimap.bin','gameplay/lolminimap.uibase.bin','gameplay/lolminimap.uiflipped.bin'};h={}
for line in (TOOLS/'hashes.game.txt').open(encoding='utf8'):
 hh,p=line.rstrip().split(' ',1)
 if p in targets or p.endswith('.subchunktoc'):h[int(hh,16)]=p
records=json.loads((ROOT/'extraction-manifest.json').read_text())
for name in ['UI.wad.client','Global.wad.client']:
 archive=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL')/name;wad=Wad(str(archive),h)
 with archive.open('rb') as f:
  for e in wad.files:
   if e.path not in targets:continue
   data=e.read_data(f,wad.subchunk_toc);p=ROOT/'source'/e.path;p.parent.mkdir(exist_ok=True,parents=True);p.write_bytes(data)
   try:
    b=BinFile(str(p),btype_version=1600);d=b.to_serializable();(ROOT/(Path(e.path).stem+'-parsed.json')).write_text(json.dumps(d,indent=2,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)));print(e.path,'parsed',len(d))
   except Exception as ex:print(e.path,'FAIL',str(ex))
# Reuse the previously inspected task-local legacy Troy parser without running its extraction main.
ns={'__file__':str(TOOLS/'mobility-vfx/read-summoner-troy.py')};exec((TOOLS/'mobility-vfx/read-summoner-troy.py').read_text().split("want=['data/particles/")[0],ns)
all_troy={}
for p in (ROOT/'source').rglob('*.troybin'):
 d=ns['parse'](p.read_bytes());all_troy[str(p.relative_to(ROOT/'source')).replace('\\','/')]=d;print(p.name,json.dumps(d)[:3500])
(ROOT/'click-effects-source.json').write_text(json.dumps(all_troy,indent=2)+'\n')

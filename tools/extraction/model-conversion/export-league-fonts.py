import sys,os,json,hashlib
from pathlib import Path
R=Path(__file__).resolve().parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
O=R.parent.parent/'outputs/arcane-survivors/dist/assets/fonts';O.mkdir(parents=True,exist_ok=True)
names=['beaufortforlol-regular.otf','beaufortforlol-medium.otf','beaufortforlol-bold.otf','spiegel-regular.otf','spiegel-semibold.otf','spiegel-bold.otf']
want={'assets/ux/fonts/'+n for n in names};hashes={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p in want or p.endswith('.subchunktoc'):hashes[int(h,16)]=p
final=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL');rows=[]
for name in ['UI.wad.client','UI.en_US.wad.client','Global.wad.client','DATA.wad.client','Bootstrap.windows.wad.client']:
 if not want:break
 wp=final/name;w=Wad(str(wp),hashes)
 with wp.open('rb') as f:
  for e in w.files:
   if e.path not in want:continue
   data=e.read_data(f,w.subchunk_toc);assert data[:4] in (b'OTTO',b'\x00\x01\x00\x00');dst=O/Path(e.path).name;dst.write_bytes(data);rows.append({'file':dst.name,'sourceAsset':e.path,'sourceWad':'Game/DATA/FINAL/'+name,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()});want.remove(e.path)
(O/'league-font-provenance.json').write_text(json.dumps({'source':'Authorized selective copy from user installed League client, unchanged original OpenType bytes.','fonts':rows,'missing':sorted(want)},indent=2)+'\n');print(json.dumps({'fonts':rows,'missing':sorted(want)},indent=2))

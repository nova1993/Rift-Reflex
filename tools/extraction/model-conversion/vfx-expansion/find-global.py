import sys,os
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
h={}
for l in (R/'hashes.game.txt').open(encoding='utf8'):
 hh,p=l.rstrip().split(' ',1)
 if p.endswith(('.bin','.bnk','.subchunktoc')):h[int(hh,16)]=p
B=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL')
for file in ['Global.wad.client','Maps/Shipping/Map11.wad.client']:
 w=Wad(str(B/file),h);paths=[e.path for e in w.files if e.path];bins=[p for p in paths if p.endswith('.bin') and not any(t in p for t in ['/characters/','loadouts/','maps/kitpieces','mapgeometry'])];banks=[p for p in paths if p.endswith('.bnk')];(X/(Path(file).stem+'-paths.txt')).write_text('\n'.join(paths));print(file,'bins',bins[:60],'bank',banks[:10])

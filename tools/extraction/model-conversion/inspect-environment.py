import sys,os,json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.wad import Wad
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or ('assets/maps/kitpieces/' in p and p.endswith(('.tex','.dds','.scb','.sco','.skn'))): hashes[int(h,16)]=p
allrows=[]
for name in ['Map11','Map12','Common']:
 wadpath=f'C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/{name}.wad.client'
 wad=Wad(wadpath,hashes)
 rows=[{'wad':wadpath,'path':e.path,'hash':e.path_hash} for e in wad.files if e.path and 'kitpieces' in e.path]
 allrows+=rows
 candidates=[r for r in rows if re.search(r'cobble|brick|pavement|bark|dirt|grating|metal|stone|ground|floor|tile|tree|rock',r['path'])]
 print(name,'assets',len(rows),'candidates',len(candidates))
 for r in candidates[:90]: print(r['path'])
(ROOT/'environment-inventory.json').write_text(json.dumps(allrows,indent=2))

import json,sys,os,re,hashlib,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent;TOOLS=ROOT.parent/'model-conversion';sys.path.insert(0,str(TOOLS/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(TOOLS)
from cdtb.wad import Wad
from PIL import Image
INSTALL=Path('C:/Riot Games/League of Legends');RAW=ROOT/'source';RAW.mkdir(exist_ok=True);records=[]
def wanted(p,game):
 if not game:
  return (('/v1/champion-summary.json' in p and '/default/' in p) or re.search(r'/v1/champion-icons/\d+\.png$',p) or
   ('rcp-fe-lol-shared-components/global/default/' in p and re.search(r'/(?:images/)?(?:iron|bronze|silver|gold|platinum|emerald|diamond|master|grandmaster|challenger)\.png$',p)) or
   ('ranked-mini-regalia/' in p and p.endswith('.png')) or ('ranked-crests/' in p and p.endswith('.png')))
 return ((p.startswith('assets/ux/cursors/') and p.endswith('.tga')) or
  (p.startswith('assets/ux/lol/') and any(s in p for s in ['clarity_hudatlas','hudatlasupdate'])) or
  (p.startswith('data/menu/') and (p.endswith('.ini') or p.endswith('.bin'))) or
  re.search(r'assets/characters/sru_(?:baron|dragon[^/]*)/hud/(?:icons2d/)?(?:baron|dragon)[^/]*_(?:circle|square)[^/]*\.tex$',p) or
  re.search(r'assets/characters/sru_(?:baron|dragon[^/]*)/hud/(?:icons2d/)?(?:baron|dragon)_(?:circle|square)\.tex$',p) or
  ('cursor' in p and ('/particles/' in p) and p.endswith(('.tex','.troybin','.scb','.sco'))) or
  (p.startswith('assets/ux/fonts/texticons/lol/ranks/') and p.endswith('.png')))
for game in [False,True]:
 hashes={}
 hp=TOOLS/'hashes.game.txt' if game else ROOT/'hashes.lcu.txt'
 for line in hp.open(encoding='utf8'):
  h,p=line.rstrip().split(' ',1)
  if p.endswith('.subchunktoc') or wanted(p,game):hashes[int(h,16)]=p
 if not game:
  archives=list((INSTALL/'Plugins/rcp-be-lol-game-data').glob('default-assets*.wad'))
  for n in ['rcp-fe-lol-shared-components','rcp-fe-lol-league-tier-names','rcp-fe-lol-postgame']:archives+=list((INSTALL/'Plugins'/n).glob('*.wad'))
 else:archives=[INSTALL/'Game/DATA/FINAL'/n for n in ['DATA.wad.client','Global.wad.client','UI.wad.client']]+[INSTALL/'Game/DATA/FINAL/Maps/Shipping/Common.wad.client',INSTALL/'Game/DATA/FINAL/Maps/Shipping/Map11.wad.client']
 for archive in archives:
  wad=Wad(str(archive),hashes);count=0
  with archive.open('rb') as f:
   for e in wad.files:
    if not e.path or not wanted(e.path,game):continue
    if any(r['source']==e.path for r in records):continue
    data=e.read_data(f,wad.subchunk_toc);dst=RAW/e.path;dst.parent.mkdir(exist_ok=True,parents=True);dst.write_bytes(data);records.append({'source':e.path,'wadHash':f'{e.path_hash:016x}','archive':str(archive.relative_to(INSTALL)).replace('\\','/'),'bytes':len(data),'sha256Source':hashlib.sha256(data).hexdigest()});count+=1
  print(archive.name,archive.parent.name,count,'selected assets',flush=True)
(ROOT/'extraction-manifest.json').write_text(json.dumps(records,indent=2)+'\n');print('TOTAL',len(records),sum(r['bytes'] for r in records),flush=True)

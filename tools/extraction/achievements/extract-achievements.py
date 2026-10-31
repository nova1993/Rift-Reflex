import sys,json,os,hashlib
from pathlib import Path
ROOT=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path('work').resolve()
sys.path.insert(0,str(ROOT/'model-conversion/pydeps'))
os.environ['CDTB_HASHES_DIR']=str(ROOT/'model-conversion')
from cdtb.wad import Wad
hashes={}
for line in (ROOT/'final-ui-assets/hashes.lcu.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or p.endswith('/default/v1/challenges.json') or ('/assets/challenges/config/' in p and '/tokens/' in p and p.endswith('.png')):hashes[int(h,16)]=p
archives=list(Path('C:/Riot Games/League of Legends/Plugins/rcp-be-lol-game-data').glob('default-assets*.wad'))
out=ROOT/'achievement-source';out.mkdir(exist_ok=True)
for archive in archives:
 wad=Wad(str(archive),hashes)
 with archive.open('rb') as f:
  for e in wad.files:
   if not e.path:continue
   if e.path.endswith('/default/v1/challenges.json'):
    data=e.read_data(f,wad.subchunk_toc);(out/'challenges.json').write_bytes(data)
    print('CATALOG',len(data),flush=True)
    (out/'source.json').write_text(json.dumps({'source':e.path,'archive':str(archive),'sha256':hashlib.sha256(data).hexdigest()}))
   elif '/assets/challenges/config/' in e.path and '/tokens/' in e.path and e.path.endswith('.png'):
    # Keep original token bytes; only extract selected IDs after catalog inspection.
    ids=sys.argv[2:]
    cid=e.path.split('/config/')[1].split('/')[0]
    if cid in ids:(out/(cid+'-'+e.path.split('/')[-1])).write_bytes(e.read_data(f,wad.subchunk_toc))

import sys,os,json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.wad import Wad
names=['nexus','inhibitor','turret','sruap_ordernexus','sruap_chaosnexus','sruap_orderinhibitor','sruap_chaosinhibitor','sruap_turret_order1','sruap_turret_chaos1','sruap_turret_order5','sruap_turret_chaos5','sruap_magecrystal']
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or any(p.startswith((f'assets/characters/{n}/skins/base/',f'assets/characters/{n}/skins/skin03/')) or p in [f'data/characters/{n}/skins/skin0.bin',f'data/characters/{n}/skins/skin3.bin'] for n in names) or p=='data/maps/shipping/map11/map11.bin' or (p.startswith(('assets/maps/info/map11/','levels/map11/info/')) and 'minimap' in p):hashes[int(h,16)]=p
wadpath='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map11.wad.client';wad=Wad(wadpath,hashes);out=ROOT/'structures-data';out.mkdir(exist_ok=True);rows=[]
with open(wadpath,'rb') as f:
 for e in wad.files:
  p=e.path
  if not p or p.endswith('.subchunktoc'):continue
  if '/particles/' in p:continue
  if p.endswith('.anm') and not any(v in p for v in ['idle','attack']):continue
  if not p.endswith(('.skn','.skl','.tex','.dds','.anm','.bin')):continue
  dest=out/p;dest.parent.mkdir(exist_ok=True,parents=True)
  if not dest.exists():dest.write_bytes(e.read_data(f,wad.subchunk_toc))
  rows.append({'path':p,'bytes':dest.stat().st_size})
(ROOT/'structures-inventory.json').write_text(json.dumps(rows,indent=2));print(json.dumps({'files':len(rows),'bytes':sum(r['bytes'] for r in rows),'meshes':[r['path'] for r in rows if r['path'].endswith(('.skn','.bin'))],'minimaps':[r['path'] for r in rows if 'minimap' in r['path']]}))

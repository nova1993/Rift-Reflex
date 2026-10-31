import sys,os,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.wad import Wad
from PIL import Image,ImageDraw
names=['crepe_struc_piltover_docks_stonetile_a','crepe_struc_piltover_docks_stonetile_b','crepe_struc_piltover_docks_stonewall_a','crepe_struc_piltover_docks_stonewall_b','crepe_struc_piltover_docks_woodtile_a','crepe_struc_zaun_docks_stonetile_a','crepe_foliage_trunk_a','crepe_foliage_trunk_b','crepe_struc_zaun_baseground_a','crepe_struc_zaun_baseground_b','crepe_prop_vent_a','crepe_struc_bridge_a_ground_a','crepe_struc_bridge_b_ground_a','crepe_prop_zaun_pipegroup_a','crepe_prop_piltover_trim_sheet_misc_a','crepe_struc_piltover_baseground_b']
prefix='assets/maps/kitpieces/howling_abyss/crepe/textures/'
hashes={}
for line in (ROOT/'hashes.game.txt').open(encoding='utf8'):
 h,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or p in [prefix+n+'.tex' for n in names]: hashes[int(h,16)]=p
wadpath='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map12.wad.client'
wad=Wad(wadpath,hashes)
dest=ROOT/'environment-candidates';dest.mkdir(exist_ok=True)
rows=[]
with open(wadpath,'rb') as f:
 for e in wad.files:
  if not e.path or not e.path.startswith(prefix): continue
  name=Path(e.path).stem
  p=dest/(name+'.tex');p.write_bytes(e.read_data(f,wad.subchunk_toc))
  subprocess.run([str(ROOT/'tex2dds.exe'),str(p)],check=True,stdout=subprocess.DEVNULL)
  im=Image.open(p.with_suffix('.dds')).convert('RGBA');im.save(p.with_suffix('.png'),optimize=True)
  rows.append({'file':str(p.with_suffix('.png')),'sourceAsset':e.path,'sourceWad':wadpath,'width':im.width,'height':im.height,'alpha':im.getextrema()[3]})
rows.sort(key=lambda r:names.index(Path(r['file']).stem))
sheet=Image.new('RGB',(1200,((len(rows)+3)//4)*326),(20,23,31));draw=ImageDraw.Draw(sheet)
for i,r in enumerate(rows):
 im=Image.open(r['file']);im.thumbnail((294,294));x=i%4*300+(300-im.width)//2;y=i//4*326+(294-im.height)//2;sheet.paste(im,(x,y),im)
 label=Path(r['file']).stem.replace('crepe_','').replace('struc_','').replace('docks_','')
 draw.text((i%4*300+4,i//4*326+296),label,fill='white');draw.text((i%4*300+4,i//4*326+310),f"{r['width']}x{r['height']} alpha {r['alpha']}",fill='gray')
sheet.save(ROOT/'environment-contact-sheet.jpg')
(ROOT/'environment-candidates.json').write_text(json.dumps(rows,indent=2))
print(json.dumps([{'name':Path(r['file']).name,'width':r['width'],'height':r['height']} for r in rows]))

import sys,os,ast,struct,json
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent/'model-conversion';sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinReader
tree=ast.parse((R/'vfx-expansion/extract-inputs.py').read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=='parse'],type_ignores=[]),'parse','exec'))
h={};names=sys.argv[1:] or ['Lux','Morgana','Ashe']
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 hh,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or (any('/'+n.lower()+'/' in p for n in names) and p.endswith(('.anm','.bin'))):h[int(hh,16)]=p
for c in names:
 wp=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions')/(c+'.wad.client');w=Wad(str(wp),h);by={e.path:e for e in w.files if e.path};p=f'data/characters/{c.lower()}/animations/skin0.bin'
 with wp.open('rb') as f:data=by[p].read_data(f,w.subchunk_toc)
 dest=X/'source'/(c+'-animation.bin');dest.write_bytes(data);o=parse(dest);(X/'source'/(c+'-animation.json')).write_text(json.dumps(o,separators=(',',':')))
 print(c)
 def walk(v):
  if isinstance(v,dict):
   if v.get('mClipName','').lower() in ['spell1','spell4','idle1','run'] or v.get('mName','').lower() in ['spell1','spell4','idle1','run']:print(json.dumps(v))
   for x in v.values():walk(x)
  elif isinstance(v,list):
   for x in v:walk(x)
 walk(o)
 print('ANMS',*[p for p in by if '/skins/base/animations/' in p and p.endswith('.anm') and any(s in p for s in ['spell1.anm','spell4.anm','idle1.anm','run.anm'])],sep='\n')

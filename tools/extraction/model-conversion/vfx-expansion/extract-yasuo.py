import sys,os,json,struct,ast
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinReader
tree=ast.parse((X/'extract-inputs.py').read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=='parse'],type_ignores=[]),'parse','exec'))
h={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 hh,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or (p.endswith('.bin') and p.startswith('data/characters/yasuo/')):h[int(hh,16)]=p
wp=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions/Yasuo.wad.client');w=Wad(str(wp),h);by={e.path:e for e in w.files if e.path};out=X/'inputs';out.mkdir(exist_ok=True)
queue=['data/characters/yasuo/skins/skin0.bin','data/characters/yasuo/yasuo.bin'];seen=set();systems={};allobjs={}
with wp.open('rb') as f:
 while queue:
  p=queue.pop(0).lower()
  if p in seen or p not in by or '/animations/' in p or not p.startswith('data/characters/yasuo/'):continue
  seen.add(p);e=by[p];dest=out/('Yasuo_'+f'{e.path_hash:016x}'+'.bin');dest.write_bytes(e.read_data(f,w.subchunk_toc));o=parse(dest);allobjs.update(o)
  for k,v in o.items():
   if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData':systems[k]={'sourceBin':p,'definition':v}
  queue.extend(o.get('__linked',[]))
(out/'Yasuo-systems.json').write_text(json.dumps(systems,separators=(',',':')));(out/'Yasuo-all.json').write_text(json.dumps(allobjs,separators=(',',':')))
print(json.dumps({'parsedBins':len(seen),'systems':list(systems)},indent=2))

import sys,os,json,ast,struct
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinReader
tree=ast.parse((X/'extract-inputs.py').read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=='parse'],type_ignores=[]),'parse','exec'))
h={}
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 hh,p=line.rstrip().split(' ',1)
 if p.endswith(('.bin','.subchunktoc','.bnk')):h[int(hh,16)]=p
B=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL');dest=X/'inputs';eventnames=set()
def strings(x):
 if isinstance(x,str):yield x
 elif isinstance(x,dict):
  for k,v in x.items():yield k;yield from strings(v)
 elif isinstance(x,list):
  for v in x:yield from strings(v)
for n in ['Jinx','Caitlyn','Jayce','Global','DATA','Map11']:
 wp=B/'Champions'/(n+'.wad.client') if n in ['Jinx','Caitlyn','Jayce'] else (B/'Maps/Shipping/Map11.wad.client' if n=='Map11' else B/(n+'.wad.client'));w=Wad(str(wp),h);by={e.path:e for e in w.files if e.path};allobj={};sources={};candidates=[]
 if n in ['Jinx','Caitlyn','Jayce']:
  queue=[f'data/characters/{n.lower()}/{n.lower()}.bin',f'data/characters/{n.lower()}/animations/skin0.bin']
 else:
  candidates=[p for p in by if p.endswith('.bin') and any(t in p for t in ['shared','global','summoner'])];queue=candidates
 seen=set()
 with wp.open('rb') as f:
  while queue:
   p=queue.pop(0).lower()
   if p in seen or p not in by:continue
   if n in ['Jinx','Caitlyn','Jayce'] and not p.startswith('data/characters/'+n.lower()+'/'):continue
   seen.add(p);e=by[p];local=dest/(n+'-game-'+f'{e.path_hash:016x}'+'.bin');local.write_bytes(e.read_data(f,w.subchunk_toc));o=parse(local)
   for k,v in o.items():
    if k.startswith('__'):continue
    allobj[k]=v;sources[k]=p
   eventnames.update(s for s in strings(o) if s.startswith(('Play_sfx_','Stop_sfx_')));queue.extend(o.get('__linked',[]))
 if allobj:(dest/(n+'-gameplay.json')).write_text(json.dumps({'sourceWad':str(wp),'objects':allobj,'objectSources':sources},separators=(',',':')))
 print(n,'entries',len(allobj),'files',len(seen),'candidates',len(candidates),'examples',candidates[:5],flush=True)
(X/'audio-event-names.txt').write_text('\n'.join(sorted(eventnames)))

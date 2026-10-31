import sys,json,os
from pathlib import Path
R=Path(__file__).resolve().parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinFile
names=['Jinx','Vi','Ekko','Caitlyn','Jayce','Viktor'];hashes={}
for l in (R/'hashes.game.txt').open(encoding='utf8'):
 h,p=l.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or (p.endswith('.bin') and any(p.startswith('data/characters/'+n.lower()+'/') for n in names)):hashes[int(h,16)]=p
for n in names:
 wp=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions')/(n+'.wad.client');w=Wad(str(wp),hashes);by={e.path:e for e in w.files if e.path};initial=json.loads((R/'particle-data'/(n+'.json')).read_text());queue=initial.get('__linked',[]).copy();seen=set();systems={k:{'sourceBin':'data/characters/'+n.lower()+'/skins/skin0.bin','definition':v} for k,v in initial.items() if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData'};fail=[]
 with wp.open('rb') as f:
  while queue:
   path=queue.pop(0).lower()
   if path in seen or not path.startswith('data/characters/'+n.lower()+'/') or '/animations/' in path:continue
   seen.add(path)
   if path not in by:fail.append([path,'missing']);continue
   e=by[path];p=R/'particle-data'/(n+'_'+f'{e.path_hash:016x}'+'.bin');p.write_bytes(e.read_data(f,w.subchunk_toc))
   try:
    b=BinFile(str(p),btype_version=1600);o=json.loads(json.dumps(b.to_serializable(),default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)))
    for k,v in o.items():
     if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData':systems[k]={'sourceBin':path,'definition':v}
    queue.extend(o.get('__linked',[]))
   except Exception as ex:fail.append([path,str(ex)])
 (R/'particle-data'/(n+'-systems.json')).write_text(json.dumps(systems,indent=2));(R/'particle-data'/(n+'-system-names.txt')).write_text('\n'.join(systems))
 print(n,'dependencies',len(seen),'systems',len(systems),'fails',len(fail),'examples',[k.rsplit('/',1)[-1] for k in systems][:4])
 if fail:print('FAIL',[(x[0][:65],x[1]) for x in fail[:3]])

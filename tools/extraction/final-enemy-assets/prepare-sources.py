import os,sys,json,struct,ast,re,hashlib
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent/'model-conversion';sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinReader
tree=ast.parse((R/'vfx-expansion/extract-inputs.py').read_text());exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=='parse'],type_ignores=[]),'parse','exec'))
names=sys.argv[1:] or ['Sion','Briar','Lux','Morgana','Ashe'];hashes={};audio=set()
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 hh,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or (any(p.startswith('data/characters/'+n.lower()+'/') for n in names) and p.endswith(('.bin','.luabin64','.preload','.lua'))):hashes[int(hh,16)]=p
 if p.endswith('.bnk') and any(p.startswith('assets/sounds/wwise2016/sfx/characters/'+n.lower()+'/skins/base/') for n in names):hashes[int(hh,16)]=p;audio.add(p)
B=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL');out=X/'source';out.mkdir(exist_ok=True);banks=X/'banks';banks.mkdir(exist_ok=True);eventnames=json.loads((X/'source-event-names.json').read_text()) if (X/'source-event-names.json').exists() else {};report=json.loads((X/'source-provenance.json').read_text()) if (X/'source-provenance.json').exists() else {'patch':'16.21.829.8620','patchEvidence':'League of Legends.exe ProductVersion/FileVersion read2026-10-31','banks':{},'champions':{}}
def strings(v):
 if isinstance(v,str):yield v
 elif isinstance(v,list):
  for x in v:yield from strings(x)
 elif isinstance(v,dict):
  for x in v.values():yield from strings(x)
for n in names+['Global']:
 wp=B/'Champions'/(n+'.wad.client') if n in names else B/'Global.wad.client';w=Wad(str(wp),hashes);by={e.path:e for e in w.files if e.path}
 with wp.open('rb') as f:
  for p in audio-set(report['banks']):
   if p not in by:continue
   data=by[p].read_data(f,w.subchunk_toc);dest=banks/Path(p).name;dest.write_bytes(data);report['banks'][p]={'wad':str(wp.relative_to(B)),'file':str(dest.relative_to(X)),'sha256':hashlib.sha256(data).hexdigest(),'bytes':len(data)}
  if n=='Global':continue
  queue=[f'data/characters/{n.lower()}/{n.lower()}.bin',f'data/characters/{n.lower()}/skins/skin0.bin'];seen=set();objects={};systems={};spell_sources={}
  while queue:
   p=queue.pop(0).lower()
   if p in seen or p not in by or '/animations/'in p or not p.startswith('data/characters/'+n.lower()+'/'):continue
   seen.add(p);data=by[p].read_data(f,w.subchunk_toc);dest=out/(n+'-'+f'{by[p].path_hash:016x}'+'.bin');dest.write_bytes(data);o=parse(dest);objects.update(o);queue.extend(o.get('__linked',[]))
   for k,v in o.items():
    if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData':systems[k]={'sourceBin':p,'definition':v}
    if isinstance(v,dict) and v.get('__type')=='SpellObject':spell_sources[k]={'sourceBin':p,'definition':v}
   for s in strings(o):
    if s.startswith(('Play_sfx_','Stop_sfx_')):eventnames.setdefault(s,[]).append(p)
  # Read only pertinent ultimate script strings; no code is run and no process attached.
  if n in ['Sion','Briar']:
   for p,e in by.items():
    if not p.endswith(('.lua','.luabin64','.preload')) or not any(s in p for s in ['/spells/'+n.lower()+'r','charscript'+n.lower()]):continue
    data=e.read_data(f,w.subchunk_toc)
    if data is None:continue
    dest=out/n/Path(p).name;dest.parent.mkdir(exist_ok=True);dest.write_bytes(data)
    for s in re.findall(rb'(?:Play|Stop)_sfx_[A-Za-z0-9_]+',data):eventnames.setdefault(s.decode(),[]).append(p)
  (out/(n+'-all.json')).write_text(json.dumps(objects,separators=(',',':')));(out/(n+'-systems.json')).write_text(json.dumps(systems,separators=(',',':')));(out/(n+'-spells.json')).write_text(json.dumps(spell_sources,separators=(',',':')))
  report['champions'][n]={'parsedBins':len(seen),'vfxSystems':len(systems),'spells':len(spell_sources)};print(n,report['champions'][n],flush=True)
(X/'source-provenance.json').write_text(json.dumps(report,indent=2));(X/'source-event-names.json').write_text(json.dumps(eventnames,indent=2));print('banks',len(report['banks']),'missing',audio-set(report['banks']))

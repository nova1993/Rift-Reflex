import sys,os,json
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinFile,BinReader
import struct
names=['Jinx','Caitlyn','Jayce','Riven','Ahri','Nidalee','Sylas'];h={};audio=set()
for line in (R/'hashes.game.txt').open(encoding='utf8'):
 hh,p=line.rstrip().split(' ',1)
 if p.endswith('.subchunktoc') or (p.endswith('.bin') and (any(p.startswith('data/characters/'+n.lower()+'/') for n in names) or p in ['data/globals/globals.bin','data/shared/shared.bin'])):h[int(hh,16)]=p
 if p.endswith('.bnk') and (any(p.startswith('assets/sounds/wwise2016/sfx/characters/'+n.lower()+'/skins/base/') for n in names) or 'assets/sounds/wwise2016/sfx/shared/misc_global_sfx_' in p):h[int(hh,16)]=p;audio.add(p)
base=Path('C:/Riot Games/League of Legends/Game/DATA/FINAL');out=X/'inputs';out.mkdir(parents=True,exist_ok=True);audio_out=X/'audio-banks';audio_out.mkdir(exist_ok=True);seen_audio=set();fail=[]
def parse(path):
 with path.open('rb') as f:
  magic=f.read(4)
  if magic==b'PTCH':f.read(8);magic=f.read(4)
  assert magic==b'PROP';reader=BinReader(f,btype_version=1600);ver,linked,types=reader.read_binfile_header();out={'__linked':linked,'__skipped':[]}
  for typ in types:
   pos=f.tell();length=struct.unpack('<I',f.read(4))[0];f.seek(pos)
   try:
    entry=reader.read_binfile_entry(typ);out[entry.path.to_serializable()]=entry.to_serializable()
   except Exception as ex:out['__skipped'].append({'entryTypeHash':typ,'offset':pos,'reason':str(ex)})
   f.seek(pos+4+length)
 return json.loads(json.dumps(out,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)))
for n in (sys.argv[1:] or names+['Global','DATA','Audio','Map11']):
 wp=base/'Champions'/(n+'.wad.client') if n in names else (base/'Maps/Shipping/Map11.wad.client' if n=='Map11' else base/(n+'.wad.client'));w=Wad(str(wp),h);by={e.path:e for e in w.files if e.path}
 with wp.open('rb') as f:
  for p in audio-seen_audio:
   if p in by:
    data=by[p].read_data(f,w.subchunk_toc);(audio_out/Path(p).name).write_bytes(data);seen_audio.add(p)
  if n in names[:3]:continue
  queue=[f'data/characters/{n.lower()}/skins/skin0.bin'] if n in names else ['data/shared/shared.bin','data/globals/globals.bin'];seen=set();systems={};allobjs={}
  while queue:
   p=queue.pop(0).lower()
   if p in seen or p not in by or '/animations/' in p:continue
   if n in names and not p.startswith('data/characters/'+n.lower()+'/'):continue
   seen.add(p);e=by[p];dest=out/(n+'_'+f'{e.path_hash:016x}'+'.bin');dest.write_bytes(e.read_data(f,w.subchunk_toc))
   try:o=parse(dest)
   except Exception as ex:fail.append([p,str(ex)]);continue
   allobjs.update(o)
   for k,v in o.items():
    if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData':systems[k]={'sourceBin':p,'definition':v}
   queue.extend(o.get('__linked',[]))
  if systems:
   (out/(n+'-systems.json')).write_text(json.dumps(systems,separators=(',',':')));(out/(n+'-names.txt')).write_text('\n'.join(systems));(out/(n+'-all.json')).write_text(json.dumps(allobjs,separators=(',',':')))
  print(n,'parsed',len(seen),'systems',len(systems),'audiofound',len(seen_audio),flush=True)
(X/'input-extraction.json').write_text(json.dumps({'audio':sorted(seen_audio),'audioMissing':sorted(audio-seen_audio),'parseFailures':fail},indent=2));print('Failures',fail,'missingAudio',len(audio-seen_audio))


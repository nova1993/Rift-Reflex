import os,sys,json,struct,re,subprocess,hashlib,wave,array,shutil
from pathlib import Path
X=Path(__file__).resolve().parent;R=X.parent/'model-conversion';V=R/'vfx-expansion';B=X/'banks';W=X/'wem';T=X/'txtp';D=X/'reference-deliverables/audio-reference'
for p in [W,T,D]:p.mkdir(parents=True,exist_ok=True)
for champ in ['jinx','caitlyn','jayce']:
 for typ in ['audio','events']:shutil.copyfile(V/'audio-banks'/(champ+'_base_sfx_'+typ+'.bnk'),B/(champ+'_base_sfx_'+typ+'.bnk'))
def fnv(s):
 h=2166136261
 for b in s.lower().encode():h=((h*16777619)^b)&0xffffffff
 return h
spec=[('sion','R','warning','Play_sfx_Sion_SionRSoundGlobal_Enemy','sion_base_globalult_sfx'),('briar','R','warning','Play_sfx_Briar_BriarR_cast_warning_Enemy','briar_base_globalult_sfx')]
for champ,slot,obj in [('jinx','W','JinxWMissile'),('caitlyn','Q','CaitlynQ'),('jayce','Q','JayceShockBlastMis'),('jinx','R','JinxR')]:
 cap={'jinx':'Jinx','caitlyn':'Caitlyn','jayce':'Jayce'}[champ]
 castobj={'JinxWMissile':'JinxW','JayceShockBlastMis':'JayceShockBlast'}.get(obj,obj)
 for phase,suf,spell in [('cast','OnCast',castobj),('travel','OnMissileLaunch',obj),('impact','OnHit',obj)]:
  event='Play_sfx_'+cap+'_'+spell+'_'+suf
  event={('jinx','W','impact'):'Play_sfx_Jinx_JinxWMissile_hit',('jayce','Q','impact'):'Play_sfx_Jayce_JayceShockBlastMis_hit',('jinx','R','travel'):'Play_sfx_Jinx_JinxR_missilelaunch',('jinx','R','impact'):'Play_sfx_Jinx_JinxR_hit'}.get((champ,slot,phase),event)
  spec.append((champ,slot,phase,event,champ+'_base_sfx'))
spec=json.loads((X/'audio-reference-specs.json').read_text())
banks=sorted({s[4] for s in spec});bank_info={};media_info={}
for base in banks:
 for typ in ['audio','events']:
  p=B/(base+'_'+typ+'.bnk');b=p.read_bytes();off=0;chunks={}
  while off<len(b):
   t=b[off:off+4];sz=struct.unpack_from('<I',b,off+4)[0];chunks[t]=b[off+8:off+8+sz];off+=8+sz
  bank_info[p.name]={'sha256':hashlib.sha256(b).hexdigest(),'bytes':len(b),'events':[]}
  if typ=='audio':
   didx=chunks.get(b'DIDX',b'');data=chunks.get(b'DATA',b'')
   for i in range(0,len(didx),12):
    id,start,length=struct.unpack_from('<III',didx,i);src=data[start:start+length];(W/(str(id)+'.wem')).write_bytes(src);media_info[id]={'bank':p.name,'offsetInData':start,'bytes':length,'sha256':hashlib.sha256(src).hexdigest()}
  elif b'HIRC'in chunks:
   h=chunks[b'HIRC'];j=4
   for _ in range(struct.unpack_from('<I',h,0)[0]):
    t=h[j];sz=struct.unpack_from('<I',h,j+1)[0];id=struct.unpack_from('<I',h,j+5)[0]
    if t==4:bank_info[p.name]['events'].append(id)
    j+=5+sz
selected=[];missing=[]
for champ,slot,phase,event,bank in spec:
 id=fnv(event)
 if id not in bank_info[bank+'_events.bnk']['events']:missing.append({'event':event,'eventId':id,'bank':bank});continue
 selected.append({'champion':champ,'slot':slot,'phase':phase,'eventName':event,'eventId':id,'bank':bank,'asset':champ+'-'+slot.lower()+'-'+phase+'.wav'})
(X/'wwnames.txt').write_text('\n'.join(s['eventName'] for s in selected)+'\n')
args=[sys.executable,str(V/'tools/wwiser/wwiser-master/wwiser.py'),*[str(B/(b+'_events.bnk')) for b in banks],'-d','none','-g','-gd','-gwd','-go',str(T),'-gw','../wem','-gv','1.0','-nl',str(X/'wwnames.txt'),'-gf',*[str(s['eventId']) for s in selected]]
p=subprocess.run(args,capture_output=True,text=True);(X/'wwiser-generation.log').write_text(p.stdout+'\n'+p.stderr);assert p.returncode==0
vgm=V/'tools/vgmstream/vgmstream-cli.exe';results=[];fail=[]
for s in selected:
 matches=list(T.glob(s['eventName']+'*.txtp'))
 if len(matches)!=1:fail.append({'event':s,'reason':'TXTP variants require review','files':[p.name for p in matches]});continue
 txtp=matches[0];recipe=txtp.read_text();dst=D/s['asset'];p=subprocess.run([str(vgm),'-i','-W','1','-o',str(dst),str(txtp)],capture_output=True,text=True)
 if p.returncode:fail.append({'event':s,'reason':p.stderr});continue
 with wave.open(str(dst),'rb') as w:
  assert w.getsampwidth()==2;frames=w.getnframes();rate=w.getframerate();channels=w.getnchannels();a=array.array('h',w.readframes(frames));peak=max(abs(v) for v in a)/32768
 if peak==0:fail.append({'event':s,'reason':'Decoded silence'});continue
 md=subprocess.run([str(vgm),'-I','-m',str(txtp)],capture_output=True,text=True)
 media=[int(id) for id in re.findall(r'/([0-9]+)\.wem',recipe)]
 metadata=json.loads(md.stdout);loop=metadata.get('loopingInfo');delays=[float(t)/1000 for t in re.findall(r'\[DelayTime\]: ([0-9.]+)',recipe)]
 s.update(bytes=dst.stat().st_size,sha256=hashlib.sha256(dst.read_bytes()).hexdigest(),durationSeconds=frames/rate,sampleRate=rate,channels=channels,peak=peak,loop=bool(loop),loopStartSeconds=loop['start']/rate if loop else None,loopEndSeconds=loop['end']/rate if loop else None,originalActionDelaysSeconds=delays,actionDelaysBakedIntoWav=True,sourceMedia=[{'id':id,**media_info.get(id,{})} for id in media],eventGraph=recipe,metadataRaw=md.stdout)
 results.append(s)
report={'patch':'16.21.829.8620','patchEvidence':'Installed Game/League of Legends.exe FileVersion and ProductVersion','format':'RIFF WAV PCM16; original Vorbis sources decoded through original Wwise event graph','tools':['wwiser v20260808','vgmstream r2168'],'sourceBanks':bank_info,'events':results,'missingEventNames':missing,'decodeFailures':fail,'totalAudioBytes':sum(s['bytes'] for s in results),'limitations':['Original event node gains preserved; original random first variant fixed for reproducibility. No synthetic replacement.','Wwise global routing/reverb/distance buses unavailable; these are dry event mixes, not full client audio engine output.','Travel cues with loop markers require explicit browser loop scheduling and stop on impact/cancellation. MetadataRaw preserves decoder markers; do not blindly loop all travel files.','Lux impact events are named OnBuffActivate (root onset); secondary target has a separate event. End cues belong to root expiration. Hook pull/recast and Velkoz split phases must not be fired on initial cast.']}
(D/'audio-manifest.json').write_text(json.dumps(report,indent=2));print(json.dumps({'events':[{k:e[k] for k in ['champion','slot','phase','asset','durationSeconds','bytes']} for e in results],'missing':missing,'failures':fail,'audioBytes':report['totalAudioBytes']},indent=2))

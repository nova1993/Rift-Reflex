import struct,json,subprocess,sys
from pathlib import Path
X=Path(__file__).resolve().parent;B=X/'audio-banks';W=B/'wem';W.mkdir(exist_ok=True)
events=[{'id':0,'champion':'Jinx','spell':'W','event':'Play_sfx_Jinx_JinxW_OnCast','eventId':3927059411},{'id':1,'champion':'Caitlyn','spell':'Q','event':'Play_sfx_Caitlyn_CaitlynQ_OnCast','eventId':2317345381},{'id':2,'champion':'Jayce','spell':'Q','event':'Play_sfx_Jayce_JayceShockBlast_OnCast','eventId':3037984592},{'id':3,'champion':'Jinx','spell':'R','event':'Play_sfx_Jinx_JinxR_OnCast','eventId':1314645828}]
for name in ['jinx','caitlyn','jayce']:
 p=B/(name+'_base_sfx_audio.bnk');b=p.read_bytes();off=0;chunks={}
 while off<len(b):
  typ=b[off:off+4];size=struct.unpack_from('<I',b,off+4)[0];chunks[typ]=b[off+8:off+8+size];off+=8+size
 didx=chunks[b'DIDX'];data=chunks[b'DATA']
 for i in range(0,len(didx),12):
  id,start,length=struct.unpack_from('<III',didx,i);(W/(str(id)+'.wem')).write_bytes(data[start:start+length])
(B/'cast-wwnames.txt').write_text('\n'.join(e['event'] for e in events)+'\n')
out=X/'audio-txtp/casts';out.mkdir(parents=True,exist_ok=True)
args=[sys.executable,str(X/'tools/wwiser/wwiser-master/wwiser.py'),*[str(B/(n+'_base_sfx_events.bnk')) for n in ['jinx','caitlyn','jayce']],'-d','none','-g','-gd','-go',str(out),'-gw','../../audio-banks/wem','-gv','1.0','-nl',str(B/'cast-wwnames.txt'),'-gf',*[str(e['eventId']) for e in events]]
p=subprocess.run(args,text=True,capture_output=True);print(p.stdout,p.stderr);assert p.returncode==0
(X/'cast-event-selection.json').write_text(json.dumps(events,indent=2));print('TXTP files',[p.name for p in out.glob('*.txtp')])

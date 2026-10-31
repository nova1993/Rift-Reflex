import json,re,subprocess,hashlib,wave,array
from pathlib import Path
X=Path(__file__).resolve().parent
out=X/'deliverables/audio';out.mkdir(parents=True,exist_ok=True)
tool=X/'tools/vgmstream/vgmstream-cli.exe'
events=json.loads((X/'cast-event-selection.json').read_text())
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for e in events:
    txtp=next((X/'audio-txtp/casts').glob(e['event']+'*.txtp'))
    recipe=txtp.read_text()
    wem_ids=re.findall(r'/([0-9]+)\.wem',recipe)
    dst=out/('cast-%s-%s-%s.wav'%(e['id'],e['champion'].lower(),e['spell'].lower()))
    p=subprocess.run([str(tool),'-i','-W','1','-o',str(dst),str(txtp)],capture_output=True,text=True)
    print(p.stdout,p.stderr);assert p.returncode==0
    with wave.open(str(dst),'rb') as w:
        assert w.getsampwidth()==2
        samples=array.array('h',w.readframes(w.getnframes()))
        e.update({'asset':dst.name,'channels':w.getnchannels(),'sampleRate':w.getframerate(),'frames':w.getnframes(),'durationSeconds':w.getnframes()/w.getframerate(),'bytes':dst.stat().st_size,'peakNormalized':max(abs(v) for v in samples)/32768,'rmsNormalized':(sum(float(v)*v for v in samples)/len(samples))**.5/32768,'sha256':sha(dst)})
    name=e['champion'].lower()
    e['source']={'wad':'Game/DATA/FINAL/Champions/'+e['champion']+'.wad.client','eventBank':'assets/sounds/wwise2016/sfx/characters/'+name+'/skins/base/'+name+'_base_sfx_events.bnk','audioBank':'assets/sounds/wwise2016/sfx/characters/'+name+'/skins/base/'+name+'_base_sfx_audio.bnk','eventBankSha256':sha(X/'audio-banks'/(name+'_base_sfx_events.bnk')),'audioBankSha256':sha(X/'audio-banks'/(name+'_base_sfx_audio.bnk')),'selectedMediaId':int(wem_ids[0]),'availableRandomVariants':[int(v) for v in wem_ids],'selectedMediaSha256':sha(X/'audio-banks/wem'/(wem_ids[0]+'.wem')),'authoredGainDb':float(re.search(r'#v ([\d.-]+)dB',recipe)[1]),'eventGraph':recipe}
    assert e['peakNormalized']>0 and e['durationSeconds']>0
manifest={'schemaVersion':1,'purpose':'Original base-skin cast-start cues, same asset for real and fake casts','fakesUseSameCastCue':True,'format':'RIFF WAVE PCM signed16 little-endian','provenance':{'installedClientPatch':'16.21','tools':['wwiser v20260808','vgmstream r2168'],'selection':'First original random/shuffle variant is fixed for consistent training cues; one original variant for each of three randomized events. Jayce has one source.','eventNameVerification':'Lowercase FNV-1 32-bit event names match actual event-bank HIRC IDs.','gain':'Original sound/event node gains retained. Master normalization disabled (wwiser -gv 1.0). No EQ, pitch, trimming, compression, or invented sounds.','limitations':['Three missing Wwise routing buses were not reconstructed; game-wide bus gain, reverb, distance attenuation and dynamic mix are not reproduced.','These files are cast-start cues only, not missile travel or impact events.']},'events':events,'totalAudioBytes':sum(e['bytes'] for e in events)}
assert manifest['totalAudioBytes']<=5*1024*1024
(out/'cast-audio-manifest.json').write_text(json.dumps(manifest,indent=2))
print(json.dumps({'totalAudioBytes':manifest['totalAudioBytes'],'events':[{k:e[k] for k in ['id','asset','durationSeconds','bytes','peakNormalized','rmsNormalized']} for e in events]},indent=2))

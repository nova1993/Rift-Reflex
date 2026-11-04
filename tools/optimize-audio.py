from pathlib import Path
import subprocess,json,hashlib
ROOT=Path(__file__).resolve().parents[1];DIST=ROOT/'dist'
FFMPEG=Path(r'C:\Users\EM\Documents\Codex\2026-10-28\i-want-a-prompte-likoe-this\work\python_libs\imageio_ffmpeg\binaries\ffmpeg-win-x86_64-v7.1.exe')
manifest=json.loads((DIST/'asset-packs.json').read_text())
originals=ROOT/'source-assets'/'audio-originals';originals.mkdir(exist_ok=True)
out=DIST/'assets'/'audio-delivery';out.mkdir(exist_ok=True)
results=[]
for p in sorted((DIST/'assets'/'threat-audio').glob('*.wav')):
 raw=p.read_bytes();saved=originals/p.name
 if not saved.exists():saved.write_bytes(raw)
 assert saved.read_bytes()==raw
 temp=out/(p.stem+'.ogg')
 subprocess.run([str(FFMPEG),'-v','error','-y','-i',str(saved),'-c:a','libvorbis','-q:a','6',str(temp)],check=True,timeout=30)
 data=temp.read_bytes();digest=hashlib.sha256(data).hexdigest();target=out/(p.stem+'-'+digest[:16]+'.ogg');temp.replace(target)
 manifest['files'][p.relative_to(DIST).as_posix()]={'file':target.relative_to(DIST).as_posix(),'encoding':'identity','bytes':len(data),'type':'audio/ogg','sha256':digest}
 results.append({'name':p.name,'before':len(raw),'after':len(data)})
 # Retain WAV in dist for historical diagnostic tools; runtime uses Ogg mapping.
(DIST/'asset-packs.json').write_text(json.dumps(manifest,separators=(',',':')))
(ROOT/'docs'/'qa'/'final'/'audio-optimization.json').write_text(json.dumps(results,indent=2))
print(json.dumps({'count':len(results),'before':sum(r['before'] for r in results),'after':sum(r['after'] for r in results)}))

"""Generate versioned WebP delivery copies; preserve every original outside dist.
No resizing, alpha changes, geometry changes, or champion/VFX edits.
Run with the project's Python runtime (Pillow + numpy).
"""
from pathlib import Path
from PIL import Image
import numpy as np
import hashlib, io, json, math
ROOT=Path(__file__).resolve().parents[1]
DIST=ROOT/'dist'
ORIGINALS=ROOT/'source-assets'/'texture-originals'
OUT=DIST/'assets'/'optimized-terrain'
OUT.mkdir(parents=True,exist_ok=True)
manifest=json.loads((DIST/'asset-packs.json').read_text())
files=list((DIST/'assets'/'rift'/'textures').glob('*.webp'))
files+=list((DIST/'assets'/'maps'/'textures').glob('*.webp'))
# Reproducible reruns read retained originals, not already compressed derivatives.
files+=list(ORIGINALS.rglob('*.webp'))
report_path=ROOT/'docs'/'qa'/'final'/'terrain-optimization.json'
previous={r['file']:r for r in json.loads(report_path.read_text()).get('textures',[])} if report_path.exists() else {}
results=[]
for p in sorted(set(files)):
    rel=p.relative_to(ORIGINALS) if p.is_relative_to(ORIGINALS) else p.relative_to(DIST)
    prior=manifest['files'].get(rel.as_posix(),{})
    if rel.as_posix() in previous and prior.get('encoding')=='identity' and (DIST/prior['file']).exists():
        results.append(previous[rel.as_posix()]);continue
    original=ORIGINALS/rel
    if original.exists(): raw=original.read_bytes()
    else:
        raw=p.read_bytes();original.parent.mkdir(parents=True,exist_ok=True);original.write_bytes(raw)
    im=Image.open(io.BytesIO(raw)).convert('RGBA')
    src=np.asarray(im).astype(np.float32)
    chosen=raw;psnr=None;quality='original'
    for q in (92,96):
        buf=io.BytesIO();im.save(buf,format='WEBP',quality=q,method=4,exact=True)
        candidate=buf.getvalue();decoded=np.asarray(Image.open(io.BytesIO(candidate)).convert('RGBA')).astype(np.float32)
        assert np.array_equal(src[:,:,3],decoded[:,:,3]),'Alpha changed: '+str(rel)
        visible=src[:,:,3]>0
        mse=float(np.mean((src[:,:,:3][visible]-decoded[:,:,:3][visible])**2)) if visible.any() else 0
        metric=10*math.log10(255**2/mse) if mse else 100
        if metric>=38:
            if len(candidate)<len(raw)*0.9:chosen=candidate;psnr=metric;quality=q
            break
    digest=hashlib.sha256(chosen).hexdigest()
    target=OUT/(digest[:20]+'.webp');target.write_bytes(chosen)
    manifest['files'][rel.as_posix()]={'file':target.relative_to(DIST).as_posix(),'bytes':len(chosen),'encoding':'identity','type':'image/webp','sha256':digest}
    # Only remove the deployment duplicate after the byte-exact original is safe.
    if p.is_relative_to(DIST):
        assert p.resolve().is_relative_to((DIST/'assets').resolve())
        assert original.read_bytes()==raw
        p.unlink()
    results.append({'file':rel.as_posix(),'original':len(raw),'delivery':len(chosen),'quality':quality,'psnrDb':psnr,'size':im.size})
(DIST/'asset-packs.json').write_text(json.dumps(manifest,separators=(',',':')))
report={'count':len(results),'before':sum(r['original'] for r in results),'after':sum(r['delivery'] for r in results),'textures':results}
(ROOT/'docs'/'qa'/'final'/'terrain-optimization.json').write_text(json.dumps(report,indent=2))
print(json.dumps({k:v for k,v in report.items() if k!='textures'}))

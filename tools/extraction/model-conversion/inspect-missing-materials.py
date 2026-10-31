import sys,os,json,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.binfile import BinFile
b=BinFile(str(ROOT/'rift-data/data/maps/mapgeometry/map11/base_srx.materials.normalized.bin'),btype_version=1600)
targets=['gromp','puddle','vertexdeform','faelights'];rows={}
for e in b.entries:
 path=str(e.path)
 if any(s in path.lower() for s in targets):
  d=e.to_serializable();rows[path]=d;print(path,json.dumps({k:v for k,v in d.items() if k in ['samplerValues','paramValues','techniques']},default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v))[:4200])
(ROOT/'missing-materials.json').write_text(json.dumps(rows,indent=2,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)))

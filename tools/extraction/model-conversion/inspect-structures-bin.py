import sys,os,json
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.binfile import BinFile
for p in (ROOT/'structures-data/data').rglob('*.bin'):
 try:
  b=BinFile(str(p),btype_version=1600);data=b.to_serializable();out=p.with_suffix('.json');out.write_text(json.dumps(data,indent=2,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)))
  if p.name=='skin0.bin':print(str(p.parent.parent.name),json.dumps(data,default=str)[:1800])
  else:print(p.name,'OK',out.stat().st_size)
 except Exception as e:print(p,type(e).__name__,str(e))

import sys,os,struct,json,io
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.binfile import BinFile
for name in ['base','base_srx']:
 data=(ROOT/f'rift-data/data/maps/mapgeometry/map11/{name}.materials.bin').read_bytes();pos=8;n=struct.unpack_from('<I',data,pos)[0];pos+=4
 for _ in range(n):l=struct.unpack_from('<H',data,pos)[0];pos+=2+l
 n=struct.unpack_from('<I',data,pos)[0];pos+=4;types=struct.unpack_from('<'+str(n)+'I',data,pos);pos+=4*n
 for typ in types:
  length=struct.unpack_from('<I',data,pos)[0];record=data[pos:pos+4+length];pos+=4+length
  if typ!=0xdde8c114:continue
  try:
   f=BinFile(io.BytesIO(b'PROP'+struct.pack('<IIII',3,0,1,typ)+record),btype_version=1600)
   out=f.to_serializable();(ROOT/f'{name}-mapcontainer.json').write_text(json.dumps(out,indent=2,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)));print(name,'OK',str(out)[:1600])
  except Exception as e:print(name,type(e).__name__,str(e))

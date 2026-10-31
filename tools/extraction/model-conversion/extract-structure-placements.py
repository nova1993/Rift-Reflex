import sys,os,struct,json,io
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.binfile import BinFile,compute_binhash
p=ROOT/'rift-data/data/maps/mapgeometry/map11/base_srx.materials.bin';data=p.read_bytes();n=struct.unpack_from('<I',data,12)[0];types=struct.unpack_from('<'+str(n)+'I',data,16);pos=16+4*n;out={};fails=[]
for typ in types:
 length=struct.unpack_from('<I',data,pos)[0];record=data[pos:pos+4+length];pos+=4+length
 if typ!=compute_binhash('MapPlaceableContainer'):continue
 try:
  f=BinFile(io.BytesIO(b'PROP'+struct.pack('<IIII',3,0,1,typ)+record),btype_version=1600);out.update(f.to_serializable())
 except Exception as e:fails.append(str(e))
(ROOT/'rift-placeables.json').write_text(json.dumps(out,indent=2,default=lambda v:v.to_serializable() if hasattr(v,'to_serializable') else str(v)))
print('parsed',len(out),'fails',fails,'keys',list(out.keys()))

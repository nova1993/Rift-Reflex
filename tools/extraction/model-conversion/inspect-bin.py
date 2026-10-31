import sys,traceback,os,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.binfile import BinFile,BinReader,BinType,BinHashValue
if '--wide' in sys.argv: BinReader._vtype_to_bvalue_reader[BinType.HASH]=lambda self: BinHashValue(self.read_fmt('<Q')[0])
p=Path(sys.argv[1]) if len(sys.argv)>1 else ROOT/'map-conversion/data/maps/mapgeometry/map12/crepe.materials.bin'
print('Header',p.read_bytes()[:48].hex())
old=BinReader.read_field;events=[]
def wrapped(self):
 pos=self.f.tell();data=self.f.read(40);self.f.seek(pos);events.append((pos,data.hex(),data))
 if '--nameswide' in sys.argv and data[4]==17 and struct.unpack_from('<I',data)[0]==0x8d39bde6:
  self.f.read(5)
  from cdtb.binfile import BinField
  return BinField(0x8d39bde6,BinType.HASH,BinHashValue(self.read_fmt('<Q')[0]))
 return old(self)
BinReader.read_field=wrapped
try:
 b=BinFile(str(p),btype_version=1600);print('SUCCESS',b.version,len(b.entries))
except Exception as e:
 traceback.print_exc(limit=3)
 print('Last fields',events[-12:])

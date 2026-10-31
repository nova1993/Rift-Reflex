import struct,sys,json
from pathlib import Path
ROOT=Path(__file__).resolve().parent
p=Path(sys.argv[1]);data=p.read_bytes();pos=8
def u32(off):return struct.unpack_from('<I',data,off)[0]
deps=u32(pos);pos+=4
for _ in range(deps):n=struct.unpack_from('<H',data,pos)[0];pos+=2+n
count=u32(pos);pos+=4;types=struct.unpack_from('<'+str(count)+'I',data,pos);pos+=count*4
records=[]
for typ in types:
 size=u32(pos);rec=bytearray(data[pos:pos+4+size]);pos+=4+size
 if typ!=0xff9d3409:continue
 # Current map StaticMaterialDef.name is a 64-bit hash. Its informational name
 # is unused for matching (object path hash is used). Replace it with an old
 # string of the exact same byte length. Geometry/material lookup unchanged.
 assert struct.unpack_from('<I',rec,10)[0]==0x8d39bde6
 if rec[14]==17:rec[14]=16;rec[15:23]=b'\x06\x00hashed'
 records.append((typ,rec))
# Minimal MapContainer supplies defaults, excluding unrelated particle systems.
container=struct.pack('<IIIH',6,0x12345678,0,0) # replace below correct record
container=struct.pack('<IIH',6,0x12345678,0)
records.append((0xdde8c114,container))
out=b'PROP'+struct.pack('<III',3,0,len(records))+b''.join(struct.pack('<I',t) for t,r in records)+b''.join(r for t,r in records)
dest=p.with_name(p.name.replace('.bin','.normalized.bin'));dest.write_bytes(out)
print(json.dumps({'materials':len(records)-1,'destination':str(dest),'bytes':len(out)}))

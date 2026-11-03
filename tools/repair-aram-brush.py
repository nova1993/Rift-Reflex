"""Green ARAM brush; retain original geometry/UV/texture and replace wind weights masquerading as vertex colour."""
import gzip,json,struct,hashlib
from pathlib import Path
root=Path(__file__).resolve().parents[1]
packs_path=root/'dist/asset-packs.json';packs=json.loads(packs_path.read_text());count=0
for path in (root/'dist/assets/maps/howling-abyss').glob('*.glb.gz'):
 raw=gzip.decompress(path.read_bytes());n=struct.unpack_from('<I',raw,12)[0];g=json.loads(raw[20:20+n]);data=bytearray(raw[28+n:]);changed=False
 for m in g['meshes']:
  for p in m['primitives']:
   mat=g['materials'][p['material']]
   if not mat.get('name','').endswith('/Wall_of_Grass'):continue
   c=g['accessors'][p['attributes']['COLOR_0']];assert c['componentType']==5121 and c['type']=='VEC4'
   v=g['bufferViews'][c['bufferView']];offset=v.get('byteOffset',0)+c.get('byteOffset',0);stride=v.get('byteStride',4)
   for i in range(c['count']):data[offset+i*stride:offset+i*stride+4]=bytes([16,74,10,255])
   mat['pbrMetallicRoughness']['baseColorFactor']=[1,1,1,1];changed=True;count+=1
 if changed:
  j=json.dumps(g,separators=(',',':')).encode();j+=b' '*(-len(j)%4)
  raw=b'glTF'+struct.pack('<II',2,28+len(j)+len(data))+struct.pack('<II',len(j),0x4e4f534a)+j+struct.pack('<II',len(data),0x004e4942)+data
  path.write_bytes(gzip.compress(raw,compresslevel=9,mtime=0));logical=path.relative_to(root/'dist').as_posix()[:-3]
  packs['files'][logical]['bytes']=len(raw);packs['files'][logical]['sha256']=hashlib.sha256(raw).hexdigest()
packs_path.write_text(json.dumps(packs,separators=(',',':')))
print(f'Corrected {count} ARAM brush primitives; other materials unchanged.')

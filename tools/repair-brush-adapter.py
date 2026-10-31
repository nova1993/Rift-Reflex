"""Restore grass tint in converted static meshes; original atlas/geometry stay intact.
Run with the extracted installed-client grasstint_srx.dds and Oracle radar.dds folder.
COLOR_0 in VertexDeform holds wind weights, not PBR colors. Replace those adapter
colors with chroma sampled from the original map tint (per brush instance).
This is a static tint adapter, not an implementation of Riot's grass shader.
"""
import argparse,gzip,json,struct,hashlib
from pathlib import Path
from PIL import Image
parser=argparse.ArgumentParser();parser.add_argument('source',type=Path);args=parser.parse_args()
root=Path(__file__).resolve().parents[1];out=root/'dist/assets/rift'
tint=Image.open(args.source/'grasstint_srx.dds').convert('RGB')
report={'method':__doc__,'source':json.loads((args.source/'sources.json').read_text()),'chunks':[]}
for path in sorted(out.glob('rift-chunk-*.glb.gz')):
 raw=gzip.decompress(path.read_bytes());length=struct.unpack_from('<I',raw,12)[0];model=json.loads(raw[20:20+length]);data=bytearray(raw[28+length:]);count=0
 for mesh in model['meshes']:
  for primitive in mesh['primitives']:
   mat=model['materials'][primitive['material']]
   if 'VertexDeform' not in mat.get('name',''):continue
   position=model['accessors'][primitive['attributes']['POSITION']];color=model['accessors'][primitive['attributes']['COLOR_0']]
   assert color['componentType']==5121 and color['type']=='VEC4'
   x=(position['min'][0]+position['max'][0])/2;z=(position['min'][2]+position['max'][2])/2
   px=max(0,min(tint.width-1,round(x/15000*(tint.width-1))));py=max(0,min(tint.height-1,round((1-z/15000)*(tint.height-1))))
   samples=[tint.getpixel((max(0,min(tint.width-1,px+dx)),max(0,min(tint.height-1,py+dy)))) for dx in range(-2,3) for dy in range(-2,3)]
   # Prefer green grass samples over a neighboring stone path in the low-resolution tint map.
   for radius in [4,8,16,32,64]:
    if any(c[1]>max(c[0],c[2])+10 for c in samples):break
    samples.extend(tint.getpixel((max(0,min(tint.width-1,px+dx)),max(0,min(tint.height-1,py+dy)))) for dx in range(-radius,radius+1,2) for dy in range(-radius,radius+1,2))
   rgb=max(samples,key=lambda c:c[1]-max(c[0],c[2]));peak=max(rgb)
   # The browser's unlit material needs a static shade term in place of the
   # original grass lighting. Preserve source hue and retain darker leaf detail.
   factor=bytes([round(255*0.72*(v/max(1,peak))**3.2) for v in rgb]+[255])
   view=model['bufferViews'][color['bufferView']];start=view.get('byteOffset',0)+color.get('byteOffset',0);stride=view.get('byteStride',4)
   for i in range(color['count']):data[start+i*stride:start+i*stride+4]=factor
   mat['pbrMetallicRoughness']['baseColorFactor']=[1,1,1,1];count+=1
 if count:
  encoded=json.dumps(model,separators=(',',':')).encode();encoded+=b' '*(-len(encoded)%4)
  body=b'glTF'+struct.pack('<II',2,28+len(encoded)+len(data))+struct.pack('<II',len(encoded),0x4e4f534a)+encoded+struct.pack('<II',len(data),0x004e4942)+data
  path.write_bytes(gzip.compress(body,compresslevel=9,mtime=0));report['chunks'].append({'file':path.name,'brushInstances':count})
oracle=root/'dist/assets/oracle';oracle.mkdir(exist_ok=True)
Image.open(args.source/'global_trinket_spotter_radar.dds').save(oracle/'radar.png',optimize=True)
(oracle/'source.json').write_text(json.dumps(report,indent=2)+'\n')
pack_path=root/'dist/asset-packs.json';packs=json.loads(pack_path.read_text())
for logical,entry in packs['files'].items():
 if logical.startswith('assets/rift/rift-chunk-'):
  raw=gzip.decompress((root/'dist'/entry['file']).read_bytes());entry.update(bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest())
pack_path.write_text(json.dumps(packs,separators=(',',':'))+'\n')
index_path=out/'rift-index.json';index=json.loads(index_path.read_text())
for chunk in index['chunks']:chunk['bytes']=packs['files']['assets/rift/'+chunk['file']]['bytes']
index['totalGlbBytes']=sum(c['bytes'] for c in index['chunks']);index_path.write_text(json.dumps(index,indent=2)+'\n')
print('Tint restored:',sum(c['brushInstances'] for c in report['chunks']),'brush instances;',len(report['chunks']),'chunks; original Oracle radar decoded')

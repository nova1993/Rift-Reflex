import json,struct,sys,math
from pathlib import Path
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/rift')
idx=json.loads((OUT/'rift-index.json').read_text());nav=json.loads((OUT/'navigation.json').read_text());nav['sourceAsset']='assets/maps/navgrid/map11/aipath_srx_3.aimesh_ngrid';(OUT/'navigation.json').write_text(json.dumps(nav,separators=(',',':')))
keep={c['file'] for c in idx['chunks']}
for i in range(32):
 p=OUT/f'rift-chunk-{i:02}.glb'
 if p.exists() and p.name not in keep:p.unlink()
refs=set();samples={k:{'expected':s['original'][1],'hits':[]} for k,s in nav['suggestedSpawns'].items()}
for chunk in idx['chunks']:
 p=OUT/chunk['file'];raw=p.read_bytes();assert raw[:4]==b'glTF' and struct.unpack_from('<I',raw,8)[0]==len(raw) and len(raw)<25*1024*1024
 jl=struct.unpack_from('<I',raw,12)[0];g=json.loads(raw[20:20+jl]);blob=memoryview(raw)[28+jl:]
 for image in g['images']:
  tex=(OUT/image['uri']).resolve();assert tex.is_relative_to(OUT.resolve()) and tex.read_bytes()[:8]==b'\x89PNG\r\n\x1a\n';refs.add(tex)
 assert all('KHR_materials_unlit' in m.get('extensions',{}) for m in g['materials'])
 for view in g['bufferViews']:assert view.get('byteOffset',0)+view['byteLength']<=len(blob)
 for node in g['nodes']:
  m=node['matrix'];mesh=g['meshes'][node['mesh']]
  def tr(v):return [sum(m[k*4+r]*v[k] for k in range(3))+m[12+r] for r in range(3)]
  for pr in mesh['primitives']:
   a=g['accessors'][pr['attributes']['POSITION']];vs=[tr([a['max'][0] if j&1 else a['min'][0],a['max'][1] if j&2 else a['min'][1],a['max'][2] if j&4 else a['min'][2]]) for j in range(8)];mn=[min(v[i] for v in vs) for i in range(3)];mx=[max(v[i] for v in vs) for i in range(3)]
   tests=[(k,s['original']) for k,s in nav['suggestedSpawns'].items() if mn[0]<=s['original'][0]<=mx[0] and mn[2]<=s['original'][2]<=mx[2]]
   if not tests:continue
   v=g['bufferViews'][a['bufferView']];start=v.get('byteOffset',0)+a.get('byteOffset',0);stride=v.get('byteStride',12);positions=[tr(struct.unpack_from('<3f',blob,start+i*stride)) for i in range(a['count'])]
   ai=g['accessors'][pr['indices']];vi=g['bufferViews'][ai['bufferView']];start=vi.get('byteOffset',0)+ai.get('byteOffset',0);fmt={5123:'H',5125:'I'}[ai['componentType']];indices=struct.unpack_from('<'+str(ai['count'])+fmt,blob,start)
   for k,p in tests:
    x,z=p[0],p[2]
    for j in range(0,len(indices),3):
     av,bv,cv=[positions[indices[j+t]] for t in range(3)];den=(bv[2]-cv[2])*(av[0]-cv[0])+(cv[0]-bv[0])*(av[2]-cv[2])
     if abs(den)<1e-8:continue
     u=((bv[2]-cv[2])*(x-cv[0])+(cv[0]-bv[0])*(z-cv[2]))/den;v=((cv[2]-av[2])*(x-cv[0])+(av[0]-cv[0])*(z-cv[2]))/den
     if u>=-1e-5 and v>=-1e-5 and u+v<=1.00001:samples[k]['hits'].append(round(u*av[1]+v*bv[1]+(1-u-v)*cv[1],3))
for k,s in samples.items():s['nearest']=min(s['hits'],key=lambda y:abs(y-s['expected'])) if s['hits'] else None;s['error']=None if s['nearest'] is None else round(abs(s['nearest']-s['expected']),3);s['hits']=sorted(set(s['hits']))
idx['sharedTextureCount']=len(refs);idx['sharedTextureBytes']=sum(p.stat().st_size for p in refs);idx['totalAssetBytes']=idx['totalGlbBytes']+idx['sharedTextureBytes'];idx['groundHeightValidation']=samples
(OUT/'rift-index.json').write_text(json.dumps(idx,indent=2)+'\n')
report={'chunks':len(idx['chunks']),'sharedTextures':len(refs),'totalBytes':idx['totalAssetBytes'],'maxChunkBytes':max(c['bytes'] for c in idx['chunks']),'heightChecks':samples};(OUT/'validation.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))

import json, struct, subprocess, sys, hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image
OUT=ROOT.parents[1]/'outputs/arcane-survivors/dist/assets/rift'
DATA=ROOT/'rift-data'
definitions=json.loads((ROOT/'missing-materials.json').read_text())
idx=json.loads((OUT/'rift-index.json').read_text())
helper='Maps/MapGeometry/Map11/Materials/FaeLights_Prototype_Mat'
converted={}; patched={}; removed=0
for chunk in idx['chunks']:
 p=OUT/chunk['file'];raw=p.read_bytes();jl=struct.unpack_from('<I',raw,12)[0];g=json.loads(raw[20:20+jl]);blob=raw[28+jl:]
 active={pr['material'] for mesh in g['meshes'] for pr in mesh['primitives']}
 helper_ids={i for i,m in enumerate(g['materials']) if m.get('name')==helper}
 for mi in sorted(active):
  mat=g['materials'][mi];name=mat.get('name','');pbr=mat.setdefault('pbrMetallicRoughness',{})
  if 'baseColorTexture' in pbr or name==helper:continue
  definition=definitions.get(name)
  if not definition:raise RuntimeError('No definition for '+name)
  source=next((s['texturePath'].lower() for s in definition.get('samplerValues',[]) if s.get('TextureName')=='DiffuseTexture'),None)
  if not source:raise RuntimeError('No diffuse texture for '+name)
  if source not in converted:
   tex=DATA/source
   assert tex.is_file(),tex
   subprocess.run([str(ROOT/'tex2dds.exe'),str(tex)],check=True,stdout=subprocess.DEVNULL)
   im=Image.open(tex.with_suffix('.dds')).convert('RGBA');im.thumbnail((1024,1024),Image.Resampling.LANCZOS)
   filename=Path(source).stem+'.png';out=OUT/'textures'/filename;im.save(out,optimize=True)
   hist=im.getchannel('A').histogram();total=im.width*im.height
   converted[source]={'uri':'textures/'+filename,'size':list(im.size),'alphaRange':list(im.getchannel('A').getextrema()),'transparentRatio':round(sum(hist[:30])/total,4),'partialAlphaRatio':round(sum(hist[30:250])/total,4),'bytes':out.stat().st_size}
  record=converted[source];uri=record['uri']
  g.setdefault('samplers',[])
  if not g['samplers']:g['samplers'].append({'magFilter':9729,'minFilter':9987,'wrapS':10497,'wrapT':10497})
  image_index=next((i for i,image in enumerate(g['images']) if image.get('uri')==uri),None)
  if image_index is None:image_index=len(g['images']);g['images'].append({'uri':uri,'mimeType':'image/png'})
  texture_index=len(g['textures']);g['textures'].append({'source':image_index,'sampler':0})
  pbr.update(baseColorTexture={'index':texture_index},baseColorFactor=[1,1,1,1],metallicFactor=0,roughnessFactor=1)
  mat['doubleSided']=True
  # Grass uses original cutout alpha. Soft ground decals use straight-alpha blend.
  if 'vertexdeform' in name.lower():mat.update(alphaMode='MASK',alphaCutoff=.3)
  elif record['alphaRange'][0]<250:mat['alphaMode']='BLEND';mat.pop('alphaCutoff',None)
  else:mat['alphaMode']='OPAQUE';mat.pop('alphaCutoff',None)
  mat.setdefault('extensions',{})['KHR_materials_unlit']={}
  patched[name]={'sourceTexture':source,**record,'alphaMode':mat['alphaMode']}
 # Omit original runtime indicator helper, which has no static texture.
 mesh_map={};new_meshes=[]
 for old,mesh in enumerate(g['meshes']):
  original=len(mesh['primitives']);mesh['primitives']=[pr for pr in mesh['primitives'] if pr['material'] not in helper_ids];removed+=original-len(mesh['primitives'])
  if mesh['primitives']:mesh_map[old]=len(new_meshes);new_meshes.append(mesh)
 g['meshes']=new_meshes
 node_map={};new_nodes=[]
 for old,node in enumerate(g['nodes']):
  if 'mesh' in node and node['mesh'] not in mesh_map:continue
  if 'mesh' in node:node['mesh']=mesh_map[node['mesh']]
  node_map[old]=len(new_nodes);new_nodes.append(node)
 for node in new_nodes:
  if 'children' in node:node['children']=[node_map[n] for n in node['children'] if n in node_map]
 for scene in g['scenes']:scene['nodes']=[node_map[n] for n in scene['nodes'] if n in node_map]
 g['nodes']=new_nodes
 js=json.dumps(g,separators=(',',':')).encode();js+=b' '*(-len(js)%4)
 p.write_bytes(b'glTF'+struct.pack('<II',2,28+len(js)+len(blob))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(blob),0x004e4942)+blob)
 chunk['bytes']=p.stat().st_size;chunk['meshes']=len(g['meshes']);chunk['triangles']=sum(g['accessors'][pr['indices']]['count']//3 for mesh in g['meshes'] for pr in mesh['primitives']);chunk['sharedTextures']=len(g['images'])
 # No active untextured material may survive this fix.
 assert all('baseColorTexture' in g['materials'][pr['material']]['pbrMetallicRoughness'] for mesh in g['meshes'] for pr in mesh['primitives'])
idx['totalGlbBytes']=sum(c['bytes'] for c in idx['chunks'])
idx['totalMeshes']=sum(c['meshes'] for c in idx['chunks']);idx['totalTriangles']=sum(c['triangles'] for c in idx['chunks'])
idx['minimapBounds']={'min':[0,0],'max':[14820.525390625,14881.4970703125],'axes':'Original X,Z; image vertical direction is inverted Z.'}
idx['structures']='structures.json'
(OUT/'rift-index.json').write_text(json.dumps(idx,indent=2)+'\n')
report={'patchedMaterials':patched,'excludedHelperMaterial':helper,'excludedHelperPrimitiveCount':removed,'reason':'Original shader Indicator_Faelights is a runtime indicator with no texture; original TintColor is cyan with 0.10000763 alpha, not opaque white.'}
(OUT/'material-compatibility.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))

import json,struct,sys,io,copy,math,hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/rift');OUT.mkdir(exist_ok=True)
IDENT=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]
def mul(a,b):return [sum(a[k*4+r]*b[c*4+k] for k in range(4)) for c in range(4) for r in range(4)]
def mat(n):
 if 'matrix' in n:return n['matrix']
 q=n.get('rotation',[0,0,0,1]);x,y,z,w=q;s=n.get('scale',[1,1,1]);t=n.get('translation',[0,0,0])
 a=[1-2*y*y-2*z*z,2*x*y+2*w*z,2*x*z-2*w*y,0,2*x*y-2*w*z,1-2*x*x-2*z*z,2*y*z+2*w*x,0,2*x*z+2*w*y,2*y*z-2*w*x,1-2*x*x-2*y*y,0,*t,1]
 for c in range(3):
  for r in range(3):a[c*4+r]*=s[c]
 return a
def point(m,p):return [sum(m[k*4+r]*p[k] for k in range(3))+m[12+r] for r in range(3)]
def bounds(g,mesh,m):
 pts=[]
 for pr in mesh['primitives']:
  a=g['accessors'][pr['attributes']['POSITION']];mn=a['min'];mx=a['max']
  pts.extend(point(m,[mx[0] if j&1 else mn[0],mx[1] if j&2 else mn[1],mx[2] if j&4 else mn[2]]) for j in range(8))
 return {'min':[min(p[i] for p in pts) for i in range(3)],'max':[max(p[i] for p in pts) for i in range(3)]}
def union(bs):return {'min':[min(b['min'][i] for b in bs) for i in range(3)],'max':[max(b['max'][i] for b in bs) for i in range(3)]}
records=[];total_nodes=0;total_triangles=0
for source in ['srx']:
 raw=(ROOT/f'rift-{source}.glb').read_bytes();jslen=struct.unpack_from('<I',raw,12)[0];g=json.loads(raw[20:20+jslen]);blob=memoryview(raw)[28+jslen:]
 world={}
 def walk(i,parent):
  n=g['nodes'][i];world[i]=mul(parent,mat(n))
  for c in n.get('children',[]):walk(c,world[i])
 for i in g['scenes'][g.get('scene',0)]['nodes']:walk(i,IDENT)
 selected={}
 for i,n in enumerate(g['nodes']):
  if 'mesh' not in n:continue
  mesh=g['meshes'][n['mesh']];vis=mesh.get('extras',{}).get('VisibilityFlags',255)
  if vis!=0 and not vis&1:continue
  if n['mesh'] in selected:continue
  b=bounds(g,mesh,world[i]);selected[n['mesh']]={'node':i,'mesh':n['mesh'],'matrix':world[i],'bounds':b}
 groups={}
 for item in selected.values():
  b=item['bounds'];cx=(b['min'][0]+b['max'][0])/2;cz=(b['min'][2]+b['max'][2])/2
  key=(min(3,max(0,int(cx/3750))),min(3,max(0,int(cz/3750))))
  groups.setdefault(key,[]).append(item)
 pngcache={}
 def image_bytes(i):
  if i not in pngcache:
   img=g['images'][i];v=g['bufferViews'][img['bufferView']];data=bytes(blob[v.get('byteOffset',0):v.get('byteOffset',0)+v['byteLength']]);im=Image.open(io.BytesIO(data));
   if max(im.size)>1024:
    im.thumbnail((1024,1024),Image.Resampling.LANCZOS);buf=io.BytesIO();im.save(buf,format='PNG',optimize=True);data=buf.getvalue()
   pngcache[i]=data
  return pngcache[i]
 for cell,items in sorted(groups.items()):
  out={'asset':{'version':'2.0','generator':'LeagueToolkit + original Rift browser pack'},'scene':0,'scenes':[{'nodes':[]}],'nodes':[],'meshes':[],'materials':[],'textures':[],'images':[],'samplers':g.get('samplers',[]),'accessors':[],'bufferViews':[],'buffers':[{'byteLength':0}],'extensionsUsed':['KHR_materials_unlit']};chunks=[];size=0;maps={k:{} for k in ['accessors','bufferViews','images','textures','materials']};mat_dedup={}
  def append_view(data,template=None):
   nonlocal_dummy=None
   global_unused=None
   offset=sum(len(c) for c in chunks);pad=(-offset)%4
   if pad:chunks.append(b'\x00'*pad);offset+=pad
   v=copy.deepcopy(template or {});v.update(buffer=0,byteOffset=offset,byteLength=len(data));idx=len(out['bufferViews']);out['bufferViews'].append(v);chunks.append(data);return idx
  def view(i):
   if i not in maps['bufferViews']:
    v=g['bufferViews'][i];st=v.get('byteOffset',0);maps['bufferViews'][i]=append_view(bytes(blob[st:st+v['byteLength']]),v)
   return maps['bufferViews'][i]
  def accessor(i):
   if i not in maps['accessors']:
    a=copy.deepcopy(g['accessors'][i]);a['bufferView']=view(a['bufferView']);maps['accessors'][i]=len(out['accessors']);out['accessors'].append(a)
   return maps['accessors'][i]
  def image(i):
   if i not in maps['images']:
    a=copy.deepcopy(g['images'][i]);data=image_bytes(i);name=hashlib.sha256(data).hexdigest()[:16]+'.png';td=OUT/'textures';td.mkdir(exist_ok=True);tp=td/name
    if not tp.exists():tp.write_bytes(data)
    a.pop('bufferView',None);a['uri']='textures/'+name;a['mimeType']='image/png';maps['images'][i]=len(out['images']);out['images'].append(a)
   return maps['images'][i]
  def texture(i):
   if i not in maps['textures']:
    a=copy.deepcopy(g['textures'][i]);a['source']=image(a['source']);maps['textures'][i]=len(out['textures']);out['textures'].append(a)
   return maps['textures'][i]
  def material(i):
   if i not in maps['materials']:
    a=copy.deepcopy(g['materials'][i]);a.setdefault('extensions',{})['KHR_materials_unlit']={};a.setdefault('pbrMetallicRoughness',{}).update(metallicFactor=0,roughnessFactor=1)
    def remap(o):
     if isinstance(o,dict):
      for k,v in o.items():
       if k.endswith('Texture') and isinstance(v,dict) and 'index' in v:v['index']=texture(v['index'])
       else:remap(v)
     elif isinstance(o,list):
      for v in o:remap(v)
    remap(a);sig=json.dumps(a,sort_keys=True);idx=mat_dedup.get(sig)
    if idx is None:idx=len(out['materials']);out['materials'].append(a);mat_dedup[sig]=idx
    maps['materials'][i]=idx
   return maps['materials'][i]
  triangles=0
  for item in items:
   mesh=copy.deepcopy(g['meshes'][item['mesh']]);mesh.pop('extras',None)
   for p in mesh['primitives']:
    triangles+=g['accessors'][p['indices']]['count']//3;p['indices']=accessor(p['indices']);p['attributes']={k:accessor(v) for k,v in p['attributes'].items()};p['material']=material(p['material'])
   ni=len(out['nodes']);out['nodes'].append({'name':mesh.get('name','Rift'),'mesh':len(out['meshes']),'matrix':item['matrix']});out['meshes'].append(mesh);out['scenes'][0]['nodes'].append(ni)
  binary=b''.join(chunks);binary+=b'\x00'*(-len(binary)%4);out['buffers'][0]['byteLength']=len(binary);js=json.dumps(out,separators=(',',':')).encode();js+=b' '*(-len(js)%4)
  result=b'glTF'+struct.pack('<II',2,28+len(js)+len(binary))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(binary),0x004e4942)+binary
  name=f'rift-chunk-{len(records):02}.glb';assert len(result)<25*1024*1024,(name,len(result));(OUT/name).write_bytes(result)
  rec={'file':name,'scene':0,'sourceGeometry':source,'grid':cell,'bounds':union([i['bounds'] for i in items]),'bytes':len(result),'meshes':len(items),'triangles':triangles,'sharedTextures':len(out['images'])};records.append(rec);total_nodes+=len(items);total_triangles+=triangles
  print(name,source,len(result),len(items),flush=True)
index={'version':1,'title':"Summoner's Rift",'chunks':records,'scale':.01,'origin':[7500,0,7500],'transformFormula':'world = (original - origin) * scale','navigation':'navigation.json','minimap':'minimap.png','bounds':union([r['bounds'] for r in records]),'visibilityLayer':1,'materials':'Original diffuse PNGs shared in textures/, UVs, vertex colors and alpha; KHR_materials_unlit preserves baked lighting. Texture maximum dimension1024.','sourceGeometry':'data/maps/mapgeometry/map11/base_srx.mapgeo','meshCount':total_nodes,'triangles':total_triangles,'totalGlbBytes':sum(r['bytes'] for r in records)}
(OUT/'rift-index.json').write_text(json.dumps(index,indent=2)+'\n');print(json.dumps({k:index[k] for k in ['meshCount','triangles','totalGlbBytes','bounds']}))

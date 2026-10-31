import json,struct,sys,math,io,time
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/rift');idx=json.loads((OUT/'rift-index.json').read_text());S=512;XMAX=14820.525390625;ZMAX=14881.4970703125
colors=bytearray([12,24,27])*(S*S);depth=[-1e20]*(S*S);textures={};skipped=set();linear=[(i/255/12.92 if i/255<=.04045 else ((i/255+.055)/1.055)**2.4) for i in range(256)]
def srgb(v):return max(0,min(255,round(255*(12.92*v if v<=.0031308 else 1.055*v**(1/2.4)-.055))))
def tex_load(uri):
 if uri not in textures:
  im=Image.open(OUT/uri).convert('RGBA');im.thumbnail((512,512),Image.Resampling.LANCZOS);textures[uri]=(im.width,im.height,im.tobytes())
 return textures[uri]
for chunk in idx['chunks']:
 raw=(OUT/chunk['file']).read_bytes();jl=struct.unpack_from('<I',raw,12)[0];g=json.loads(raw[20:20+jl]);blob=memoryview(raw)[28+jl:];cache={}
 def acc(ai):
  if ai not in cache:
   a=g['accessors'][ai];v=g['bufferViews'][a['bufferView']];comp={5126:('f',4,1),5123:('H',2,65535),5121:('B',1,255),5125:('I',4,1)}[a['componentType']];count={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']];fmt='<'+str(count)+comp[0];start=v.get('byteOffset',0)+a.get('byteOffset',0);stride=v.get('byteStride',count*comp[1]);vs=[struct.unpack_from(fmt,blob,start+i*stride) for i in range(a['count'])]
   if a.get('normalized'):vs=[tuple(t/comp[2] for t in row) for row in vs]
   cache[ai]=vs
  return cache[ai]
 for node in g['nodes']:
  m=node['matrix']
  def tr(v):
   xyz=[sum(m[k*4+r]*v[k] for k in range(3))+m[12+r] for r in range(3)];return [xyz[0]/XMAX*S,(1-xyz[2]/ZMAX)*S,xyz[1]]
  for pr in g['meshes'][node['mesh']]['primitives']:
   mat=g['materials'][pr['material']];pbr=mat.get('pbrMetallicRoughness',{});factor=pbr.get('baseColorFactor',[1,1,1,1]);ti=pbr.get('baseColorTexture');tw=th=1;pixels=b'\xff\xff\xff\xff'
   if not ti:skipped.add(mat.get('name'));continue
   if ti:
    tx=g['textures'][ti['index']];tw,th,pixels=tex_load(g['images'][tx['source']]['uri'])
   pos=[tr(v) for v in acc(pr['attributes']['POSITION'])];uv=acc(pr['attributes']['TEXCOORD_0']) if 'TEXCOORD_0' in pr['attributes'] else [(0,0)]*len(pos);vc=acc(pr['attributes']['COLOR_0']) if 'COLOR_0' in pr['attributes'] else [(1,1,1,1)]*len(pos);inds=acc(pr['indices']);cutoff=mat.get('alphaCutoff',.3) if mat.get('alphaMode')=='MASK' else .05
   for j in range(0,len(inds),3):
    ai,bi,ci=inds[j][0],inds[j+1][0],inds[j+2][0];a,b,c=pos[ai],pos[bi],pos[ci];den=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1])
    if abs(den)<.0001:continue
    x0=max(0,math.ceil(min(a[0],b[0],c[0])-.5));x1=min(S-1,math.floor(max(a[0],b[0],c[0])-.5));y0=max(0,math.ceil(min(a[1],b[1],c[1])-.5));y1=min(S-1,math.floor(max(a[1],b[1],c[1])-.5))
    for py in range(y0,y1+1):
     y=py+.5
     for px in range(x0,x1+1):
      x=px+.5;u=((b[1]-c[1])*(x-c[0])+(c[0]-b[0])*(y-c[1]))/den;v=((c[1]-a[1])*(x-c[0])+(a[0]-c[0])*(y-c[1]))/den;q=1-u-v
      if min(u,v,q)<-.00001:continue
      he=u*a[2]+v*b[2]+q*c[2];i=py*S+px
      if he<=depth[i]:continue
      tu=(u*uv[ai][0]+v*uv[bi][0]+q*uv[ci][0])%1;tv=(u*uv[ai][1]+v*uv[bi][1]+q*uv[ci][1])%1;off=(min(th-1,int(tv*th))*tw+min(tw-1,int(tu*tw)))*4
      alpha=pixels[off+3]/255
      if alpha<cutoff:continue
      depth[i]=he
      for chan in range(3):
       color=max(0,u*vc[ai][chan]+v*vc[bi][chan]+q*vc[ci][chan]);colors[i*3+chan]=srgb(linear[pixels[off+chan]]*color*factor[chan])
 print(chunk['file'],flush=True)
image=Image.frombytes('RGB',(S,S),bytes(colors));image.save(OUT/'minimap.png',optimize=True);print('Rendered',OUT/'minimap.png','untextured materials skipped',sorted(skipped),flush=True)

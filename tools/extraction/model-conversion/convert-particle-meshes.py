import json,struct,math,sys,os,subprocess,shutil
from pathlib import Path
R=Path(__file__).resolve().parent
OUT=R.parent.parent/'outputs/arcane-survivors/dist/assets/vfx-original'
m=json.loads((OUT/'manifest.json').read_text())
def vecnorm(v):
 l=math.sqrt(sum(x*x for x in v));return [x/l for x in v] if l>1e-9 else [0.,1.,0.]
def glb(dest,pos,uv,colors):
 ns=[]
 for i in range(0,len(pos),3):
  a,b,c=pos[i:i+3];u=[b[j]-a[j] for j in range(3)];v=[c[j]-a[j] for j in range(3)];n=vecnorm([u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]]);ns.extend([n,n,n])
 binary=b'';views=[];acc=[]
 for data,typ,component in [(pos,'VEC3',3),(ns,'VEC3',3),(uv,'VEC2',2),(colors,'VEC4',4)]:
  offset=len(binary);binary+=struct.pack('<'+'f'*(len(data)*component),*(x for row in data for x in row));views.append({'buffer':0,'byteOffset':offset,'byteLength':len(binary)-offset,'target':34962});a={'bufferView':len(views)-1,'componentType':5126,'count':len(data),'type':typ}
  if len(acc)==0:a.update(min=[min(v[j] for v in pos) for j in range(3)],max=[max(v[j] for v in pos) for j in range(3)])
  acc.append(a)
 obj={'asset':{'version':'2.0','generator':'Original League SCB decoded from LeagueToolkit StaticMesh binary layout'},'scene':0,'scenes':[{'nodes':[0]}],'nodes':[{'mesh':0}],'meshes':[{'primitives':[{'attributes':{'POSITION':0,'NORMAL':1,'TEXCOORD_0':2,'COLOR_0':3},'mode':4}]}],'buffers':[{'byteLength':len(binary)}],'bufferViews':views,'accessors':acc}
 js=json.dumps(obj,separators=(',',':')).encode();js+=b' '*((-len(js))%4);binary+=b'\0'*((-len(binary))%4);dest.write_bytes(struct.pack('<III',0x46546c67,2,12+8+len(js)+8+len(binary))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(binary),0x004e4942)+binary)
def scb(path,dest):
 b=path.read_bytes();off=0
 def read(fmt):
  nonlocal off
  val=struct.unpack_from('<'+fmt,b,off);off+=struct.calcsize('<'+fmt);return val
 assert b[:8]==b'r3d2Mesh';off=8;major,minor=read('HH');name=b[off:off+128].split(b'\0')[0];off+=128;nv,nf,flags=read('III');bbox=read('6f');hasvc=read('I')[0] if major>=3 and minor>=2 else False;vertices=[read('3f') for _ in range(nv)]
 vc=[]
 if hasvc:
  for _ in range(nv):
   bb,gg,rr,aa=read('4B');vc.append([rr/255,gg/255,bb/255,aa/255])
 center=read('3f');pos=[];uv=[];colors=[]
 for _ in range(nf):
  ids=read('3I');off+=64;u=read('6f')
  for j in range(3):pos.append(vertices[ids[j]]);uv.append([u[j],u[3+j]]);colors.append(vc[ids[j]] if hasvc else [1.,1.,1.,1.])
 if flags&1:
  for i in range(3*nf):
   rr,gg,bb=read('3B');colors[i]=[rr/255,gg/255,bb/255,1.]
 assert off<=len(b),(off,len(b))
 glb(dest,pos,uv,colors);return {'vertices':len(pos),'triangles':nf,'originalVersion':[major,minor],'bounds':{'min':[min(v[j] for v in pos) for j in range(3)],'max':[max(v[j] for v in pos) for j in range(3)]},'sourceName':name.decode(errors='replace'),'hasVertexColors':bool(hasvc or flags&1),'note':'Original positions/UVs/colors and triangle geometry, generated flat normals. Use the emitter texture/material and scale. No coordinate recentering.'}
results=[];errors=[]
for source,info in m['meshes'].items():
 if info.get('format')!='scb':continue
 p=OUT/info['file'];dest=p.with_suffix('.glb')
 try:
  meta=scb(p,dest);info.update(glb=dest.relative_to(OUT).as_posix(),runtimeSupported=True,conversion=meta);results.append(dest.name)
 except Exception as e:errors.append([source,str(e)])
# Provide normalized renderer flags absent from the first export.
for n,abilities in m['champions'].items():
 for a in abilities.values():
  for s in a['systems']:
   for e in s['emitters']:
    r=e['raw'];e['uniformScale']=bool(r.get('isUniformScale',False));e['bindWeight']=r.get('bindWeight',{});e['spawnShape']=r.get('SpawnShape',{});e['atlas']['randomStartFrame']=bool(r.get('isRandomStartFrame',False));e['meshAssets']=[]
    def collect(v):
     if isinstance(v,str) and v.lower() in m['meshes']:e['meshAssets'].append({'source':v.lower(),**m['meshes'][v.lower()]})
     elif isinstance(v,dict):
      for x in v.values():collect(x)
     elif isinstance(v,list):
      for x in v:collect(x)
    collect(e['primitiveDefinition'])
m['units']='Positions, velocities and sprite/ribbon dimensions use League client units; multiply by model/world scale. Mesh birthScale is dimensionless and multiplies the original mesh. Rotations use degrees; time uses seconds.'
m['rendererNotes'].append('uniformScale means the original x scale applies to all axes. Do not interpret y=1/z=0 on a uniform-scale sprite as a tiny or collapsed image. SCB meshes now have glb entries with original geometry/UVs; load #Mesh0/Primitive0 and assign the emitter material.')
(OUT/'manifest.json').write_text(json.dumps(m,separators=(',',':'))+'\n');print(json.dumps({'convertedSCB':len(results),'errors':errors},indent=2))

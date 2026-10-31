import os,json,gzip,struct,copy,subprocess,shutil,hashlib
from pathlib import Path
P=Path(__file__).resolve().parent;R=P.parent;A=R.parent.parent/'outputs/arcane-survivors/dist/assets';os.environ['DOTNET_ROOT']=str(R/'dotnet')
base=R/'extracted/assets/characters/vi/skins/base';selection=['vi_spell1_idleintro','vi_spell1_idle','vi_spell1_run'];anmdir=P/'selected-animations';anmdir.mkdir(exist_ok=True)
for name in selection:shutil.copyfile(base/'animations'/(name+'.anm'),anmdir/(name+'.anm'))
source=A/'models/Vi.glb.gz';oldbytes=gzip.decompress(source.read_bytes())
def readglb(b):
 jlen=struct.unpack_from('<I',b,12)[0];j=json.loads(b[20:20+jlen]);off=20+jlen;blen=struct.unpack_from('<I',b,off)[0];return j,bytearray(b[off+8:off+8+blen])
old,oldbin=readglb(oldbytes);before=copy.deepcopy(old);oldanim=copy.deepcopy(old['animations'])
temp=P/'charge-clips-source.glb'
args=[str(R/'lol2gltf.exe'),'skn2gltf','--skn',str(base/'vi_base.skn'),'--skl',str(base/'vi_base.skl'),'-g',str(temp),'-a',str(anmdir)]
subprocess.run(args,check=True,capture_output=True)
new,newbin=readglb(temp.read_bytes());mapping={};byname={}
for i,n in enumerate(old['nodes']):byname.setdefault(n.get('name'),[]).append(i)
for i,n in enumerate(new['nodes']):
 if n.get('name') not in byname or len(byname[n.get('name')])!=1:raise ValueError('Ambiguous node '+str(n.get('name')))
 mapping[i]=byname[n.get('name')][0]
 for k in ['rotation','scale','translation','matrix']:
  if n.get(k)!=old['nodes'][mapping[i]].get(k):raise ValueError('Bind pose mismatch '+str(n.get('name'))+' '+k)
accessors={};views={}
def append_view(i):
 if i in views:return views[i]
 v=copy.deepcopy(new['bufferViews'][i]);assert v.get('buffer',0)==0
 while len(oldbin)%4:oldbin.append(0)
 offset=v.get('byteOffset',0);payload=newbin[offset:offset+v['byteLength']];v['byteOffset']=len(oldbin);oldbin.extend(payload);v['buffer']=0
 views[i]=len(old.setdefault('bufferViews',[]));old['bufferViews'].append(v);return views[i]
def append_accessor(i):
 if i in accessors:return accessors[i]
 a=copy.deepcopy(new['accessors'][i]);assert 'sparse' not in a
 if 'bufferView' in a:a['bufferView']=append_view(a['bufferView'])
 accessors[i]=len(old.setdefault('accessors',[]));old['accessors'].append(a);return accessors[i]
for name in selection:
 animation=copy.deepcopy(next(a for a in new['animations'] if a['name']==name))
 for s in animation['samplers']:
  s['input']=append_accessor(s['input']);s['output']=append_accessor(s['output'])
 for ch in animation['channels']:ch['target']['node']=mapping[ch['target']['node']]
 old['animations'].append(animation)
old['buffers'][0]['byteLength']=len(oldbin)
def writeglb(j,b):
 jb=json.dumps(j,separators=(',',':')).encode();jb+=b' '*((-len(jb))%4);b=bytes(b)+b'\0'*((-len(b))%4)
 return struct.pack('<4sII',b'glTF',2,12+8+len(jb)+8+len(b))+struct.pack('<II',len(jb),0x4e4f534a)+jb+struct.pack('<II',len(b),0x004e4942)+b
payload=writeglb(old,oldbin);out=P/'models';out.mkdir(exist_ok=True);dest=out/'Vi.glb.gz';dest.write_bytes(gzip.compress(payload,9,mtime=0))
animations=[]
for i,a in enumerate(old['animations']):animations.append({'index':i,'name':a['name'],'duration':max(old['accessors'][s['input']].get('max',[0])[0] for s in a['samplers'])})
checks={'source':str(source),'destination':'assets/models/Vi.glb.gz','originalGzipBytes':source.stat().st_size,'gzipBytes':dest.stat().st_size,'gzipDeltaBytes':dest.stat().st_size-source.stat().st_size,'originalClipCount':len(oldanim),'clipCount':len(old['animations']),'originalSevenClipsUnchanged':old['animations'][:7]==oldanim,'originalBinaryPrefixUnchanged':oldbin[:len(readglb(oldbytes)[1])]==readglb(oldbytes)[1],'geometryMaterialsSkinNodesUnchanged':all(old.get(k)==before.get(k) for k in ['meshes','materials','skins','nodes','scenes','textures','images']),'embeddedTextureCountBefore':len(before.get('images',[])),'embeddedTextureCountAfter':len(old.get('images',[])),'sourceSha256':hashlib.sha256(source.read_bytes()).hexdigest(),'sha256':hashlib.sha256(dest.read_bytes()).hexdigest(),'animations':animations,'chargeClipMapping':{'chargeStart':7,'chargeIdle':8,'chargeMove':9,'release':3,'idle':1,'run':2}}
assert all(checks[k] for k in ['originalSevenClipsUnchanged','originalBinaryPrefixUnchanged','geometryMaterialsSkinNodesUnchanged'])
(P/'vi-model-validation.json').write_text(json.dumps(checks,indent=2));print(json.dumps(checks,indent=2))

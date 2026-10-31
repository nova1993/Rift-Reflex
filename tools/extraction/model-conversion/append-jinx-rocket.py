import json,struct,copy,subprocess,os,shutil,hashlib
from pathlib import Path
R=Path(__file__).resolve().parent;os.environ['DOTNET_ROOT']=str(R/'dotnet')
O=R.parent.parent/'outputs/arcane-survivors/dist/assets/models';path=O/'Jinx.glb';base=R/'extracted/assets/characters/jinx/skins/base'
names=['jinx_rlauncher_attack1','jinx_rlauncher_idle1','jinx_rlauncher_run']
def read(p):
 b=p.read_bytes();jlen=struct.unpack_from('<I',b,12)[0];j=json.loads(b[20:20+jlen]);o=20+jlen;bl=struct.unpack_from('<I',b,o)[0];return j,b[o+8:o+8+bl]
def write(p,j,b):
 j['buffers'][0]['byteLength']=len(b);js=json.dumps(j,separators=(',',':')).encode();js+=b' '*((-len(js))%4);b+=b'\0'*((-len(b))%4);p.write_bytes(struct.pack('<III',0x46546c67,2,28+len(js)+len(b))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(b),0x004e4942)+b)
j,binary=read(path);before=copy.deepcopy(j);before_bytes=binary;backup=R/'particle-data/Jinx-before-rocket.glb'
if not backup.exists():shutil.copyfile(path,backup)
if any(a.get('name') in names for a in j['animations']):raise SystemExit('Already appended; no changes')
ad=R/'particle-data/jinx-rocket-clips';ad.mkdir(parents=True,exist_ok=True)
for n in names:shutil.copyfile(base/'animations'/(n+'.anm'),ad/(n+'.anm'))
donor=R/'particle-data/Jinx-rocket-donor.glb';subprocess.run([str(R/'lol2gltf.exe'),'skn2gltf','--skn',str(base/'jinx.skn'),'--skl',str(base/'jinx.skl'),'-g',str(donor),'-a',str(ad)],check=True,capture_output=True)
d,db=read(donor);nodes={n.get('name'):i for i,n in enumerate(j['nodes'])};assert len(nodes)==len(j['nodes'])
amap={};vmap={}
def accessor(i):
 global binary
 if i in amap:return amap[i]
 ac=copy.deepcopy(d['accessors'][i]);assert 'sparse' not in ac
 vi=ac['bufferView']
 if vi not in vmap:
  view=copy.deepcopy(d['bufferViews'][vi]);start=view.get('byteOffset',0);length=view['byteLength'];binary+=b'\0'*((-len(binary))%4);view['byteOffset']=len(binary);view['buffer']=0;binary+=db[start:start+length];vmap[vi]=len(j['bufferViews']);j['bufferViews'].append(view)
 ac['bufferView']=vmap[vi];amap[i]=len(j['accessors']);j['accessors'].append(ac);return amap[i]
by={a['name']:a for a in d['animations']};report=[]
for name in names:
 a=copy.deepcopy(by[name])
 for s in a['samplers']:s['input']=accessor(s['input']);s['output']=accessor(s['output'])
 for c in a['channels']:
  old=c['target']['node'];nn=d['nodes'][old].get('name');assert nn in nodes;c['target']['node']=nodes[nn]
 duration=max(j['accessors'][s['input']]['max'][0] for s in a['samplers']);report.append({'index':len(j['animations']),'name':name,'duration':duration});j['animations'].append(a)
for key in ['meshes','nodes','skins','materials','images','textures','samplers','scenes']:
 assert j.get(key)==before.get(key),key
assert j['animations'][:6]==before['animations'] and binary[:len(before_bytes)]==before_bytes
write(path,j,binary);check,cb=read(path);assert check['animations'][:6]==before['animations'] and cb[:len(before_bytes)]==before_bytes
index=json.loads((O/'model-index.json').read_text());index['Jinx']['animations'].extend(report);index['Jinx']['bytes']=path.stat().st_size;index['Jinx'].setdefault('animationRoles',{}).update({'rocketAttack':6,'rocketIdle':7,'rocketRun':8});(O/'model-index.json').write_text(json.dumps(index,indent=2)+'\n')
proof={'addedAnimations':report,'preservedAnimationIndices':[0,1,2,3,4,5],'preservedRigMeshMaterialsAndTextures':True,'preservedOriginalBinaryBytes':len(before_bytes),'oldBinarySha256':hashlib.sha256(before_bytes).hexdigest(),'newBytes':path.stat().st_size,'sourceWad':'Game/DATA/FINAL/Champions/Jinx.wad.client'}
(O/'jinx-rocket-animation-update.json').write_text(json.dumps(proof,indent=2)+'\n');print(json.dumps(proof,indent=2))

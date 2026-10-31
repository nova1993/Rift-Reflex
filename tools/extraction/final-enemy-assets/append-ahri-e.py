import json,struct,gzip,copy,hashlib
from pathlib import Path
X=Path(__file__).resolve().parent;D=X/'deliverables/models-expanded';D.mkdir(exist_ok=True)
current=X.parents[1]/'outputs/arcane-survivors/dist/assets/models/Ahri.glb.gz'
capture=X/'source/Ahri-before-E.glb.gz'
if not capture.exists():capture.write_bytes(current.read_bytes())
def read(p):
 b=p.read_bytes();b=gzip.decompress(b) if p.suffix=='.gz' else b;n=struct.unpack_from('<I',b,12)[0];return json.loads(b[20:20+n]),b[28+n:]
g,oldblob=read(capture);ng,newblob=read(X/'model-build-expanded/models/Ahri.glb');blob=bytearray(oldblob);before=copy.deepcopy(g);names={n.get('name'):i for i,n in enumerate(g['nodes'])};nodeMap={i:names[n.get('name')] for i,n in enumerate(ng['nodes']) if n.get('name') in names};viewMap={};accessorMap={}
def accessor(i):
 if i in accessorMap:return accessorMap[i]
 a=copy.deepcopy(ng['accessors'][i]);assert 'sparse' not in a
 vi=a['bufferView']
 if vi not in viewMap:
  v=copy.deepcopy(ng['bufferViews'][vi]);start=v.get('byteOffset',0);length=v['byteLength'];blob.extend(b'\0'*((-len(blob))%4));v['byteOffset']=len(blob);v['buffer']=0;blob.extend(newblob[start:start+length]);viewMap[vi]=len(g['bufferViews']);g['bufferViews'].append(v)
 a['bufferView']=viewMap[vi];accessorMap[i]=len(g['accessors']);g['accessors'].append(a);return accessorMap[i]
mapping=[]
for anim in ng['animations']:
 a=copy.deepcopy(anim);assert a['name'].startswith('spell3_')
 for sampler in a['samplers']:
  sampler['input']=accessor(sampler['input']);sampler['output']=accessor(sampler['output'])
 for channel in a['channels']:
  n=channel['target']['node'];assert n in nodeMap;channel['target']['node']=nodeMap[n]
 mapping.append({'index':len(g['animations']),'name':a['name'],'duration':max(g['accessors'][s['input']].get('max',[0])[0] for s in a['samplers'])});g['animations'].append(a)
assert g['animations'][:len(before['animations'])]==before['animations']
for k in ['nodes','skins','meshes','materials','images','textures','samplers','scenes']:assert g.get(k)==before.get(k),k
assert bytes(blob[:len(oldblob)])==oldblob
g['buffers'][0]['byteLength']=len(blob);j=json.dumps(g,separators=(',',':')).encode();j+=b' '*((-len(j))%4);blob.extend(b'\0'*((-len(blob))%4));b=b'glTF'+struct.pack('<II',2,28+len(j)+len(blob))+struct.pack('<I4s',len(j),b'JSON')+j+struct.pack('<I4s',len(blob),b'BIN\0')+blob
p=X/'model-build-expanded/Ahri-appended.glb';p.write_bytes(b);gz=D/'Ahri.glb.gz';gz.write_bytes(gzip.compress(b,compresslevel=9,mtime=0));report={'capturedFrom':str(current),'capturedCompressedSha256':hashlib.sha256(capture.read_bytes()).hexdigest(),'preservedAnimationIndices':list(range(len(before['animations']))),'preservedOriginalBinBytes':len(oldblob),'preserved':['nodes','skins','meshes','materials','images','textures','samplers','scenes','original animations','all original buffer bytes'],'appended':mapping,'output':gz.name,'sha256':hashlib.sha256(gz.read_bytes()).hexdigest(),'bytes':len(b),'gzipBytes':gz.stat().st_size,'sourceAnimationGraph':'source/Ahri-animation.json','directionSelection':{'sourceUpdater':'FacingParametricUpdater','inferredThresholdIntervalsDegrees':[['East',0,100],['South',100,210],['West',210,260],['North',260,360]],'note':'Original graph includes East at both0 and360. Condition threshold interpretation and coordinate-to-facing-angle adapter remain to be verified.'}}
(X/'deliverables/Ahri-E-append.json').write_text(json.dumps(report,indent=2));print(json.dumps(report,indent=2))

"""Repartition existing terrain without changing vertices, materials or textures.

Original GLBs remain intact. Delivery cells have independent dependency lists so
off-camera geometry and its textures do not block the first playable scene.
"""
import copy, gzip, hashlib, json, math, struct
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / 'dist'
manifest = json.loads((DIST / 'asset-packs.json').read_text())
IDENT = [1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]

def point(m, p):
    return [sum(m[k*4+r]*p[k] for k in range(3))+m[12+r] for r in range(3)]

def box(g, node):
    points = []
    for primitive in g['meshes'][node['mesh']]['primitives']:
        a = g['accessors'][primitive['attributes']['POSITION']]
        points += [point(node.get('matrix', IDENT), [a['max' if j & (1<<i) else 'min'][i] for i in range(3)]) for j in range(8)]
    return {'min':[min(p[i] for p in points) for i in range(3)], 'max':[max(p[i] for p in points) for i in range(3)]}

def partition(folder, index_name):
    index = json.loads((folder/index_name).read_text())
    result = []; total_triangles = 0
    for chunk in index['chunks']:
        source = folder/chunk['file']; packed = source.with_suffix('.glb.gz')
        raw = source.read_bytes() if source.exists() else gzip.decompress(packed.read_bytes())
        size = struct.unpack_from('<I',raw,12)[0]; g = json.loads(raw[20:20+size]); blob = raw[28+size:]
        groups = {}
        # Some original pit variants are intentionally absent from the active
        # scene. Retain that authored visibility instead of resurrecting them.
        for node_index in g['scenes'][g.get('scene',0)]['nodes']:
            node=g['nodes'][node_index]
            if 'mesh' not in node: continue
            assert not node.get('children') and 'skin' not in node, 'Only static flattened terrain'
            assert 'matrix' in node or not any(k in node for k in ('translation','rotation','scale'))
            b = box(g,node)
            # Large scenery is independent of nearby detailed ground.
            wide = max(b['max'][i]-b['min'][i] for i in [0,2]) > 3500
            key = ('wide',len(groups)) if wide else tuple(math.floor((b['min'][i]+b['max'][i])/2/1800) for i in [0,2])
            groups.setdefault(key,[]).append((node,b))
        for nodes in groups.values():
            out = {k:copy.deepcopy(g[k]) for k in ('asset','extensionsUsed','extensionsRequired','samplers') if k in g}
            out.update(scene=0,scenes=[{'nodes':[]}],nodes=[],meshes=[],materials=[],textures=[],images=[],accessors=[],bufferViews=[],buffers=[{'byteLength':0}])
            data=bytearray(); maps={k:{} for k in ['bufferViews','accessors','materials','textures','images']}
            def remap(kind,i):
                if i in maps[kind]: return maps[kind][i]
                a=copy.deepcopy(g[kind][i]); n=len(out[kind]);maps[kind][i]=n;out[kind].append(a)
                if kind=='bufferViews':
                    start=a.get('byteOffset',0); payload=blob[start:start+a['byteLength']]
                    data.extend(b'\0'*(-len(data)%4));a['buffer']=0;a['byteOffset']=len(data);data.extend(payload)
                elif kind=='accessors':
                    assert 'sparse' not in a
                    a['bufferView']=remap('bufferViews',a['bufferView'])
                elif kind=='images':
                    assert 'uri' in a, 'Terrain textures must remain shared'
                elif kind=='textures': a['source']=remap('images',a['source'])
                elif kind=='materials':
                    def visit(v):
                        if isinstance(v,dict):
                            for k,x in v.items():
                                if k.endswith('Texture') and isinstance(x,dict) and 'index' in x:x['index']=remap('textures',x['index'])
                                else:visit(x)
                        elif isinstance(v,list):
                            for x in v:visit(x)
                    visit(a)
                return n
            for node,b in nodes:
                mesh=copy.deepcopy(g['meshes'][node['mesh']]);n=copy.deepcopy(node);n['mesh']=len(out['meshes'])
                for p in mesh['primitives']:
                    total_triangles += g['accessors'][p['indices']]['count']//3
                    p['indices']=remap('accessors',p['indices']);p['attributes']={k:remap('accessors',v) for k,v in p['attributes'].items()}
                    if 'material' in p:p['material']=remap('materials',p['material'])
                out['meshes'].append(mesh);out['scenes'][0]['nodes'].append(len(out['nodes']));out['nodes'].append(n)
            data.extend(b'\0'*(-len(data)%4));out['buffers'][0]['byteLength']=len(data)
            js=json.dumps(out,separators=(',',':')).encode();js+=b' '*(-len(js)%4)
            raw=b'glTF'+struct.pack('<II',2,28+len(js)+len(data))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(data),0x004e4942)+data
            digest=hashlib.sha256(raw).hexdigest();name=f'stream-{digest[:20]}.glb'
            (folder/(name+'.gz')).write_bytes(gzip.compress(raw,compresslevel=9,mtime=0))
            logical=(folder/name).relative_to(DIST).as_posix()
            manifest['files'][logical]={'file':logical+'.gz','bytes':len(raw),'type':'model/gltf-binary','sha256':digest}
            result.append({'file':name,'bounds':{'min':[min(b['min'][i] for _,b in nodes) for i in range(3)],'max':[max(b['max'][i] for _,b in nodes) for i in range(3)]},'meshes':len(nodes)})
    (folder/'stream-index.json').write_text(json.dumps({'chunks':result,'triangles':total_triangles},separators=(',',':'))+'\n')
    print(json.dumps({'arena':folder.name,'cells':len(result),'meshes':sum(r['meshes'] for r in result),'triangles':total_triangles}))

partition(DIST/'assets/rift','rift-index.json')
partition(DIST/'assets/maps/howling-abyss','map-index.json')
(DIST/'asset-packs.json').write_text(json.dumps(manifest,separators=(',',':')))

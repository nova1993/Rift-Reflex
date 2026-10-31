import json,struct,collections
from pathlib import Path
p=Path(__file__).resolve().parent/'rift-base.glb';b=p.read_bytes();g=json.loads(b[20:20+struct.unpack_from('<I',b,12)[0]])
print(json.dumps({'bytes':len(b),'counts':{k:len(g.get(k,[])) for k in ['meshes','nodes','materials','images','accessors','bufferViews']},'root':g['scenes'],'firstNodes':g['nodes'][:10],'firstMesh':g['meshes'][0],'materials':g['materials'][:2]},indent=2)[:6500])
(p.parent/'rift-structure.json').write_text(json.dumps(g))

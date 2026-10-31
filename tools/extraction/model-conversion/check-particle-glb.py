import json,struct
from pathlib import Path
O=Path('outputs/arcane-survivors/dist/assets/vfx-original')
for p in O.glob('meshes/*device*glb'):
 b=p.read_bytes();g=json.loads(b[20:20+struct.unpack_from('<I',b,12)[0]]);print(p.name,'nodes0',g['nodes'][:1],'roots',g['scenes'][g.get('scene',0)]['nodes'])

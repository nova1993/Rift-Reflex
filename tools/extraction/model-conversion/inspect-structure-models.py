import sys,os,json,struct,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['DOTNET_ROOT']=str(ROOT/'sdk10')
base=ROOT/'structures-data/assets/characters'
for name,mesh in [('nexus','nexus'),('inhibitor','inhibitor'),('turret','turret_base'),('sruap_turret_order5','sruap_turret_order5'),('sruap_turret_chaos5','sruap_turret_chaos5')]:
 b=base/name/'skins/base';out=ROOT/f'structure-{name}-raw.glb'
 subprocess.run([str(ROOT/'sdk10/dotnet.exe'),str(ROOT/'lol2gltf-updated/lol2gltf.dll'),'skn2gltf','--skn',str(b/(mesh+'.skn')),'--skl',str(b/(mesh+'.skl')),'-g',str(out)],check=False,stdout=subprocess.DEVNULL)
 data=out.read_bytes();g=json.loads(data[20:20+struct.unpack_from('<I',data,12)[0]])
 print(name,'materials',[m['name'] for m in g.get('materials',[])],'animations',list((b/'animations').glob('*')))

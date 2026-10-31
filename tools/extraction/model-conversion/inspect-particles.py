import sys,json,os
from pathlib import Path
R=Path(__file__).resolve().parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
from cdtb.binfile import BinFile
p=R/'map-conversion/data/maps/mapgeometry/map12/crepe.materials.bin'
try:
 b=BinFile(str(p),btype_version=1600); print('MAP PARSED',len(b.entries))
except Exception as e: print(type(e).__name__,str(e))
for n in ['Jinx','Vi','Ekko','Caitlyn','Jayce','Viktor']:
 o=json.loads((R/'particle-data'/(n+'.json')).read_text()); a=[(k,len(v.get('complexEmitterDefinitionData',[])),len(v.get('simpleEmitterDefinitionData',[]))) for k,v in o.items() if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData'];print(n,'count',len(a),'examples',a[:12]);print('LINK',o.get('__linked'))

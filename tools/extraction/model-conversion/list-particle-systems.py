import sys,json,os
from pathlib import Path
R=Path(__file__).resolve().parent;sys.path.insert(0,str(R/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(R)
for name in ['Jinx','Vi','Ekko','Caitlyn','Jayce','Viktor']:
 o=json.loads((R/'particle-data'/(name+'.json')).read_text()); print(name,'entries',len(o))
 for k,v in o.items():
  if isinstance(v,dict) and v.get('__type')=='VfxSystemDefinitionData':print(k, 'emitters',len(v.get('complexEmitterDefinitionData',[])),len(v.get('simpleEmitterDefinitionData',[])))
 print('Linked',o.get('__linked'))

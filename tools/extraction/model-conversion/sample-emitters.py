import json
from pathlib import Path
R=Path(__file__).resolve().parent
for n,t in [('Jinx','Jinx_Base_W_Mis'),('Vi','Vi_Base_E_Cas'),('Ekko','Ekko_Base_W_Indicator'),('Caitlyn','Caitlyn_Base_E_mis'),('Jayce','Jayce_Base_OrbLightning'),('Viktor','Viktor_Base_E_Beam')]:
 o=json.loads((R/'particle-data'/(n+'-systems.json')).read_text());v=next(v['definition'] for k,v in o.items() if k.rsplit('/',1)[-1]==t);print(n,t,'keys',list(v));es=v.get('complexEmitterDefinitionData',[]);print('count',len(es));print(json.dumps(es[:1],indent=1)[:6200])

import json
from pathlib import Path
R=Path('work/model-conversion/particle-data')
for n,key in [('Jinx','Jinx_Base_R_Booster'),('Jayce','Jayce_Base_OrbLightning')]:
 o=json.loads((R/(n+'-systems.json')).read_text());d=next(v['definition'] for k,v in o.items() if k.endswith('/'+key))
 for e in d['complexEmitterDefinitionData']:
  if any(k in e for k in ['alphaErosionDefinition','paletteDefinition','textureMult']):print(n,e.get('emitterName'),json.dumps({k:v for k,v in e.items() if k in ['texture','textureMult','paletteDefinition','alphaErosionDefinition','birthUvScrollRate','uvScale','uvRotation']},indent=1))

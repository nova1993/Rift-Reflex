import json,collections
from pathlib import Path
R=Path('work/model-conversion');rt=json.loads(Path('outputs/arcane-survivors/dist/assets/vfx-original/runtime-recipes.json').read_text())
spec={'Jinx':{'W':['W_Cas','W_Mis','W_Tar'],'R':['R_Cas','R_Mis','R_Booster','R_Tar']},'Caitlyn':{'Q':['Q_cas','Q_mis','Q_mis2','Q_tar']},'Jayce':{'Q':['OrbLightning','Q_range_xp']}}
for n,ss in spec.items():
 a=json.loads((R/'particle-data'/(n+'-systems.json')).read_text());by={k.rsplit('/',1)[-1].lower():v['definition'] for k,v in a.items()}
 for slot,sufs in ss.items():
  es=[e for s in sufs for e in by[(n+'_base_'+s).lower()].get('complexEmitterDefinitionData',[])];keys=collections.Counter(k for e in es for k in ['paletteDefinition','alphaErosionDefinition','textureMult','particleColorTexture','uvScale','birthUvScrollRate','uvRotation','reflectionDefinition','distortionDefinition','childParticleSetDefinition','modulationFactor'] if k in e);used=sum(len(x) for x in rt['champions'][n][slot].values());print(n,slot,'complete',len(es),'currently selected allphases',used,'shaderfields',dict(keys))

import json
from pathlib import Path
x=json.loads(Path('work/model-conversion/vfx-expansion/deliverables/threat-original-systems.json').read_text())
for k,s in x.items():
 for e in s['definition'].get('complexEmitterDefinitionData',[]):
  if 'childParticleSetDefinition' in e:print(k,e.get('emitterName'),json.dumps(e['childParticleSetDefinition']))

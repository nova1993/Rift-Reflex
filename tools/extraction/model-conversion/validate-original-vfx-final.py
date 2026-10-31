import json,struct,math,sys
from pathlib import Path
R=Path(__file__).resolve().parent;sys.path.insert(0,str(R/'pydeps'))
from PIL import Image,ImageFont
O=R.parent.parent/'outputs/arcane-survivors/dist/assets/vfx-original';m=json.loads((O/'manifest.json').read_text());r=json.loads((O/'runtime-recipes.json').read_text());errors=[];num=0
for c in r['champions'].values():
 for a in c.values():
  for phase,es in a.items():
   assert len(es)<=6
   for e in es:
    num+=1
    for key,n in [('size',3),('scale',3),('color',4),('birthColor',4),('velocity',3),('rotation',3),('offset',3),('atlas',2)]:
     if len(e[key])!=n:errors.append([e['system'],key,e[key]])
    for key in ['texture','mesh']:
     if e[key] and not (O.parent/e[key]).is_file():errors.append(['missing',e[key]])
    for key in ['color','birthColor','size','scale','velocity','rate','life','rotation','binding']:
     if len(e[key+'Times'])!=len(e[key+'Values']):errors.append(['curve',e['system'],key])
for t in m['textures'].values():
 with Image.open(O/t['file']) as im:im.verify()
for p in O.glob('meshes/*.glb'):
 b=p.read_bytes();magic,version,length=struct.unpack_from('<III',b);assert magic==0x46546c67 and version==2 and length==len(b);g=json.loads(b[20:20+struct.unpack_from('<I',b,12)[0]])
 for mesh in g['meshes']:
  for primitive in mesh['primitives']:
   ac=g['accessors'][primitive['attributes']['POSITION']];assert ac['count']>0 and all(math.isfinite(x) for x in ac['min']+ac['max'])
fonts=O.parent/'fonts'
for p in fonts.glob('*.otf'):font=ImageFont.truetype(str(p),24);assert font.getlength('League of Legends')>0
report={'texturesDecodedAndVerified':len(m['textures']),'meshGlbsValidated':len(list(O.glob('meshes/*.glb'))),'runtimeEmittersValidated':num,'phasesAtMost6':True,'fontsOpened':len(list(fonts.glob('*.otf'))),'errors':errors,'bundleBytes':sum(p.stat().st_size for p in O.rglob('*') if p.is_file()),'note':'Asset and schema validation only; in-engine visuals are the owning game task.'}
(O/'validation.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2));assert not errors

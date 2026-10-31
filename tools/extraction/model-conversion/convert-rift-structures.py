import sys,os,json,struct,subprocess,shutil,math
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'));os.environ['CDTB_HASHES_DIR']=str(ROOT);os.environ['DOTNET_ROOT']=str(ROOT/'sdk10')
from cdtb.binfile import BinFile
from PIL import Image
DATA=ROOT/'structures-data';OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/rift/structures');OUT.mkdir(exist_ok=True)
specs=[('nexus',0,'nexus-blue'),('nexus',3,'nexus-red'),('inhibitor',0,'inhibitor-blue'),('inhibitor',3,'inhibitor-red'),('turret',0,'turret-blue'),('turret',3,'turret-red'),('sruap_turret_order5',0,'fountain-blue'),('sruap_magecrystal',0,'fountain-red')]
models={};mapping={}
for char,skin,label in specs:
 binpath=DATA/f'data/characters/{char}/skins/skin{skin}.bin';b=BinFile(str(binpath),btype_version=1600);meta=next(e.to_serializable() for e in b.entries if e.type=='SkinCharacterDataProperties');props=meta['skinMeshProperties'];source=str(props['simpleSkin']).lower();skn=DATA/source;skl=DATA/str(props['skeleton']).lower();tex=DATA/str(props['texture']).lower();subprocess.run([str(ROOT/'tex2dds.exe'),str(tex)],check=True,stdout=subprocess.DEVNULL)
 raw=ROOT/f'structure-{label}-all.glb';args=[str(ROOT/'sdk10/dotnet.exe'),str(ROOT/'lol2gltf-updated/lol2gltf.dll'),'skn2gltf','--skn',str(skn),'--skl',str(skl),'-g',str(raw)];subprocess.run(args,check=False,stdout=subprocess.DEVNULL);rb=raw.read_bytes();g=json.loads(rb[20:20+struct.unpack_from('<I',rb,12)[0]]);mats=[m['name'] for m in g['materials']]
 animdir=ROOT/'selected-structure-animations'/label;animdir.mkdir(exist_ok=True,parents=True);candidates=sorted((skn.parent/'animations').glob('*idle*.anm'));choices=[a for a in candidates if not any(s in a.name for s in ['dead','death','idle2','seq','hold','normal2','normal3'])];chosen=next((a for a in choices if a.stem in ['idle1','nexus_idle','inhibitor_idle1']),choices[0] if choices else None)
 if chosen:shutil.copyfile(chosen,animdir/chosen.name)
 args+=['--materials',*mats,'--textures',*[str(tex.with_suffix('.dds'))]*len(mats)]
 if chosen:args+=['-a',str(animdir)]
 subprocess.run(args,check=False,stdout=subprocess.DEVNULL);rb=raw.read_bytes();jl=struct.unpack_from('<I',rb,12)[0];g=json.loads(rb[20:20+jl]);blob=rb[28+jl:];hidden=set(props.get('initialSubmeshToHide','').lower().split());removed=[]
 for mesh in g['meshes']:
  keep=[]
  for pr in mesh['primitives']:
   if g['materials'][pr['material']]['name'].lower() in hidden:removed.append(g['materials'][pr['material']]['name'])
   else:keep.append(pr)
  mesh['primitives']=keep
 for mat in g['materials']:mat.setdefault('extensions',{})['KHR_materials_unlit']={};mat.setdefault('pbrMetallicRoughness',{}).update(metallicFactor=0,roughnessFactor=1)
 g.setdefault('extensionsUsed',[])
 if 'KHR_materials_unlit' not in g['extensionsUsed']:g['extensionsUsed'].append('KHR_materials_unlit')
 js=json.dumps(g,separators=(',',':')).encode();js+=b' '*(-len(js)%4);blob+=b'\x00'*(-len(blob)%4);result=b'glTF'+struct.pack('<II',2,28+len(js)+len(blob))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(blob),0x004e4942)+blob;p=OUT/(label+'.glb');p.write_bytes(result)
 accs=[g['accessors'][pr['attributes']['POSITION']] for m in g['meshes'] for pr in m['primitives']];bounds={'min':[min(a['min'][i] for a in accs) for i in range(3)],'max':[max(a['max'][i] for a in accs) for i in range(3)]}
 models[label]={'file':'structures/'+label+'.glb','scene':0,'skinScale':props.get('skinScale',1),'sourceSkin':f'Characters/{char}/Skins/Skin{skin}','sourceMesh':source,'sourceTexture':str(props['texture']),'bytes':len(result),'bounds':bounds,'idleAnimation':0 if g.get('animations') else None,'animations':[{'index':i,'name':a.get('name')} for i,a in enumerate(g.get('animations',[]))],'hiddenSubmeshesRemoved':removed};mapping[(char,skin)]=label;print(label,len(result),'alive',len(accs),'hidden',removed,flush=True)
place=json.loads((ROOT/'rift-placeables.json').read_text())['Maps/MapGeometry/Map11/Chunks/SRS_Structures']['items'];instances=[];miss=[]
for key,item in place.items():
 ch=item.get('Character')
 if not ch:continue
 path=ch.get('Skin','');parts=path.lower().split('/');char=parts[1];skin=int(parts[-1].replace('skin',''));label=mapping.get((char,skin))
 if not label:miss.append(path);continue
 matrix=[v for row in item['transform'] for v in row];skinScale=models[label]['skinScale'];original=matrix.copy()
 for i in range(12):original[i]*=skinScale
 world=original.copy()
 for i in range(12):world[i]*=.01
 for i,o in zip([12,13,14],[7500,0,7500]):world[i]=(original[i]-o)*.01
 scales=[math.sqrt(sum(original[c*4+r]**2 for r in range(3)))*.01 for c in range(3)];yaw=math.atan2(original[8],original[0]);instances.append({'id':key,'model':label,'file':models[label]['file'],'scene':0,'team':item.get('Team',{}).get('Team',100),'sourceSkin':path,'sourceCharacterRecord':ch.get('CharacterRecord'),'originalMatrixColumnMajor':original,'worldMatrixColumnMajor':world,'position':world[12:15],'rotationYRadians':yaw,'scale':scales,'idleAnimation':models[label]['idleAnimation']})
manifest={'version':1,'models':models,'instances':instances,'source':'Map11.wad.client / data/maps/mapgeometry/map11/base_srx.materials.bin / Maps/MapGeometry/Map11/Chunks/SRS_Structures','transformNote':'Use worldMatrixColumnMajor directly in world; OR originalMatrixColumnMajor under the Rift root(-75,0,-75),scale0.01. SkinScale is already included in both matrices.','unmappedSkins':sorted(set(miss))};(OUT.parent/'structures.json').write_text(json.dumps(manifest,indent=2)+'\n');print('instances',len(instances),'unmapped',sorted(set(miss)))

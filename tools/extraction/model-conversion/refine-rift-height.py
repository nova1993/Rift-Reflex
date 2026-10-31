import json,struct,math,time
from pathlib import Path
ROOT=Path(__file__).resolve().parent;OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/rift')
nav=json.loads((OUT/'navigation.json').read_text());idx=json.loads((OUT/'rift-index.json').read_text());w,h=nav['width'],nav['height'];cell=nav['cellSize'];ox,oy,oz=nav['origin'];old=nav['heights'];flags=nav['flags'];new=old.copy();err=[float('inf')]*(w*h);hits=0
(ROOT/'rift-original-nav-heights.json').write_text(json.dumps(old))
for chunk in idx['chunks']:
 raw=(OUT/chunk['file']).read_bytes();jl=struct.unpack_from('<I',raw,12)[0];g=json.loads(raw[20:20+jl]);blob=memoryview(raw)[28+jl:]
 for node in g['nodes']:
  m=node['matrix'];mesh=g['meshes'][node['mesh']]
  def tr(v):return [sum(m[k*4+r]*v[k] for k in range(3))+m[12+r] for r in range(3)]
  for pr in mesh['primitives']:
   a=g['accessors'][pr['attributes']['POSITION']];view=g['bufferViews'][a['bufferView']];start=view.get('byteOffset',0)+a.get('byteOffset',0);stride=view.get('byteStride',12);ps=[tr(struct.unpack_from('<3f',blob,start+i*stride)) for i in range(a['count'])]
   ai=g['accessors'][pr['indices']];vi=g['bufferViews'][ai['bufferView']];start=vi.get('byteOffset',0)+ai.get('byteOffset',0);fmt={5123:'H',5125:'I'}[ai['componentType']];inds=struct.unpack_from('<'+str(ai['count'])+fmt,blob,start)
   for j in range(0,len(inds),3):
    av,bv,cv=[ps[inds[j+t]] for t in range(3)]
    if min(av[1],bv[1],cv[1])>265 or max(av[1],bv[1],cv[1])<-151:continue
    den=(bv[2]-cv[2])*(av[0]-cv[0])+(cv[0]-bv[0])*(av[2]-cv[2])
    if abs(den)<1e-7:continue
    x0=max(0,math.ceil((min(av[0],bv[0],cv[0])-ox)/cell-.5));x1=min(w-1,math.floor((max(av[0],bv[0],cv[0])-ox)/cell-.5));z0=max(0,math.ceil((min(av[2],bv[2],cv[2])-oz)/cell-.5));z1=min(h-1,math.floor((max(av[2],bv[2],cv[2])-oz)/cell-.5))
    for iz in range(z0,z1+1):
     z=oz+(iz+.5)*cell
     for ix in range(x0,x1+1):
      i=iz*w+ix
      if flags[i]&2:continue
      x=ox+(ix+.5)*cell;u=((bv[2]-cv[2])*(x-cv[0])+(cv[0]-bv[0])*(z-cv[2]))/den;v=((cv[2]-av[2])*(x-cv[0])+(av[0]-cv[0])*(z-cv[2]))/den
      if u<-.00001 or v<-.00001 or u+v>1.00001:continue
      y=u*av[1]+v*bv[1]+(1-u-v)*cv[1];d=abs(y-old[i])
      if d<err[i] and d<80:new[i]=round(y,3);err[i]=d
 print(chunk['file'],'surface cells',sum(math.isfinite(e) for e in err),flush=True)
nav['heights']=new;nav['heightSource']='Original map triangle intersections at cell centers, nearest original nav height within80 League units; original nav height fallback for cells without a visible floor hit.';nav['heightSampling']='Heights correspond to cell centers. For bilinear interpolation use fractional grid coordinate((originalX-originX)/cellSize-0.5, (originalZ-originZ)/cellSize-0.5).';nav['geometryHeightCellCount']=sum(math.isfinite(e) for e in err)
for spawn in nav['suggestedSpawns'].values():x,z=spawn['grid'];spawn['original'][1]=new[z*w+x]
(OUT/'navigation.json').write_text(json.dumps(nav,separators=(',',':')))
print(json.dumps({'refinedWalkableCells':nav['geometryHeightCellCount'],'walkableCells':sum(not f&2 for f in flags),'spawns':nav['suggestedSpawns']}))

import sys,struct,json,math
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image,ImageDraw
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/rift');OUT.mkdir(exist_ok=True)
p=ROOT/'rift-data/assets/maps/navgrid/map11/aipath_srx_3.aimesh_ngrid';b=p.read_bytes()
major,minor,*vals=struct.unpack_from('<BH7fII',b);assert major==7
mn=vals[:3];mx=vals[3:6];cell=vals[6];w,h=vals[7:];heights=[];flags=[];im=Image.new('RGB',(w,h))
for i in range(w*h):
 off=39+i*48;he=struct.unpack_from('<f',b,off)[0];fl=struct.unpack_from('<H',b,39+w*h*48+i*2)[0];heights.append(round(he,3));flags.append(fl)
 im.putpixel((i%w,h-1-i//w),(28,36,38) if fl&2 else ((51,118,66) if fl&1 else (118,158,168)))
def point(x,z):
 ix=max(0,min(w-1,int((x-mn[0])/cell)));iz=max(0,min(h-1,int((z-mn[2])/cell)));i=iz*w+ix
 return {'original':[mn[0]+(ix+.5)*cell,heights[i],mn[2]+(iz+.5)*cell],'grid':[ix,iz],'flags':flags[i],'walkable':not bool(flags[i]&2)}
spawns={'blueBase':point(1200,1200),'midLane':point(7500,7500),'redBase':point(13600,13600)}
out={'version':1,'sourceAsset':'assets/maps/navgrid/map11/aipath.aimesh_ngrid','sourceFormatVersion':[major,minor],'width':w,'height':h,'origin':mn,'max':mx,'cellSize':cell,'indexFormula':'index = gridZ * width + gridX','coordinateFormula':'gridX=floor((originalX-origin[0])/cellSize); gridZ=floor((originalZ-origin[2])/cellSize)','worldTransform':{'scale':.01,'subtract':[7500,0,7500],'formula':'world = (original - subtract) * scale'},'flagBits':{'brush':1,'notPassable':2,'seeThrough':64,'globalVision':256},'walkableFormula':'within bounds && (flags[index] & 2) == 0','heightUnits':'original League Y units; multiply by 0.01 for worldY','sourceLayout':'v7 header39 bytes; height at cell48-byte offset0; collision flags in separate uint16 array after all cells','heights':heights,'flags':flags,'suggestedSpawns':spawns}
(OUT/'navigation.json').write_text(json.dumps(out,separators=(',',':')))
im.resize((590,592)).save(OUT/'navigation-preview.png')
print(json.dumps({'width':w,'height':h,'cellSize':cell,'walkableCells':sum(not f&2 for f in flags),'heightRange':[min(heights),max(heights)],'spawns':spawns,'bytes':(OUT/'navigation.json').stat().st_size}))

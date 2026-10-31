import sys,struct,collections
from pathlib import Path
ROOT=Path(__file__).resolve().parent;sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image,ImageDraw
b=(ROOT/'rift-data/assets/maps/navgrid/map11/aipath.aimesh_ngrid').read_bytes();w,h=295,296;n=w*h
sheet=Image.new('RGB',(w*5,h+20));d=ImageDraw.Draw(sheet)
for col,(start,stride) in enumerate([(39+40,48),(39+42,48),(39+n*48,2),(39+n*50,2),(39+n*52,2)]):
 flags=[struct.unpack_from('<H',b,start+i*stride)[0] for i in range(n)];print(col,collections.Counter(flags).most_common(8),'mid',flags[149*w+150],'outside',flags[0])
 for i,f in enumerate(flags):sheet.putpixel((col*w+i%w,h-1-i//w),(20,20,20) if f&2 else((30,130,30) if f&1 else(120,180,190)))
 d.text((col*w,h),str(col),fill='white')
sheet.save(ROOT/'nav-probe.png')

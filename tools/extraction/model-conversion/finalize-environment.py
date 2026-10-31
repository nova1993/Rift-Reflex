import sys,json
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image,ImageDraw
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/environment');OUT.mkdir(exist_ok=True)
specs=[
 ('crepe_struc_piltover_docks_stonetile_a','piltover-stone','paving or masonry',(4,4,508,508),'mirror-repeat'),
 ('crepe_struc_zaun_docks_stonetile_a','zaun-stone','cool slate paving or masonry',(4,4,508,508),'mirror-repeat'),
 ('crepe_struc_piltover_docks_stonetile_b','piltover-mosaic','decorative pavement',(20,50,500,500),'mirror-repeat'),
 ('crepe_struc_piltover_docks_stonewall_a','piltover-stonewall','smooth stone wall',(12,12,270,500),'mirror-repeat'),
 ('crepe_prop_piltover_trim_sheet_misc_a','wood-planks','horizontal timber boards',(8,78,502,426),'mirror-repeat'),
 ('crepe_prop_vent_a','zaun-metal-grate','individual vent panel',(16,315,496,480),'clamp-to-edge'),
 ('crepe_struc_zaun_baseground_a','zaun-ground','large painted street patch',None,'clamp-to-edge'),
 ('crepe_struc_bridge_b_ground_a','bridge-pavement','large painted bridge patch',None,'clamp-to-edge'),
]
lookup={Path(r['file']).stem:r for r in json.loads((ROOT/'environment-candidates.json').read_text())}
rows=[];sheet=Image.new('RGB',(1200,648),(20,23,31));draw=ImageDraw.Draw(sheet)
for i,(source,name,kind,crop,wrap) in enumerate(specs):
 r=lookup[source];im=Image.open(r['file']).convert('RGB')
 if crop:im=im.crop(crop)
 im.thumbnail((1024,1024),Image.Resampling.LANCZOS)
 im.save(OUT/(name+'.png'),optimize=True)
 rows.append({'file':name+'.png','kind':kind,'width':im.width,'height':im.height,'sourceAsset':r['sourceAsset'],'sourceWad':r['sourceWad'],'cropPixels':crop,'originalSize':[r['width'],r['height']],'recommendedWrap':wrap,'tileable':wrap=='mirror-repeat','seamlessOriginal':False,'maxDimensionReducedTo':1024,'bytes':(OUT/(name+'.png')).stat().st_size})
 thumb=im.copy();thumb.thumbnail((294,294));x=i%4*300+(300-thumb.width)//2;y=i//4*324+(294-thumb.height)//2;sheet.paste(thumb,(x,y));draw.text((i%4*300+4,i//4*324+296),name+' '+str(im.size),fill='white');draw.text((i%4*300+4,i//4*324+310),wrap,fill='gray')
(OUT/'environment-index.json').write_text(json.dumps(rows,indent=2)+'\n');sheet.save(OUT/'contact-sheet.jpg')
print(json.dumps({'files':len(rows),'bytes':sum(r['bytes'] for r in rows),'textures':[{'file':r['file'],'size':[r['width'],r['height']]} for r in rows]}))

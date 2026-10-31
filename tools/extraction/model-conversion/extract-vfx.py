import os,sys,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image,ImageDraw
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/vfx')
OUT.mkdir(parents=True,exist_ok=True)
specs=[
 ('jinx','jinx_base_glow3','glow-ring','soft ring glow'),
 ('jinx','jinx_base_q_glow','glow-soft','soft glow'),
 ('jinx','jinx_muzzle_flash','muzzle-flash-jinx','muzzle flash'),
 ('jinx','jinx_base_q_rocket_groundaoe_smoke','smoke-jinx','smoke'),
 ('jinx','jinx_base_q_sparks','sparks-jinx','sparks'),
 ('jinx','jinx_base_w_lightning01','lightning-jinx','lightning'),
 ('jayce','jayce_plasma_beam1','beam-jayce','beam'),
 ('jayce','jayce_base_lightning_flipbook','lightning-flipbook-jayce','lightning atlas'),
 ('jayce','common_smoke_clouds_2x2','smoke-atlas-2x2','smoke atlas'),
 ('jayce','jayce_base_shockwave','shockwave-jayce','impact ring'),
 ('ekko','ekko_base_w_indicator_ring','ring-ekko','ground ring'),
 ('ekko','ekko_base_r_ringrune','rune-ring-ekko','ground rune ring'),
 ('ekko','ekko_base_e_weapontrail','slash-ekko','slash trail'),
 ('ekko','ekko_base_ba_hit_flash','hit-flash-ekko','impact flash'),
 ('viktor','viktor_rework_base_4x4smoke_white','smoke-atlas-2x2-viktor','smoke atlas'),
 ('viktor','viktor_base_softbeams_4x1','beam-atlas-4x1','beam atlas'),
 ('viktor','viktor_rework_base_q_impact_cross','impact-cross-viktor','impact flash'),
 ('viktor','viktor_base_e_beam_mask','laser-viktor','beam mask'),
 ('viktor','viktor_base_r_proc_lightning','lightning-viktor','lightning'),
]
rows=[]
sheet=Image.new('RGB',(1024,((len(specs)+3)//4)*282),(20,23,31))
draw=ImageDraw.Draw(sheet)
for i,(champ,source,name,kind) in enumerate(specs):
 p=ROOT/'extracted'/'assets'/'characters'/champ/'skins'/'base'/'particles'/(source+'.tex')
 subprocess.run([str(ROOT/'tex2dds.exe'),str(p)],check=True,stdout=subprocess.DEVNULL)
 im=Image.open(p.with_suffix('.dds')).convert('RGBA')
 im.save(OUT/(name+'.png'),optimize=True)
 extrema=im.getextrema()
 rows.append({'file':name+'.png','kind':kind,'width':im.width,'height':im.height,'channelExtrema':extrema,'bytes':(OUT/(name+'.png')).stat().st_size,'sourceWad':f'Game/DATA/FINAL/Champions/{champ.capitalize()}.wad.client','sourceAsset':f'assets/characters/{champ}/skins/base/particles/{source}.tex'})
 thumb=im.copy();thumb.thumbnail((246,246))
 x=(i%4)*256+(256-thumb.width)//2;y=(i//4)*282+(246-thumb.height)//2
 sheet.paste(thumb,(x,y),thumb)
 draw.text(((i%4)*256+6,(i//4)*282+247),name,fill=(240,240,240))
 draw.text(((i%4)*256+6,(i//4)*282+262),f'{im.width} x {im.height}   alpha {extrema[3]}',fill=(180,190,200))
sheet.save(ROOT/'vfx-contact-sheet.jpg')
(OUT/'vfx-index.json').write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps({'count':len(rows),'bytes':sum(r['bytes'] for r in rows),'textures':[{'file':r['file'],'width':r['width'],'height':r['height'],'alpha':r['channelExtrema'][3]} for r in rows]},indent=2))

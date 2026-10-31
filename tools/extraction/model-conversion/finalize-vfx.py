import sys,json,shutil
from pathlib import Path
ROOT=Path(__file__).resolve().parent
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/vfx')
specs={
 'glow-ring.png':('additive','ground ring or billboard',[1,1],'Black RGB background; use additive blending, not opaque alpha.'),
 'glow-soft.png':('additive','camera-facing billboard',[1,1],'Soft radial grayscale glow; multiply by champion color.'),
 'muzzle-flash-jinx.png':('additive','weapon-facing billboard',[2,2],'Four distinct flash shapes; choose a cell or animate briefly. Grid inferred visually.'),
 'smoke-jinx.png':('alpha','camera-facing billboard',[1,1],'Single stylized gray smoke sprite; preserve alpha and fade opacity.'),
 'sparks-jinx.png':('additive','camera-facing billboard',[1,1],'Tiny orange flare suitable for projectile trails and impacts.'),
 'lightning-jinx.png':('additive','camera-facing or ground billboard',[1,1],'One composite electric arc sprite; randomize rotation and brief lifetime.'),
 'beam-jayce.png':('additive','narrow ribbon along beam',[1,1],'Continuous vertical 1:16 texture, not an atlas. Map V along length.'),
 'lightning-flipbook-jayce.png':('additive','camera-facing billboard',[3,3],'Nine arc shapes in a visually inferred 3x3 grid; use normalized UV thirds. Original playback order/rate not extracted.'),
 'smoke-atlas-2x2.png':('alpha','camera-facing billboard',[2,2],'Four smoke clouds; choose randomized cell; source explicitly says 2x2.'),
 'shockwave-jayce.png':('additive','cylindrical shockwave band',[1,1],'Unwrapped upper edge strip, not a complete circular sprite. Wrap U around circumference.'),
 'ring-ekko.png':('additive','horizontal ground plane',[1,1],'Circular spell indicator; keep slightly above floor to avoid z fighting.'),
 'rune-ring-ekko.png':('additive','horizontal ground plane',[1,1],'Colored rune ring with radial rays; brief expansion/fade or slow rotation.'),
 'slash-ekko.png':('additive','weapon trail ribbon',[1,1],'Horizontal 4:1 teal streak; map U along movement.'),
 'hit-flash-ekko.png':('additive','camera-facing billboard',[1,1],'Bright blue radial burst; particularly useful for impact flashes.'),
 'smoke-atlas-2x2-viktor.png':('alpha','camera-facing billboard',[2,2],'Four visible cells. Original filename says 4x4smoke, but inspected pixels show 2x2; do not use 4x4 UVs.'),
 'beam-atlas-4x1.png':('additive','beam-facing narrow quad',[4,1],'Four narrow streaks across one row. Select one quarter-width UV range; glyphs occupy lower part of each cell.'),
 'impact-cross-viktor.png':('additive','camera-facing billboard',[1,1],'Small white star-shaped impact; tint to champion color.'),
 'laser-viktor.png':('additive','beam-facing quad',[1,1],'Single vertical blue-violet tapered laser sprite; map V along beam.'),
 'lightning-viktor.png':('additive','beam-facing quad',[1,1],'Two narrow blue bolts in one sprite; alpha never reaches zero so additive blending avoids a visible rectangular backdrop.'),
}
rows=json.loads((OUT/'vfx-index.json').read_text())
for r in rows:
 blend,geometry,atlas,notes=specs[r['file']]
 r.update(recommendedBlend=blend,geometry=geometry,atlas={'columns':atlas[0],'rows':atlas[1]},notes=notes)
(OUT/'vfx-index.json').write_text(json.dumps(rows,indent=2)+'\n')
stale=OUT/'smoke-atlas-4x4.png'
if stale.exists(): stale.unlink()
shutil.copyfile(ROOT/'vfx-contact-sheet.jpg',OUT/'contact-sheet.jpg')
print(json.dumps({'textures':len(rows),'pngBytes':sum(r['bytes'] for r in rows),'allBytes':sum(p.stat().st_size for p in OUT.iterdir() if p.is_file()),'metadata':'assets/vfx/vfx-index.json'}))

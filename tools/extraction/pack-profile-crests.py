"""Pack original League profile wings without redrawing the artwork.
Usage: python pack-profile-crests.py <folder-containing-wings_RANK.png> <project-root>
The source folder should contain the exact assets extracted from the installed
League client WAD: plugins/rcp-fe-lol-static-assets/global/default/images/
ranked-emblem/wings/wings_RANK.png. Requires Pillow.
"""
import hashlib
import json
import sys
from pathlib import Path
from PIL import Image

source, project = map(Path, sys.argv[1:3])
output = project / 'dist/assets/ui-original/profile-crests'
output.mkdir(parents=True, exist_ok=True)
metadata = {}
for rank in ['iron', 'bronze', 'silver', 'gold', 'platinum', 'emerald', 'diamond', 'master', 'grandmaster', 'challenger']:
    path = source / f'wings_{rank}.png'
    original = Image.open(path).convert('RGBA')
    box = original.getchannel('A').getbbox()
    art = original.crop(box)
    width, height = art.size
    metadata[rank] = {
        'file': f'assets/ui-original/profile-crests/{rank}.webp',
        'width': width, 'height': height,
        'center': [(original.width * .5 - box[0]) / width, (original.height * .6 - box[1]) / height],
        'diameter': original.width * .35 / width,
        'source': path.name, 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()
    }
    art.thumbnail((384, 384), Image.Resampling.LANCZOS)
    art.save(output / f'{rank}.webp', quality=88, method=6)
(project / 'dist/profile-crest-assets.mjs').write_text('export const PROFILE_CRESTS=' + json.dumps(metadata, separators=(',', ':')) + ';\n', encoding='utf-8')

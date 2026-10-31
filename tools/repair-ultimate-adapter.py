"""Idempotent runtime corrections; original client exports remain outside dist."""
from pathlib import Path
import gzip, hashlib, json, struct

ROOT = Path(__file__).resolve().parents[1]
path = ROOT / 'dist/assets/models/Briar.glb.gz'
raw = gzip.decompress(path.read_bytes())
length = struct.unpack_from('<I', raw, 12)[0]
model = json.loads(raw[20:20+length])
binary = bytearray(raw[28+length:])
# lol2gltf exports source white (1,1,1,1) into normalized byte colors.
# Bevy interprets that as 1/255. Preserve the texture and fix the conversion.
for mesh in model['meshes']:
    for primitive in mesh['primitives']:
        accessor = model['accessors'][primitive['attributes']['COLOR_0']]
        assert accessor['componentType'] == 5121 and accessor['type'] == 'VEC4'
        view = model['bufferViews'][accessor['bufferView']]
        for i in range(accessor['count']):
            at = view.get('byteOffset',0)+accessor.get('byteOffset',0)+i*view.get('byteStride',4)
            assert list(binary[at:at+4]) in ([1]*4, [255]*4)
            binary[at:at+4] = bytes([255]*4)
raw = raw[:28+length] + binary
path.write_bytes(gzip.compress(raw, compresslevel=9, mtime=0))
pack_path = ROOT / 'dist/asset-packs.json'
packs = json.loads(pack_path.read_text(encoding='utf8'))
packs['files']['assets/models/Briar.glb']['sha256'] = hashlib.sha256(raw).hexdigest()
pack_path.write_text(json.dumps(packs,separators=(',',':')),encoding='utf8')

path = ROOT / 'source-assets/runtime-recipes.json'
manifest = json.loads(path.read_text(encoding='utf8'))
champions = manifest['champions']
for recipe in champions['Briar']['R']['missile']:
    if recipe.get('mesh'):
        recipe['flightFrame'] = True  # source +Y is missile travel, not world up
    if recipe.get('shader',{}).get('raw',{}).get('reflectionDefinition'):
        recipe['disabled'] = True
        recipe['adapterNote'] = 'Fresnel masking is unsupported; retain the textured gem, not an unmasked pink shell.'

sion = champions['Sion']['R']
if sion['cast']:
    sion['missile'] = sion['cast'] + sion['missile']
    sion['cast'] = []  # R_Cas is the persistent charge wake, attached after windup
for recipe in sion['missile']:
    if recipe.get('shader',{}).get('raw',{}).get('distortionDefinition'):
        recipe['disabled'] = True
        recipe['adapterNote'] = 'Screen refraction is unsupported; do not draw its color-hold texture as an opaque quad.'

# Keep every original mesh/texture, while matching the rendered barrier to
# its gameplay width and keeping it a low wall rather than a tall column.
for phase, recipes in champions['Yasuo']['W'].items():
    if phase == 'impact':
        continue
    width = {'field':3.2,'rank2':3.9,'rank3':4.6,'rank4':5.3,'rank5':6.0}[phase]
    primary = next(r for r in recipes if r['name']=='wind_wall')
    source_size = primary.get('adapterSourceSize',primary['size'])
    across = width/(0.760839*source_size[0])
    for recipe in recipes:
        if recipe.get('mesh'):
            size = recipe.setdefault('adapterSourceSize',recipe['size'])
            recipe['size'] = [size[0]*across,size[1]*0.5,size[2]*0.5]
        elif recipe['name'].startswith('Team_Ind') and recipe['primitive']=='oriented':
            size = recipe.setdefault('adapterSourceSize',recipe['size'])
            recipe['size'] = [size[0],width*100,size[2]]
path.write_text(json.dumps(manifest,separators=(',',':')),encoding='utf8')
print('Briar color/flight, Sion wake and Wind Wall proportions repaired.')

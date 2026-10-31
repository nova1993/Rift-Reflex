"""Package exact installed UI artwork; never changes installation or app runtime.

Run extract-ui.py, inspect-input-assets.py, extract-click-resources.py first.
Requires the existing task-local CDTB / tex2dds pipeline, no new tools.
"""
import hashlib, importlib.metadata, json, math, os, platform, shutil, struct, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
TOOLS = ROOT.parent / 'model-conversion'
sys.path.insert(0, str(TOOLS / 'pydeps'))
os.environ['CDTB_HASHES_DIR'] = str(TOOLS)
from PIL import Image, ImageDraw
from cdtb.binfile import BinFile

OUT = ROOT / 'runtime'
OUT.mkdir(exist_ok=True)
TEX = TOOLS / 'tex2dds.exe'

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def save_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n', encoding='utf8')

sources = {}
for manifest in ['extraction-manifest.json', 'click-extraction-manifest.json']:
    for record in json.loads((ROOT / manifest).read_text(encoding='utf8')):
        sources[record['source']] = record

assets = []
def record(source, dest, operation, **extra):
    source = source.lower()
    raw = ROOT / 'source' / source
    row = dict(sources.get(source, {'source': source}))
    assert raw.exists(), source
    row.update(file=dest.relative_to(OUT).as_posix(), sha256Source=sha(raw),
               sha256=sha(dest), bytes=dest.stat().st_size, operation=operation, **extra)
    if dest.suffix == '.png':
        with Image.open(dest) as im:
            rgba = im.convert('RGBA')
            row.update(width=im.width, height=im.height, alphaRange=list(rgba.getchannel('A').getextrema()))
    assets.append(row)
    return row['file']

def png(source, filename, copy=False, crop=None):
    raw = ROOT / 'source' / source.lower()
    dest = OUT / filename
    dest.parent.mkdir(parents=True, exist_ok=True)
    if copy:
        shutil.copyfile(raw, dest)
        return record(source, dest, 'Byte-identical original PNG')
    path = raw
    if raw.suffix == '.tex':
        path = raw.with_suffix('.dds')
        if not path.exists():
            result = subprocess.run([str(TEX), str(raw)], capture_output=True, text=True)
            assert result.returncode == 0 and path.exists(), result.stderr
    with Image.open(path) as im:
        im = im.convert('RGBA')
        if crop:
            im = im.crop(crop)
        im.save(dest, optimize=True)
    return record(source, dest, 'Original pixels decoded to RGBA PNG' + ('; exact source atlas crop' if crop else ''),
                  **({'atlasRect': crop} if crop else {}))

# A catalogue only. The application's separate readiness manifest controls playability.
client_path = 'plugins/rcp-be-lol-game-data/global/default/v1/champion-summary.json'
client = json.loads((ROOT / 'source' / client_path).read_text(encoding='utf8'))
ddragon = json.loads((ROOT / 'roster-ddragon-16.21.1.json').read_text(encoding='utf8'))['data']
official = {int(c['key']): c for c in ddragon.values()}
normal = [c for c in client if 0 < c['id'] < 10000]
assert {c['id'] for c in normal} == set(official), 'Pinned roster mismatch'
roster = []
for c in sorted(normal, key=lambda c: c['name']):
    d = official[c['id']]
    source = f"plugins/rcp-be-lol-game-data/global/default/v1/champion-icons/{c['id']}.png"
    portrait = png(source, f"portraits/{c['id']}.png", copy=True)
    roster.append(dict(id=c['id'], key=d['id'], alias=c['alias'], name=c['name'],
                       title=d['title'], roles=c['roles'], portrait=portrait, contentId=c['contentId']))
save_json(OUT / 'roster.json', dict(patch='16.21.1', installedBuild='16.21.829.8620', count=len(roster),
    readiness='Catalogue only. No model URLs or playable flags. Preserve application readiness for existing ready champions.',
    champions=roster))

ranks = []
for name in ['iron','bronze','silver','gold','platinum','emerald','diamond','master','grandmaster','challenger']:
    file = png(f'plugins/rcp-fe-lol-shared-components/global/default/{name}.png', f'ranks/{name}.png', copy=True)
    ranks.append(dict(id=name, label=name.title(), file=file))

# Camera state-to-art bindings and UV pixel rectangles are from original UIBase metadata.
uibase_source = 'clientstates/gameplay/ux/lol/lolminimap/uibase'
uibase = BinFile(str(ROOT / 'source' / uibase_source), btype_version=1600)
uibase_data = {str(e.path): e.to_serializable() for e in uibase.entries}
save_json(ROOT / 'minimap-uibase.json', json.loads(json.dumps(uibase_data,
    default=lambda v: v.to_serializable() if hasattr(v, 'to_serializable') else str(v))))
camera_rects = {
    'unlocked-default':[820,537,852,569], 'unlocked-hover':[835,269,867,301],
    'unlocked-pressed':[835,306,867,338], 'locked-default':[854,537,886,569],
    'locked-hover':[801,269,833,301], 'locked-pressed':[801,306,833,338],
}
camera = dict(sourceConfig=uibase_source,
    sourceEntry='ClientStates/Gameplay/UX/LoL/LoLMinimap/UIBase/Minimap/CameraLockButton',
    hitSize=[32,32], states={})
for state, rect in camera_rects.items():
    camera['states'][state] = dict(file=png('assets/ux/lol/clarity_hudatlas.tex', f'camera/{state}.png', crop=rect), atlasRect=rect)

bosses = []
for name, prefix in [('baron','sru_baron'), ('dragon','sru_dragon'), ('air','sru_dragon_air'),
                     ('earth','sru_dragon_earth'), ('fire','sru_dragon_fire'), ('water','sru_dragon_water'),
                     ('elder','sru_dragon_elder'), ('chemtech','sru_dragon_chemtech'), ('hextech','sru_dragon_hextech')]:
    row = dict(id=name)
    for shape in ['circle', 'square']:
        paths = [s for s in sources if s.startswith(f'assets/characters/{prefix}/hud/') and shape in s and s.endswith('.tex')]
        assert len(paths) == 1, paths
        row[shape] = png(paths[0], f'bosses/{name}-{shape}.png')
    bosses.append(row)

configs = json.loads((ROOT / 'cursor-config-source.json').read_text(encoding='utf8'))
cursor_config = configs['UX/HUD/Globals/CursorConfigUpdate']
cursor_refs = []
cursor_files = {}
def visit_cursor(v, key=''):
    if isinstance(v, dict):
        if 'mTextureName' in v:
            textures = {}
            for field, source in v.items():
                if 'TextureName' not in field:
                    continue
                source = source.lower()
                if source not in cursor_files:
                    cursor_files[source] = png(source, f'cursors/{Path(source).stem}.png')
                textures[field] = cursor_files[source]
            cursor_refs.append(dict(sourceContext=key, hotspot=v['mHotSpot'], textures=textures))
        else:
            for k, x in v.items(): visit_cursor(x, key + '/' + k)
    elif isinstance(v, list):
        for i, x in enumerate(v): visit_cursor(x, key + '/' + str(i))
visit_cursor(cursor_config)
save_json(OUT / 'cursor-config.json', dict(source='ux/hud/globals', sourceEntry='UX/HUD/Globals/CursorConfigUpdate',
    coordinates='Hotspots in source texture pixels. Scale hotspot with rendered cursor dimensions if resizing.',
    default=dict(file='cursors/hover_precise.png', hotspot=[8,8]), contexts=cursor_refs))

# Reuse the already tested local SCB binary reader only. Do not run its dist-editing entry point.
converter = TOOLS / 'convert-particle-meshes.py'
code = converter.read_text(encoding='utf8')
namespace = dict(json=json, struct=struct, math=math)
exec(code[code.index('def vecnorm'):code.index('results=[]')], namespace)
click_meshes = []
for name in ['movement_indicator4','cursor_moveto','shockwavetrail']:
    source = f'data/shared/particles/{name}.scb'
    dest = OUT / f'click/{name}.glb'
    dest.parent.mkdir(exist_ok=True, parents=True)
    conversion = namespace['scb'](ROOT / 'source' / source, dest)
    file = record(source, dest, 'Original SCB triangle positions, UVs, vertex colors; generated flat normals; no recentering')
    click_meshes.append(dict(file=file, source=source, meshLabel='Mesh0/Primitive0', **conversion))
click_textures = {}
for source in ['data/shared/particles/movement_indicator.dds','data/shared/particles/black.dds',
    'data/shared/particles/line03.dds','data/shared/particles/color-movetogreen.dds',
    'data/particles/color-hold.dds','data/particles/movement_indicator_colorblind.dds','data/particles/movement_indicator_red.dds']:
    click_textures[source] = png(source, f'click/{Path(source).stem}.png')
click_source = json.loads((ROOT / 'click-effects-source.json').read_text(encoding='utf8'))
normal_click = click_source['data/shared/particles/cursor_moveto.troybin']
click = dict(source='data/shared/particles/cursor_moveto.troybin', sourceType='Original installed legacy Troy effect',
    durationSeconds=0.4, ringDurationSeconds=0.2, meshes=click_meshes, textures=click_textures,
    primary=dict(mesh='click/movement_indicator4.glb', texture='click/movement_indicator.png',
        scale=[2,2,2], uvOffset=[0,-0.5], uvScroll=[0,-2], durationSeconds=0.4, blend='alpha'),
    circle=dict(mesh='click/shockwavetrail.glb', texture='click/line03.png', colorLookup='click/color-movetogreen.png',
        scale=[15,15,15], durationSeconds=0.2, blend='additive'),
    units='Original League coordinates. Apply the same .01 world conversion as maps. Mesh birth scale is dimensionless. Time is seconds.',
    parameters=normal_click,
    limitations=['Original legacy effect assets and decoded parameters; in-game render parity has not been verified.',
                'Five unresolved legacy Troy field hashes remain preserved in parameters.__unresolved.',
                'The raw GLBs are mesh-only; assign emitter texture and blend mode. Primary uses scrolling UVs, not a sprite atlas.',
                'Four original shadow emitters and the circle are defined in parameters; do not replace with a generated green cross.'])
save_json(OUT / 'click-effect.json', click)

manifest = dict(schema=1, installedBuild='16.21.829.8620', patch='16.21.1', locale='en_US',
    installRoot='C:/Riot Games/League of Legends',
    attribution='League of Legends and its original artwork are Riot Games assets. Extracted from the user-authorized installed client for the prototype.',
    roster='roster.json', ranks=ranks, camera=camera, bosses=bosses,
    cursors='cursor-config.json', clickEffect='click-effect.json', assets=assets,
    metadataSources=[sources[s] for s in [client_path, uibase_source, 'ux/hud/globals',
        'data/shared/particles/cursor_moveto.troybin'] if s in sources],
    rosterReference=dict(url='https://ddragon.leagueoflegends.com/cdn/16.21.1/data/en_US/champion.json',
        sha256=sha(ROOT/'roster-ddragon-16.21.1.json')),
    originalOnly=True, championModelsIncluded=0,
    limitations=['This pack does not mark unimplemented champions playable or include/download their models.',
                'No original Beginner rank exists; no substitute emblem is supplied.',
                'Original source pixels are retained. No recoloring, upscaling, generated artwork, or portrait masking applied.'])
save_json(OUT / 'ui-manifest.json', manifest)

# Reproducibility evidence outside the integration payload.
script_names = ['extract-ui.py','inspect-input-assets.py','extract-click-resources.py','package-ui.py']
tools = dict(python=sys.version, platform=platform.platform(), pillow=importlib.metadata.version('Pillow'),
    cdtb=importlib.metadata.version('cdtb'), cdtbBinTypeVersion=1600,
    tex2dds=dict(path=str(TEX), sha256=sha(TEX), upstream='https://github.com/Morilli/Ritoddstex', version='1.5 (existing task-local tool)'),
    scripts={name:sha(ROOT/name) for name in script_names},
    reusedScbReader=dict(path=str(converter), sha256=sha(converter),
                        source='LeagueToolkit StaticMesh binary layout; reused existing local pure parser functions'),
    dataSources={'roster':'https://ddragon.leagueoflegends.com/cdn/16.21.1/data/en_US/champion.json',
                 'lcuHashDictionary':'https://raw.communitydragon.org/data/hashes/lol/hashes.lcu.txt'},
    dictionaryHashes={p.name:sha(p) for p in [ROOT/'hashes.lcu.txt',TOOLS/'hashes.game.txt',TOOLS/'hashes.binentries.txt',TOOLS/'hashes.binfields.txt',TOOLS/'hashes.bintypes.txt']},
    docs=['https://github.com/CommunityDragon/CDTB','https://github.com/Morilli/Ritoddstex','https://github.com/LeagueToolkit/LeagueToolkit'],
    newExecutablesDownloaded=False, installationModified=False)
save_json(ROOT / 'pipeline.json', tools)

# Compact visual proof of exact extracted/cropped images, no change to runtime originals.
tiles=[('Rank '+r['label'], OUT/r['file']) for r in ranks]
tiles += [(s,OUT/v['file']) for s,v in camera['states'].items()]
tiles += [(b['id'],OUT/b['circle']) for b in bosses]
tiles += [('cursor default',OUT/'cursors/hover_precise.png')]
cols=6;cell=128;rows=math.ceil(len(tiles)/cols)
sheet=Image.new('RGB',(cols*cell,rows*cell),(23,31,38));draw=ImageDraw.Draw(sheet)
for i,(label,path) in enumerate(tiles):
    im=Image.open(path).convert('RGBA');im.thumbnail((100,100))
    x=(i%cols)*cell+(cell-im.width)//2;y=(i//cols)*cell+4
    sheet.paste(im,(x,y),im);draw.text(((i%cols)*cell+4,(i//cols)*cell+108),label,fill='white')
sheet.save(ROOT/'qa-contact-sheet.png')
summary=dict(roster=len(roster), ranks=len(ranks), cameraStates=len(camera_rects), bossPortraits=len(bosses)*2,
    cursors=len(cursor_files), clickMeshes=len(click_meshes), clickTextures=len(click_textures),
    totalAssets=len(assets), runtimeBytes=sum(p.stat().st_size for p in OUT.rglob('*') if p.is_file()),
    files=len([p for p in OUT.rglob('*') if p.is_file()]))
save_json(ROOT/'validation-summary.json', summary)
print(json.dumps(summary,indent=2))

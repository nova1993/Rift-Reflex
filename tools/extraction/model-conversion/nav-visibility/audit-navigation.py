"""Read-only installed-client navigation/placement audit. Writes staging JSON only."""
import sys, os, json, struct, io, math, hashlib, heapq, collections
from pathlib import Path

P = Path(__file__).resolve().parent
R = P.parent
PROJECT = R.parent.parent / 'outputs/arcane-survivors'
GAME = Path('C:/Riot Games/League of Legends/Game')
sys.path.insert(0, str(R / 'pydeps'))
os.environ['CDTB_HASHES_DIR'] = str(R)
from cdtb.wad import Wad
from cdtb.binfile import BinFile, BinReader, compute_binhash

nav_path = PROJECT / 'dist/assets/rift/navigation.json'
nav = json.loads(nav_path.read_text())
source_nav = nav['sourceAsset']
source_map = 'data/maps/mapgeometry/map11/base_srx.materials.bin'
hashes = {}
for line in (R / 'hashes.game.txt').open(encoding='utf8'):
    h, path = line.rstrip().split(' ', 1)
    if path in (source_nav, source_map) or path.endswith('.subchunktoc'):
        hashes[int(h, 16)] = path
wad_path = GAME / 'DATA/FINAL/Maps/Shipping/Map11.wad.client'
wad = Wad(str(wad_path), hashes)
raw = {}
with wad_path.open('rb') as f:
    for e in wad.files:
        if e.path in (source_nav, source_map):
            raw[e.path] = e.read_data(f, wad.subchunk_toc)
blob = raw[source_nav]
major, minor, *fields = struct.unpack_from('<BH7fII', blob)
w, h = fields[7:]
flags = list(struct.unpack_from('<' + str(w*h) + 'H', blob, 39+w*h*48))
assert flags == nav['flags'], 'Installed nav flags differ from runtime navigation.json'
assert fields[:3] == nav['origin'] and fields[6] == nav['cellSize']

f = io.BytesIO(raw[source_map]); assert f.read(4) == b'PROP'
reader = BinReader(f, btype_version=1600)
version, links, types = reader.read_binfile_header()
containers = {}
for typ in types:
    pos = f.tell(); length = struct.unpack('<I', f.read(4))[0]
    f.seek(pos)
    if typ == compute_binhash('MapPlaceableContainer'):
        entry = reader.read_binfile_entry(typ)
        containers[entry.path.to_serializable()] = entry.to_serializable()
    f.seek(pos + 4 + length)
containers = json.loads(json.dumps(containers, default=lambda v: v.to_serializable() if hasattr(v, 'to_serializable') else str(v)))

origin = nav['origin']; size = nav['cellSize']
def idx(p):
    x = math.floor((p[0]*100+7500-origin[0])/size)
    z = math.floor((p[2]*100+7500-origin[2])/size)
    return z*w+x if 0 <= x < w and 0 <= z < h else None
def point(i):
    return [(origin[0]+(i%w+.5)*size-7500)*.01, nav['heights'][i]*.01,
            (origin[2]+(i//w+.5)*size-7500)*.01]
def opened(i): return i is not None and flags[i]&2 == 0
def neighbors(i):
    x, z = i%w, i//w
    for dx,dz in [(-1,0),(1,0),(0,-1),(0,1),(-1,-1),(1,-1),(-1,1),(1,1)]:
        nx,nz=x+dx,z+dz
        if not (0 <= nx < w and 0 <= nz < h): continue
        j=nz*w+nx
        if opened(j) and (dx==0 or dz==0 or (opened(z*w+nx) and opened(nz*w+x))):
            yield j, 10 if dx==0 or dz==0 else 14
def clear(a,b):
    n=max(1,math.ceil(math.hypot(b[0]-a[0],b[2]-a[2])/.12))
    for i in range(n+1):
        t=i/n; x=a[0]+(b[0]-a[0])*t; z=a[2]+(b[2]-a[2])*t
        for dx,dz in [(0,0),(.13,0),(-.13,0),(0,.13),(0,-.13)]:
            if not opened(idx([x+dx,0,z+dz])):return False
    return True
def route(a,b):
    start, goal=idx(a),idx(b)
    if not opened(start) or not opened(goal):return {'reachable':False,'reason':'blocked endpoint'}
    heap=[(0,start)]; cost={start:0}; prev={}
    while heap:
        _,i=heapq.heappop(heap)
        if i==goal:break
        for j,step in neighbors(i):
            n=cost[i]+step
            if n<cost.get(j,1e20):
                cost[j]=n;prev[j]=i
                dx,dz=abs(j%w-goal%w),abs(j//w-goal//w)
                heapq.heappush(heap,(n+max(dx,dz)*10+min(dx,dz)*4,j))
    if goal not in cost:return {'reachable':False,'reason':'disconnected'}
    cells=[];i=goal
    while i!=start:cells.append(i);i=prev[i]
    cells.reverse();points=[point(i) for i in cells]+[b]
    smoothed=[];anchor=a;i=0
    while i<len(points):
        far=i
        for j in range(i+1,len(points)):
            if clear(anchor,points[j]):far=j
            else:break
        anchor=points[far];smoothed.append(anchor);i=far+1
    segments=list(zip([a]+smoothed,smoothed))
    return {'reachable':True,'gridSteps':len(cells),'cost10_14':cost[goal],
            'worldLength':sum(math.hypot(y[0]-x[0],y[2]-x[2]) for x,y in segments),
            'allSmoothedSegmentsPassRuntimeClearance':all(clear(x,y) for x,y in segments),
            'worldWaypoints':smoothed}

camps={}
for container,record in containers.items():
    for key,item in record.get('items',{}).items():
        if not isinstance(item,dict):continue
        if item.get('name') not in ['BaronCamp','DragonCamp']:continue
        original=item['transform'][3][:3]
        world=[(original[0]-7500)*.01,original[1]*.01,(original[2]-7500)*.01]
        i=idx(world)
        camps[item['name']]={'sourceContainer':container,'sourceEntry':key,'sourceRecord':item,
            'original':original,'world':world,'grid':[i%w,i//w],'flags':flags[i],
            'walkable':opened(i),'navCellWorldCenter':point(i)}

routes={}
for label,spawn in nav['suggestedSpawns'].items():
    a=[(spawn['original'][0]-7500)*.01,spawn['original'][1]*.01,(spawn['original'][2]-7500)*.01]
    for name,camp in camps.items():
        routes[label+'To'+name]=route(a,camp['world'])

def components(diagonal):
    remaining={i for i,v in enumerate(flags) if v&1}; sizes=[]
    dirs=[(-1,0),(1,0),(0,-1),(0,1)]+([(-1,-1),(1,-1),(-1,1),(1,1)] if diagonal else [])
    while remaining:
        q=[remaining.pop()];n=0
        while q:
            i=q.pop();n+=1;x,z=i%w,i//w
            for dx,dz in dirs:
                nx,nz=x+dx,z+dz;j=nz*w+nx
                if 0<=nx<w and 0<=nz<h and j in remaining:
                    remaining.remove(j);q.append(j)
        sizes.append(n)
    return {'count':len(sizes),'sizesDescending':sorted(sizes,reverse=True)}

result={'installedPatch':json.loads((GAME/'content-metadata.json').read_text())['version'],
 'sources':{'wad':str(wad_path),'navigation':source_nav,'placement':source_map,
   'sha256':{k:hashlib.sha256(v).hexdigest() for k,v in raw.items()},
   'runtimeNavigationSha256':hashlib.sha256(nav_path.read_bytes()).hexdigest()},
 'originalNavigation':{'version':[major,minor],'width':w,'height':h,'origin':fields[:3],
   'max':fields[3:6],'cellSize':size,'allRuntimeFlagsExactlyMatchInstalled':flags==nav['flags'],
   'worldTransform':nav['worldTransform']},
 'flagHistogram':dict(sorted(collections.Counter(flags).items())),
 'bitCounts':{hex(1<<bit):sum(bool(v&(1<<bit)) for v in flags) for bit in range(16)},
 'brushComponents':{'fourNeighbor':components(False),'eightNeighbor':components(True),
    'warning':'Topological components inferred from nav mask, not original server brush identifiers.'},
 'camps':camps,'routes':routes,
 'routeAlgorithm':'8-neighbor A*; diagonal requires both orthogonal cells open; costs10/14; smoothing mirrors src/rift.rs::line_clear (.12 step, .13 cardinal clearance)',
 'limits':['Enum names are verified in local LeagueToolkit source, not in an installed server symbol table.',
   'Original server visibility, ward/attack reveal rules, dynamic brush/terrain and elevation sight rules were not recovered.',
   'High nav bits0x400,0x800,0x1000 are present but not named by this local enum; no semantics inferred.']}
(P/'navigation-evidence.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'patch':result['installedPatch'],'navFlagsMatch':flags==nav['flags'],'bitCounts':result['bitCounts'],
 'camps':{n:{k:v for k,v in c.items() if k not in ['sourceRecord']} for n,c in camps.items()},
 'routes':{n:{k:v for k,v in r.items() if k!='worldWaypoints'} for n,r in routes.items()},
 'brushComponents':{k:v['count'] for k,v in result['brushComponents'].items() if isinstance(v,dict)}},indent=2))

import sys,os,re,json,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
os.environ['CDTB_HASHES_DIR']=str(ROOT)
from cdtb.wad import Wad

names=sys.argv[1:] or ['Jinx','Vi','Ekko','Caitlyn','Jayce','Viktor']
hashes={}
with open(ROOT/'hashes.game.txt',encoding='utf-8') as f:
    for line in f:
        h,p=line.rstrip().split(' ',1)
        if p.endswith('.subchunktoc') or any(f'assets/characters/{n.lower()}/skins/base/' in p for n in names):
            hashes[int(h,16)]=p
out=ROOT/'extracted'
out.mkdir(exist_ok=True)
report={}
for name in names:
    wadpath=f'C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions/{name}.wad.client'
    if name.lower().startswith('sru_'):wadpath='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map11.wad.client'
    wad=Wad(wadpath,hashes)
    copied=[]
    with open(wadpath,'rb') as f:
        for e in wad.files:
            p=e.path
            if not p or f'assets/characters/{name.lower()}/skins/base/' not in p: continue
            if not p.endswith(('.skn','.skl','.anm','.dds','.tex')): continue
            if p.endswith('.anm') and not any(t in p for t in ('idle','run','attack','spell','walk')): continue
            dest=(out/p).resolve()
            if not dest.is_relative_to(out.resolve()): raise ValueError(p)
            dest.parent.mkdir(parents=True,exist_ok=True)
            try:
                b=e.read_data(f,wad.subchunk_toc)
                if b:
                    dest.write_bytes(b);copied.append({'path':p,'bytes':len(b)})
            except Exception as ex: print('ERROR',name,p,str(ex))
    report[name]=copied
    print(name,len(copied),'files',sum(x['bytes'] for x in copied),'bytes',json.dumps([x['path'] for x in copied if x['path'].endswith(('.skn','.skl'))]))
(ROOT/'extracted-index.json').write_text(json.dumps(report,indent=2))

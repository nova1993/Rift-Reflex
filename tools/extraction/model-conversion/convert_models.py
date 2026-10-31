import sys,os,json,struct,subprocess,shutil,re
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT/'pydeps'))
from PIL import Image
OUT=Path('C:/Users/EM/Documents/Codex/2026-10-30/i-x20/outputs/arcane-survivors/dist/assets/models')
OUT.mkdir(parents=True,exist_ok=True)
os.environ['DOTNET_ROOT']=str(ROOT/'dotnet')
specs={'Jinx':('jinx','jinx_base_tx_cm'),'Vi':('vi_base','vi_tx_cm'),'Ekko':('ekko','ekko_base_tx_cm'),'Caitlyn':('caitlyn_base','caitlyn_base_tx_cm'),'Jayce':('jayce','jayce_base_melee_tx_cm'),'Viktor':('viktor_base','viktor_base_tx_cm')}
animation_names={
    'Jinx':['jinx_minigun_idle1','jinx_minigun_run','jinx_minigun_attack1','jinx_minigun_spell2','jinx_minigun_spell3','jinx_minigun_spell4'],
    'Vi':['vi_idle1','vi_run1','vi_attack1','vi_spell1','vi_spell2','vi_spell3','vi_spell4'],
    'Ekko':['punkgenius_idle01','punkgenius_run1','punkgenius_attack1','punkgenius_spell1','punkgenius_spell2','punkgenius_spell3','punkgenius_spell4'],
    'Caitlyn':['idle1','run','attack1','spell1','spell2','spell3','spell4'],
    'Jayce':['jayce_melee_idle1','jayce_melee_run1','jayce_melee_attack1','jayce_melee_spell1','jayce_melee_spell3','jayce_ranged_idle1','jayce_ranged_run1','jayce_ranged_attack1','jayce_ranged_spell1','jayce_ranged_spell3'],
    'Viktor':['idle1','run','attack1_a','spell1','spell2','spell3_0','spell4'],
}
specs.update({'Singed':('singed','singed_tx_cm'),'DrMundo':('drmundo_base','drmundo_base_tx_cm'),'Warwick':('warwick','warwick_base_cm_tx'),'SRU_OrderMinionMelee':('order_minion_melee','orderminion_melee_tx_cm_red'),'SRU_OrderMinionRanged':('order_minion_caster','orderminion_caster_tx_cm_red')})
animation_names.update({'Singed':['singed_idle1','singed_run','singed_attack1'],'DrMundo':['drmundo_idle01','drmundo_run','drmundo_attack1'],'Warwick':['warwick_idle','warwick_run','warwick_attack1'],'SRU_OrderMinionMelee':['minion_melee_idle','minion_melee_run','minion_melee_attack'],'SRU_OrderMinionRanged':['minion_caster_idle','minion_caster_run','minion_caster_attack1']})
filenames={'Singed':'enemy-singed.glb','DrMundo':'enemy-mundo.glb','Warwick':'enemy-warwick.glb','SRU_OrderMinionMelee':'enemy-melee-minion.glb','SRU_OrderMinionRanged':'enemy-caster-minion.glb'}

def readglb(p):
    b=p.read_bytes();return json.loads(b[20:20+struct.unpack_from('<I',b,12)[0]])

report=json.loads((OUT/'model-index.json').read_text()) if (OUT/'model-index.json').exists() else {}
for name,(meshname,texture) in specs.items():
    if len(sys.argv)>1 and name not in sys.argv[1:]:continue
    filename=filenames.get(name,name+'.glb')
    base=ROOT/'extracted'/'assets'/'characters'/name.lower()/'skins'/'base'
    for tex in base.glob('*.tex'):
        if 'loadscreen' in tex.name:continue
        subprocess.run([str(ROOT/'tex2dds.exe'),str(tex)],check=True,stdout=subprocess.DEVNULL)
        Image.open(tex.with_suffix('.dds')).convert('RGBA').save(tex.with_suffix('.png'))
    args=[str(ROOT/'lol2gltf.exe'),'skn2gltf','--skn',str(base/(meshname+'.skn')),'--skl',str(base/(meshname+'.skl')),'-g',str(ROOT/(name+'-raw.glb'))]
    subprocess.run(args,check=True,stdout=subprocess.DEVNULL)
    g=readglb(ROOT/(name+'-raw.glb'))
    mats=[m['name'] for m in g.get('materials',[])]
    textures=[]
    for mat in mats:
        selected=texture
        if name=='Viktor' and 'weapon' in mat.lower():selected='viktor_base_weapon_tx_cm'
        if name=='Ekko' and 'glass' in mat.lower():selected='ekko_glass_tx_cm'
        if name=='Caitlyn' and mat=='Flag':selected='caitlyn_base_flag_tx_cm'
        if name=='Caitlyn' and mat=='Teacup':selected='caitlyn_base_teacup_tx_cm'
        if name=='DrMundo' and ('weapon' in mat.lower() or 'cleaver' in mat.lower()):selected='drmundo_base_weapon_tx_cm'
        if name=='DrMundo' and 'ult' in mat.lower():selected='drmundo_base_ult_tx_cm'
        if name=='DrMundo' and 'toe' in mat.lower():selected='drmundo_base_toetag_tx_cm'
        textures.append(str(base/(selected+'.dds')))
    animdir=ROOT/'selected-animations'/name
    animdir.mkdir(parents=True,exist_ok=True)
    for old in animdir.glob('*.anm'):
        if not old.resolve().is_relative_to(ROOT.resolve()):raise ValueError(str(old))
        old.unlink()
    chosen=[base/'animations'/(n+'.anm') for n in animation_names[name]]
    for p in chosen:
        if p.is_file():shutil.copy2(p,animdir/p.name)
        else:print('Missing optional animation',p.name)
    args[-1]=str(OUT/filename)
    args+=['-a',str(animdir),'--materials',*mats,'--textures',*textures]
    result=subprocess.run(args,text=True,capture_output=True)
    if result.returncode:
        print('FAIL',name,result.stdout,result.stderr);continue
    g=readglb(OUT/filename)
    position_accessors=[g['accessors'][prim['attributes']['POSITION']] for m in g['meshes'] for prim in m['primitives']]
    mn=[min(a['min'][i] for a in position_accessors) for i in range(3)]
    mx=[max(a['max'][i] for a in position_accessors) for i in range(3)]
    animations=[]
    for idx,a in enumerate(g.get('animations',[])):
        ts=[g['accessors'][s['input']] for s in a['samplers']]
        animations.append({'index':idx,'name':a.get('name',''),'duration':max((x.get('max',[0])[0] for x in ts),default=0)})
    roots=g['scenes'][g.get('scene',0)].get('nodes',[])
    report[name]={'file':filename,'bytes':(OUT/filename).stat().st_size,'scene':g.get('scene',0),'sceneCount':len(g.get('scenes',[])),'meshCount':len(g.get('meshes',[])),'materialNames':mats,'skinCount':len(g.get('skins',[])),'embeddedTextureCount':sum('bufferView' in i for i in g.get('images',[])),'meshBounds':{'min':mn,'max':mx},'rootNodes':[{'index':i,**{k:v for k,v in g['nodes'][i].items() if k in ['name','scale','rotation','translation','matrix']}} for i in roots],'animations':animations,'sourceWad':f'C:/Riot Games/League of Legends/Game/DATA/FINAL/Champions/{name}.wad.client','sourceMesh':str(base/(meshname+'.skn'))}
    if name.startswith('SRU_'):report[name]['sourceWad']='C:/Riot Games/League of Legends/Game/DATA/FINAL/Maps/Shipping/Map11.wad.client'
    print('OK',name,report[name]['bytes'],'bytes',len(animations),'animations',mats,flush=True)
(OUT/'model-index.json').write_text(json.dumps(report,indent=2))

use bevy::gltf::Gltf;
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::Arc;
pub use crate::navigation::Navigation;

#[derive(Resource)]
pub struct Rift {
    pub nav: Arc<Navigation>,
    pub arena: usize,
    cells: Vec<Cell>,
    structures: Vec<Prop>,
    root: Option<Entity>,
    streaming_started: bool,
    menu_frames: u8,
    camera_mode: u8,
    camera_settle: u8,
}
struct Cell {file:String,min:Vec3,max:Vec3,scene:Option<Handle<Scene>>,spawned:bool,required:bool}
struct Prop {file:String,tr:Transform,min:Vec3,max:Vec3,scene:Option<Handle<Scene>>,spawned:bool,required:bool}
#[derive(Component)]
struct Structure(Handle<Gltf>);
#[derive(Component)]
struct AnimatedStructure;
#[derive(Component)]
struct NonStructureAnimation;
#[derive(Deserialize)]
struct Structures {
    models: std::collections::HashMap<String, Building>,
    instances: Vec<Placement>,
}
#[derive(Deserialize)]
struct Building {
    file: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Placement {
    model: String,
    original_matrix_column_major: [f32; 16],
}
#[derive(Deserialize)]
struct Index {
    chunks: Vec<Chunk>,
}
#[derive(Deserialize)]
struct Chunk {
    file: String,
    bounds: Bounds,
}
#[derive(Deserialize)]
struct Bounds {min:[f32;3],max:[f32;3]}
fn cells(index:Index,prefix:&str)->Vec<Cell>{index.chunks.into_iter().map(|c|Cell{file:format!("{prefix}/{}",c.file),min:Vec3::from_array(c.bounds.min)*0.01-Vec3::new(75.,0.,75.),max:Vec3::from_array(c.bounds.max)*0.01-Vec3::new(75.,0.,75.),scene:None,spawned:false,required:false}).collect()}
pub fn setup(w: &mut World) {
    let initial:crate::Input=serde_json::from_str(&crate::input_json()).unwrap_or_default();
    if initial.arena==1 {load_aram(w,1);return;}
    load_rift(w);
}
fn load_rift(w:&mut World){
    let nav = Arc::new(
        serde_json::from_str(include_str!("../dist/assets/rift/navigation.json"))
            .expect("validated Rift navigation"),
    );
    let index: Index = serde_json::from_str(include_str!("../dist/assets/rift/stream-index.json"))
        .expect("validated Rift map");
    let props: Structures =
        serde_json::from_str(include_str!("../dist/assets/rift/structures.json"))
            .expect("original building placements");
    let structures = props
        .instances
        .iter()
        .filter_map(|p| {
            props.models.get(&p.model).map(|m| {
                let tr=Transform::from_matrix(Mat4::from_cols_array(&p.original_matrix_column_major));
                let pos=tr.translation*0.01-Vec3::new(75.,0.,75.);
                Prop{file:format!("rift/{}",m.file),tr,min:pos-Vec3::splat(12.),max:pos+Vec3::splat(12.),scene:None,spawned:false,required:false}
            })
        })
        .collect();
    w.insert_resource(Rift {
        arena:0,
        nav,
        cells:cells(index,"rift"),
        structures,
        root:None,streaming_started:false,menu_frames:0,camera_mode:255,camera_settle:0,
    });
}
pub fn select(w:&mut World,arena:usize){
    if w.resource::<Rift>().arena==arena{return;}
    if arena==0{load_rift(w);return;}
    load_aram(w,arena);
}
fn load_aram(w:&mut World,arena:usize){
    let (folder,index,nav)=if arena==1{("howling-abyss",include_str!("../dist/assets/maps/howling-abyss/stream-index.json"),include_str!("../dist/assets/maps/howling-abyss/navigation.json"))}else{("butchers-bridge",include_str!("../source-assets/unreleased-maps/butchers-bridge/map-index.json"),include_str!("../source-assets/unreleased-maps/butchers-bridge/navigation.json"))};
    let index:Index=serde_json::from_str(index).expect("validated ARAM index");
    let nav=Arc::new(serde_json::from_str(nav).expect("validated ARAM navigation"));
    w.insert_resource(Rift{arena,nav,cells:cells(index,&format!("maps/{folder}")),structures:vec![],root:None,streaming_started:false,menu_frames:0,camera_mode:255,camera_settle:0});
}
pub fn spawn(w: &mut World) -> Entity {
    let root = w
        .spawn(Transform::from_translation(Vec3::new(-75., 0., -75.)).with_scale(Vec3::splat(0.01)))
        .id();
    {let mut r=w.resource_mut::<Rift>();r.root=Some(root);r.streaming_started=false;
     for c in &mut r.cells{c.spawned=false;}for p in &mut r.structures{p.spawned=false;}}
    if w.resource::<Rift>().arena==2 {
        let scene=w.resource::<AssetServer>().load("maps/magma/magma-lava.glb#Scene0");
        // Convert the world-unit lava plane to the terrain parent coordinate system.
        let e=w.spawn((SceneRoot(scene),Transform::from_translation(Vec3::new(5528.4114,-584.715,5543.991)).with_scale(Vec3::splat(100.)))).id();
        w.entity_mut(root).add_child(e);
    }
    root
}
pub fn stream(w:&mut World,g:&crate::Game){
    let Some(camera)=g.camera else{return;};
    let Some(tr)=w.get::<Transform>(camera) else{return;};
    let Some(projection)=w.get::<Projection>(camera) else{return;};
    let clip=projection.get_clip_from_view()*tr.to_matrix().inverse();
    let mut r=w.remove_resource::<Rift>().unwrap();
    // Start is sent with the last lobby input. Wait for the browser bridge to
    // publish the gameplay camera before choosing its visible dependencies.
    // Otherwise one low-angle lobby frame downloads both distant bases.
    if r.camera_mode!=g.mode {r.camera_mode=g.mode;r.camera_settle=3;}
    if r.camera_settle>0 {r.camera_settle-=1;w.insert_resource(r);return;}
    // A queued early Start reaches the engine on its first published state.
    // Give it a few ticks before requesting an unrelated lobby camera region.
    if !r.streaming_started&&g.mode==0&&r.menu_frames<12{r.menu_frames+=1;w.insert_resource(r);return;}
    let Some(root)=r.root else{w.insert_resource(r);return;};
    let server=w.resource::<AssetServer>().clone();
    // Request on-screen dependencies first; off-screen prefetch cannot queue
    // ahead of the visible scene. Retain loaded cells for later retries.
    for c in &mut r.cells{c.required=crate::streaming_rules::in_view(c.min,c.max,clip,2.)||crate::streaming_rules::near(c.min,c.max,g.pos,12.);}
    for p in &mut r.structures{p.required=crate::streaming_rules::in_view(p.min,p.max,clip,2.)||crate::streaming_rules::near(p.min,p.max,g.pos,12.);}
    let ready=r.cells.iter().filter(|c|c.required).all(|c|c.scene.as_ref().is_some_and(|s|server.is_loaded_with_dependencies(s.id())))
        &&r.structures.iter().filter(|p|p.required).all(|p|p.scene.as_ref().is_some_and(|s|server.is_loaded_with_dependencies(s.id())));
    let ahead=if g.mode==0{crate::dodge::center(g)}else if let Some(d)=g.drill.as_ref().filter(|d|d.phase==0){d.objective}else{g.pos+g.velocity*4.};
    // Only one speculative cell at a time. A burst of off-screen GLBs used
    // to fill the shared download queue ahead of the player's next footstep.
    let prefetch=ready&&g.model_ready&&crate::training::effects_ready(w,g)&&crate::dodge::ready(w,g)
        &&!r.cells.iter().any(|c|c.scene.as_ref().is_some_and(|s|!server.is_loaded_with_dependencies(s.id())))
        &&!r.structures.iter().any(|c|c.scene.as_ref().is_some_and(|s|!server.is_loaded_with_dependencies(s.id())));
    let next_cell=if prefetch{r.cells.iter().enumerate().filter(|(_,c)|c.scene.is_none()&&(crate::streaming_rules::in_view(c.min,c.max,clip,9.)||crate::streaming_rules::near(c.min,c.max,ahead,24.)))
        .min_by(|(_,a),(_,b)|((a.min+a.max)*0.5-ahead).length_squared().total_cmp(&((b.min+b.max)*0.5-ahead).length_squared())).map(|(i,_)|i)}else{None};
    let next_prop=if prefetch&&next_cell.is_none(){r.structures.iter().position(|p|p.scene.is_none()&&(crate::streaming_rules::in_view(p.min,p.max,clip,9.)||crate::streaming_rules::near(p.min,p.max,ahead,24.)))}else{None};
    for (i,c) in r.cells.iter_mut().enumerate(){
        if c.required || next_cell==Some(i){
            if c.scene.is_none(){c.scene=Some(server.load(format!("{}#Scene0",c.file)));}
        }
        if !c.spawned {if let Some(scene)=c.scene.as_ref().filter(|s|server.is_loaded_with_dependencies(s.id())){let e=w.spawn((SceneRoot(scene.clone()),Transform::default())).id();w.entity_mut(root).add_child(e);c.spawned=true;}}
    }
    for (i,p) in r.structures.iter_mut().enumerate(){
        if p.required || next_prop==Some(i){
            if p.scene.is_none(){p.scene=Some(server.load(format!("{}#Scene0",p.file)));}
        }
        if !p.spawned {if let Some(scene)=p.scene.as_ref().filter(|s|server.is_loaded_with_dependencies(s.id())){let e=w.spawn((SceneRoot(scene.clone()),p.tr,Structure(server.load(p.file.clone())))).id();w.entity_mut(root).add_child(e);p.spawned=true;}}
    }
    r.streaming_started=true;w.insert_resource(r);
}
pub fn ready(w: &World) -> bool {
    let server = w.resource::<AssetServer>();
    let r = w.resource::<Rift>();
    r.streaming_started&&r.camera_settle==0&&r.cells.iter().filter(|c|c.required).all(|c|c.spawned&&c.scene.as_ref().is_some_and(|s|server.is_loaded_with_dependencies(s.id())))
        &&r.structures.iter().filter(|p|p.required).all(|p|p.spawned&&p.scene.as_ref().is_some_and(|s|server.is_loaded_with_dependencies(s.id())))
}
pub fn animate(w: &mut World) {
    let players: Vec<Entity> = w
        .query_filtered::<Entity, (With<AnimationPlayer>, Without<AnimatedStructure>, Without<NonStructureAnimation>)>()
        .iter(w)
        .collect();
    for id in players {
        let mut cursor = id;
        for _ in 0..24 {
            if let Some(building) = w.get::<Structure>(cursor) {
                let clip = w
                    .resource::<Assets<Gltf>>()
                    .get(&building.0)
                    .and_then(|g| g.animations.first().cloned());
                if let Some(clip) = clip {
                    let (graph, nodes) = AnimationGraph::from_clips([clip]);
                    let graph = w.resource_mut::<Assets<AnimationGraph>>().add(graph);
                    w.get_mut::<AnimationPlayer>(id)
                        .unwrap()
                        .play(nodes[0])
                        .repeat();
                    w.entity_mut(id)
                        .insert((AnimationGraphHandle(graph), AnimatedStructure));
                }
                break;
            }
            if let Some(parent) = w.get::<ChildOf>(cursor) {
                cursor = parent.parent();
            } else {
                w.entity_mut(id).insert(NonStructureAnimation);
                break;
            }
        }
    }
}

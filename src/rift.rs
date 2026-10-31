use bevy::gltf::Gltf;
use bevy::prelude::*;
use serde::Deserialize;
use std::sync::Arc;
pub use crate::navigation::Navigation;

#[derive(Resource)]
pub struct Rift {
    pub nav: Arc<Navigation>,
    pub arena: usize,
    scenes: Vec<Handle<Scene>>,
    structures: Vec<(Handle<Scene>, Handle<Gltf>, Transform)>,
}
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
}
pub fn setup(w: &mut World) {
    let nav = Arc::new(
        serde_json::from_str(include_str!("../dist/assets/rift/navigation.json"))
            .expect("validated Rift navigation"),
    );
    let index: Index = serde_json::from_str(include_str!("../dist/assets/rift/rift-index.json"))
        .expect("validated Rift map");
    let server = w.resource::<AssetServer>();
    let scenes = index
        .chunks
        .iter()
        .map(|c| server.load(format!("rift/{}#Scene0", c.file)))
        .collect();
    let props: Structures =
        serde_json::from_str(include_str!("../dist/assets/rift/structures.json"))
            .expect("original building placements");
    let structures = props
        .instances
        .iter()
        .filter_map(|p| {
            props.models.get(&p.model).map(|m| {
                (
                    server.load(format!("rift/{}#Scene0", m.file)),
                    server.load(format!("rift/{}", m.file)),
                    Transform::from_matrix(Mat4::from_cols_array(&p.original_matrix_column_major)),
                )
            })
        })
        .collect();
    w.insert_resource(Rift {
        arena:0,
        nav,
        scenes,
        structures,
    });
}
pub fn select(w:&mut World,arena:usize){
    if w.resource::<Rift>().arena==arena{return;}
    if arena==0{setup(w);return;}
    let (folder,index,nav)=if arena==1{("howling-abyss",include_str!("../dist/assets/maps/howling-abyss/map-index.json"),include_str!("../dist/assets/maps/howling-abyss/navigation.json"))}else{("butchers-bridge",include_str!("../source-assets/unreleased-maps/butchers-bridge/map-index.json"),include_str!("../source-assets/unreleased-maps/butchers-bridge/navigation.json"))};
    let index:Index=serde_json::from_str(index).expect("validated ARAM index");
    let nav=Arc::new(serde_json::from_str(nav).expect("validated ARAM navigation"));
    let server=w.resource::<AssetServer>();let scenes=index.chunks.iter().map(|c|server.load(format!("maps/{folder}/{}#Scene0",c.file))).collect();
    w.insert_resource(Rift{arena,nav,scenes,structures:vec![]});
}
pub fn spawn(w: &mut World) -> Entity {
    let scenes = w.resource::<Rift>().scenes.clone();
    let root = w
        .spawn(Transform::from_translation(Vec3::new(-75., 0., -75.)).with_scale(Vec3::splat(0.01)))
        .id();
    for scene in scenes {
        let e = w.spawn((SceneRoot(scene), Transform::default())).id();
        w.entity_mut(root).add_child(e);
    }
    let structures = w.resource::<Rift>().structures.clone();
    for (scene, gltf, tr) in structures {
        let e = w.spawn((SceneRoot(scene), tr, Structure(gltf))).id();
        w.entity_mut(root).add_child(e);
    }
    if w.resource::<Rift>().arena==2 {
        let scene=w.resource::<AssetServer>().load("maps/magma/magma-lava.glb#Scene0");
        // Convert the world-unit lava plane to the terrain parent coordinate system.
        let e=w.spawn((SceneRoot(scene),Transform::from_translation(Vec3::new(5528.4114,-584.715,5543.991)).with_scale(Vec3::splat(100.)))).id();
        w.entity_mut(root).add_child(e);
    }
    root
}
pub fn ready(w: &World) -> bool {
    let server = w.resource::<AssetServer>();
    let r = w.resource::<Rift>();
    r.scenes
        .iter()
        .all(|s| server.is_loaded_with_dependencies(s.id()))
        && r.structures
            .iter()
            .all(|(s, _, _)| server.is_loaded_with_dependencies(s.id()))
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

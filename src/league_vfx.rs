//! Original client effect recipes. Spatial units are converted once from League
//! centimetres; original textures, curves, atlas frames and meshes are retained.
use bevy::{
    asset::RenderAssetUsages,
    gltf::Gltf,
    mesh::{Indices, PrimitiveTopology},
};
use bevy::{
    light::{NotShadowCaster, NotShadowReceiver},
    camera::visibility::NoFrustumCulling,
    image::{ImageLoaderSettings,ImageSampler,ImageSamplerDescriptor,ImageAddressMode},
    prelude::*,
};
use serde::Deserialize;
use crate::vfx_material::{VfxMaterial,VfxUniform};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Recipe {
    texture: String,
    shader: serde_json::Value,
    random_ranges: HashMap<String,Vec<Probability>>,
    league_y_up: bool,
    flight_frame: bool,
    beam_length: f32,
    reverse_mesh: bool,
    windwall: bool,
    disabled: bool,
    uv_scroll: [f32;2],
    primitive: String,
    mesh: Option<String>,
    source_blend_mode: u8,
    mesh_animated: bool,
    rate: f32,
    lifetime: f32,
    emitter_duration: Option<f32>,
    delay: f32,
    single: bool,
    size: [f32; 3],
    scale: [f32; 3],
    color: [f32; 4],
    birth_color: [f32; 4],
    velocity: [f32; 3],
    acceleration: [f32; 3],
    rotation: [f32; 3],
    angular_velocity: [f32; 3],
    offset: [f32; 3],
    shape_offset: [f32; 3],
    atlas: [f32; 2],
    frames: u32,
    fps: Option<f32>,
    start_frame: f32,
    random_frame: bool,
    ground: bool,
    uniform_scale: bool,
    local: bool,
    binding: f32,
    emission_mode: String,
    burst_count: usize,
    continuous: bool,
    bound_to_phase: bool,
    scale_times: Vec<f32>,
    scale_values: Vec<[f32; 3]>,
    color_times: Vec<f32>,
    color_values: Vec<[f32; 4]>,
    binding_times: Vec<f32>,
    binding_values: Vec<f32>,
    birth_color_times: Vec<f32>,
    birth_color_values: Vec<[f32; 4]>,
}
#[derive(Clone,Deserialize,Default)]
#[serde(default,rename_all="camelCase")]
struct Probability{key_times:Vec<f32>,key_values:Vec<f32>}
fn sample_table(table:&Probability,u:f32)->f32 {crate::vfx_curves::scalar(&table.key_times,&table.key_values,1.,u)}
fn randomized<const N:usize>(r:&Recipe,field:&str,value:[f32;N],u:[f32;N])->[f32;N]{std::array::from_fn(|i|value[i]*r.random_ranges.get(field).and_then(|tables|tables.get(i)).map(|t|sample_table(t,u[i])).unwrap_or(1.))}
// Original shaders multiply authored values before their output gamma conversion.
// Raw UNORM input is an adapter assumption; DDS SRV flags are not in the BIN.
fn texture(server:&AssetServer,path:String)->Handle<Image>{server.load_with_settings(path,|s:&mut ImageLoaderSettings|{s.is_srgb=false;s.sampler=ImageSampler::Descriptor(ImageSamplerDescriptor{address_mode_u:ImageAddressMode::Repeat,address_mode_v:ImageAddressMode::Repeat,..default()});})}
#[derive(Deserialize)]
struct Manifest {
    champions: HashMap<String, HashMap<String, HashMap<String, Vec<Recipe>>>>,
}
struct Asset {
    recipe: Arc<Recipe>,
    texture: Handle<Image>,
    mesh: Handle<Mesh>,
    gltf: Option<Handle<Gltf>>,
    multiply: Option<Handle<Image>>,
    erosion: Option<Handle<Image>>,
    palette: Option<Handle<Image>>,
    gradient: Option<Handle<Image>>,
}
#[derive(Resource)]
struct Bank {
    manifest: Manifest,
    quad: Handle<Mesh>,
    requested: [[bool;5];21],
    warmed: std::collections::HashSet<u8>,
    review_layer: u8,
    assets: Vec<Asset>,
    groups: HashMap<(usize, usize, String), Vec<usize>>,
    materials: HashMap<(usize, u8, u32,u8), Handle<VfxMaterial>>,
    solids: HashMap<(usize,u8,u8),Handle<StandardMaterial>>,
    solid_textures: HashMap<AssetId<Image>,Handle<Image>>,
    solid_meshes: HashMap<AssetId<Mesh>,Handle<Mesh>>,
    seed: u32,
}
#[derive(Component,Clone,Copy)]
struct Emitter {
    id: usize,
    pos: Vec3,
    dir: Vec3,
    follow: Option<Entity>,
    age: f32,
    acc: f32,
    first: bool,
    offset: Vec3,
    duration: f32,
}
#[derive(Component,Clone,Copy)]
struct Particle {
    id: usize,
    age: f32,
    life: f32,
    pos: Vec3,
    vel: Vec3,
    dir: Vec3,
    follow: Option<Entity>,
    offset: Vec3,
    frame: u32,
    birth_step: u8,
    size: Vec3,
    rotation: Vec3,
    anchor: Vec3,
}
#[derive(Component)]
struct Trail {
    id: usize,
    follow: Entity,
    points: Vec<(Vec3, f32)>,
    clock: f32,
    duration:f32,
    mesh: Handle<Mesh>,
    offset: Vec3,
}
#[derive(Component, Clone)]
struct EffectRig {
    graph: Handle<AnimationGraph>,
    node: AnimationNodeIndex,
}
#[derive(Component)]
struct RigStarted;
#[derive(Component)]
struct RigMaterial(Entity);
#[derive(Component)]
struct EffectMeshChecked;
#[derive(Component)]
struct EffectPlayerChecked;
fn curve<const N: usize>(
    times: &[f32],
    values: &[[f32; N]],
    fallback: [f32; N],
    t: f32,
) -> [f32; N] {
    if values.is_empty() || times.len() != values.len() {
        return fallback;
    }
    let b = times.partition_point(|x| *x < t).min(times.len() - 1);
    if b == 0 {
        return values[0];
    }
    let a = b - 1;
    let f = ((t - times[a]) / (times[b] - times[a]).max(0.00001)).clamp(0., 1.);
    std::array::from_fn(|i| values[a][i] + (values[b][i] - values[a][i]) * f)
}
fn rand(w: &mut World) -> f32 {
    let mut b = w.resource_mut::<Bank>();
    b.seed ^= b.seed << 13;
    b.seed ^= b.seed >> 17;
    b.seed ^= b.seed << 5;
    b.seed as f32 / u32::MAX as f32
}
pub fn setup(w: &mut World) {
    let manifest: Manifest = serde_json::from_str(include_str!(
        "../source-assets/runtime-recipes.json"
    ))
    .expect("validated League recipes");
    let quad = w.resource_mut::<Assets<Mesh>>().add(Rectangle::new(1., 1.));
    let bank = Bank {
        manifest, quad, requested:[[false;5];21], warmed:Default::default(),
        review_layer: 0,
        assets: vec![],
        groups: HashMap::new(),
        materials: HashMap::new(),
        solids: HashMap::new(),
        solid_textures: HashMap::new(),
        solid_meshes: HashMap::new(),
        seed: 789131,
    };
    w.insert_resource(bank);
}
/// Idempotent, demand-driven loading. Asset handles stay alive across retries.
pub fn request(w:&mut World,champ:usize) {
    for slot in 0..5 {request_slot(w,champ,slot);}
}
/// Enemy casters only need the spells in this encounter, not their full kit.
pub fn request_slot(w:&mut World,champ:usize,slot:usize) {
    const NAMES:[&str;21]=["Jinx", "Vi", "Ekko", "Caitlyn", "Jayce", "Viktor", "Yasuo", "Riven", "Ahri", "Nidalee", "Sylas", "Summoner", "Lux", "Morgana", "Ashe", "Ezreal", "Briar", "Sion", "Blitzcrank", "Xerath", "Veigar"];
    if champ>=NAMES.len() || slot>=5 || w.resource::<Bank>().requested[champ][slot]{return;}
    let mut bank=w.remove_resource::<Bank>().unwrap();
    bank.requested[champ][slot]=true;
    let quad=bank.quad.clone();
    if let Some(spells) = bank.manifest.champions.get(NAMES[champ]).cloned() {
            for (k, key) in ["Q", "W", "E", "R", "BA"].iter().enumerate() {
                if k!=slot {continue;}
                if let Some(phases) = spells.get(*key) {
                    for (phase, recipes) in phases {
                        let mut ids = vec![];
                        for recipe in recipes {
                            if recipe.texture.is_empty() || recipe.disabled {
                                continue;
                            }
                            let id = bank.assets.len();
                            let server = w.resource::<AssetServer>();
                            bank.assets.push(Asset {
                                recipe: Arc::new(recipe.clone()),
                                texture: texture(server,recipe.texture.clone()),
                                multiply:recipe.shader.pointer("/multiply/texture").and_then(|v|v.as_str()).map(|p|texture(server,p.into())),
                                erosion:recipe.shader.pointer("/erosion/texture").and_then(|v|v.as_str()).map(|p|texture(server,p.into())),
                                palette:recipe.shader.pointer("/colorLookup/texture").and_then(|v|v.as_str()).map(|p|texture(server,p.into())),
                                gradient:recipe.shader.pointer("/palette/texture").and_then(|v|v.as_str()).map(|p|texture(server,p.into())),
                                mesh: recipe
                                    .mesh
                                    .as_ref()
                                    .map(|p| server.load(format!("{p}#Mesh0/Primitive0")))
                                    .unwrap_or_else(|| quad.clone()),
                                gltf: if recipe.mesh_animated {
                                    recipe.mesh.as_ref().map(|p| server.load(p.clone()))
                                } else {
                                    None
                                },
                            });
                            ids.push(id);
                        }
                        bank.groups.insert((champ, k, phase.clone()), ids);
                    }
                }
            }
        }
    w.insert_resource(bank);
    // Pre-create representative blend pipelines while the menu is visible.
    let mut warmed = w.resource::<Bank>().warmed.clone();
    let ids: Vec<usize> = w
        .resource::<Bank>()
        .assets
        .iter()
        .enumerate()
        .filter(|(_, a)| a.recipe.mesh.is_none())
        .filter(|(_, a)| warmed.insert(a.recipe.source_blend_mode))
        .map(|(i, _)| i)
        .collect();
    w.resource_mut::<Bank>().warmed=warmed;
    for id in ids {
        let mat = material(w, id, 16, 0, 8);
        let mesh = w.resource::<Bank>().assets[id].mesh.clone();
        w.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::from_xyz(0., 0.55, 0.).with_scale(Vec3::splat(0.001)),
            NotShadowCaster,
            NotShadowReceiver,
            NoFrustumCulling,
        ));
    }
}
pub fn ready(w: &World, champ: usize) -> bool {
    (0..5).all(|slot|ready_slot(w,champ,slot))
}
pub fn ready_slot(w: &World, champ: usize, slot:usize) -> bool {
    let b = w.resource::<Bank>();
    if !b.requested.get(champ).and_then(|slots|slots.get(slot)).copied().unwrap_or(false){return false;}
    b.groups
        .iter()
        .filter(|((c, s, _), _)| *c == champ && *s==slot)
        .flat_map(|(_, v)| v)
        .all(|i| {
            w.resource::<Assets<Image>>()
                .contains(b.assets[*i].texture.id())
                && [&b.assets[*i].multiply,&b.assets[*i].erosion,&b.assets[*i].palette,&b.assets[*i].gradient].into_iter().flatten().all(|h|w.resource::<Assets<Image>>().contains(h.id()))
                && w.resource::<Assets<Mesh>>()
                    .contains(b.assets[*i].mesh.id())
                && b.assets[*i].gltf.as_ref().is_none_or(|h|w.resource::<AssetServer>().is_loaded_with_dependencies(h.id()))
        })
}
fn material(w:&mut World,id:usize,step:u8,frame:u32,birth_step:u8)->Handle<VfxMaterial>{
    let key=(id,step,frame,birth_step);if let Some(m)=w.resource::<Bank>().materials.get(&key){return m.clone();}
    let a=&w.resource::<Bank>().assets[id];let r=&a.recipe;let t=step as f32/31.;let birth_t=birth_step as f32/15.;
    let c=Vec4::from_array(curve(&r.color_times,&r.color_values,r.color,t));
    let birth=Vec4::from_array(curve(&r.birth_color_times,&r.birth_color_values,r.birth_color,birth_t));
    let num=|p:&str,f:f32|r.shader.pointer(p).and_then(|v|v.as_f64()).map(|v|v as f32).unwrap_or(f);
    let cols=r.atlas[0].max(0.01);let rows=r.atlas[1].max(0.01);let age=t*r.lifetime;
    let mut color=if r.primitive=="ribbon" {Vec4::ONE}else{c*birth};
    // Transparent original masks keep their authored RGB and alpha; additive
    // sources use their actual ONE or SRC_ALPHA blend rather than premultiplication.
    color.w=color.w.clamp(0.,1.);
    let uv=Vec4::new(1./cols,1./rows,(frame as f32%cols)/cols+r.uv_scroll[0]*age,((frame as f32/cols).floor()%rows)/rows+r.uv_scroll[1]*age);
    let drive=r.shader.pointer("/erosion/drive");let mut erosion_drive=num("/erosion/drive/constant",0.);
    if let Some(d)=drive{if let (Some(ts),Some(vs))=(d["times"].as_array(),d["values"].as_array()){let ts=ts.iter().map(|x|x.as_f64().unwrap_or(0.)as f32).collect::<Vec<_>>();let vs=vs.iter().map(|x|[x.as_f64().unwrap_or(0.)as f32]).collect::<Vec<_>>();erosion_drive=curve(&ts,&vs,[erosion_drive],t)[0];}}
    let m=VfxMaterial{params:VfxUniform{color,uv,
        multiply_uv:Vec4::new(1.,1.,num("/multiply/data/birthUvScrollRateMult/constantValue/0",0.)*age,num("/multiply/data/birthUvScrollRateMult/constantValue/1",0.)*age),
        flags:Vec4::new(f32::from(a.multiply.is_some()),f32::from(a.erosion.is_some()),f32::from(a.palette.is_some()),f32::from(a.gradient.is_some())),
        erosion:Vec4::new(erosion_drive,num("/erosion/featherIn",0.1).max(0.01),0.,0.),
        mixer:Vec4::new(num("/erosion/channelMixer/0",1.),num("/erosion/channelMixer/1",0.),num("/erosion/channelMixer/2",0.),num("/erosion/channelMixer/3",0.)),
        // Lifetime lookup X and fixed Y are approximations until the original vertex enum is decoded.
        lookup:Vec4::new(t*num("/colorLookup/scales/0",1.)+num("/colorLookup/offsets/0",0.),0.5,f32::from(r.mesh.is_some()),f32::from(r.source_blend_mode==2)),
        // Palette row packing and omitted defaults are adapter assumptions;
        // RGB replacement / alpha preservation follows the original pixel shader.
        palette_select:Vec4::new((num("/palette/data/paletteSelector/constantValue/0",0.)+0.5)/num("/palette/data/paletteCount",1.).max(1.),0.,num("/palette/data/paletteSelector/constantValue/1",0.),num("/palette/data/paletteSelector/constantValue/2",0.)),
        palette_mix:Vec4::new(num("/palette/data/palleteSrcMixColor/constantValue/0",1.),num("/palette/data/palleteSrcMixColor/constantValue/1",0.),num("/palette/data/palleteSrcMixColor/constantValue/2",0.),num("/palette/data/palleteSrcMixColor/constantValue/3",0.))},
        texture:a.texture.clone(),multiply:a.multiply.clone(),erosion:a.erosion.clone(),palette:a.palette.clone(),gradient:a.gradient.clone(),blend:r.source_blend_mode};
    let h=w.resource_mut::<Assets<VfxMaterial>>().add(m);w.resource_mut::<Bank>().materials.insert(key,h.clone());h
}
fn solid_material(w:&mut World,id:usize,step:u8,birth_step:u8)->Handle<StandardMaterial>{
    let key=(id,step,birth_step);
    if let Some(h)=w.resource::<Bank>().solids.get(&key){return h.clone();}
    let a=&w.resource::<Bank>().assets[id];let r=&a.recipe;
    let c=Vec4::from_array(curve(&r.color_times,&r.color_values,r.color,step as f32/31.))*Vec4::from_array(curve(&r.birth_color_times,&r.birth_color_values,r.birth_color,birth_step as f32/15.));
    let source=a.texture.clone();
    let texture=if let Some(h)=w.resource::<Bank>().solid_textures.get(&source.id()){h.clone()}else{
        let Some(mut image)=w.resource::<Assets<Image>>().get(&source).cloned() else{return Handle::default();};
        image.texture_descriptor.format=image.texture_descriptor.format.add_srgb_suffix();
        let h=w.resource_mut::<Assets<Image>>().add(image);w.resource_mut::<Bank>().solid_textures.insert(source.id(),h.clone());h
    };
    let m=StandardMaterial {base_color:Color::srgb(c.x,c.y,c.z),base_color_texture:Some(texture),unlit:true,cull_mode:None,alpha_mode:AlphaMode::Opaque,..default()};
    let h=w.resource_mut::<Assets<StandardMaterial>>().add(m);w.resource_mut::<Bank>().solids.insert(key,h.clone());h
}
fn solid_mesh(w:&mut World,source:&Handle<Mesh>)->Handle<Mesh>{
    if let Some(h)=w.resource::<Bank>().solid_meshes.get(&source.id()){return h.clone();}
    let Some(mesh)=w.resource::<Assets<Mesh>>().get(source) else{return source.clone();};
    if mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_none(){return source.clone();}
    // SCB RGB is auxiliary effect data, not a material tint. Keep original
    // geometry, UVs and skin weights; use the emitter colour and texture.
    let mut mesh=mesh.clone();mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR);
    let h=w.resource_mut::<Assets<Mesh>>().add(mesh);w.resource_mut::<Bank>().solid_meshes.insert(source.id(),h.clone());h
}
pub fn emit(
    w: &mut World,
    champ: usize,
    k: usize,
    phase: &str,
    pos: Vec3,
    dir: Vec3,
    follow: Option<Entity>,
    duration: f32,
) {
    let ids = w
        .resource::<Bank>()
        .groups
        .get(&(champ, k, phase.into()))
        .cloned()
        .unwrap_or_default();
    for id in ids {
        let bank=w.resource::<Bank>();let recipe=&bank.assets[id].recipe;
        let visible=match bank.review_layer {1=>recipe.mesh.is_some(),2=>recipe.mesh.is_none()&&recipe.primitive!="ribbon",3=>recipe.primitive=="ribbon",4=>recipe.mesh_animated,5=>recipe.mesh.is_some()&&!recipe.mesh_animated,_=>true};
        if !visible {continue;}
        if w.resource::<Bank>().assets[id].recipe.primitive == "ribbon" {
            if let Some(follow) = follow {
                let mesh = w.resource_mut::<Assets<Mesh>>().add(Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
                ));
                let mat = material(w, id, 12, 0, 8);
                w.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(mat),
                    Transform::default(),
                    NotShadowCaster,
                    NotShadowReceiver,
            NoFrustumCulling,
                    Trail {
                        id,
                        follow,
                        points: vec![(pos, 0.)],
                        clock: 0.,
                        duration:duration.max(0.05),
                        mesh,
                        offset:w.get::<Transform>(follow).map(|t|pos-t.translation).unwrap_or(Vec3::ZERO)
                            + if w.resource::<Bank>().assets[id].recipe.flight_frame {
                                let r=&w.resource::<Bank>().assets[id].recipe;
                                crate::projectile_visuals::flight_frame(dir)*(Vec3::from_array(r.offset)+Vec3::from_array(r.shape_offset))*0.01
                            } else {Vec3::ZERO},
                    },
                ));
                continue;
            }
        }
        w.spawn(Emitter {
            id,
            pos,
            dir,
            follow,
            age: 0.,
            acc: 0.,
            first: true,
            offset:follow.and_then(|e|w.get::<Transform>(e)).map(|t|pos-t.translation).unwrap_or(Vec3::ZERO),
            duration,
        });
    }
}
pub fn review_layer(w:&mut World,layer:u8){
    w.resource_mut::<Bank>().review_layer=layer;
    let cameras=w.query_filtered::<Entity,With<Camera3d>>().iter(w).collect::<Vec<_>>();
    for camera in cameras {
        if layer==6 {w.entity_mut(camera).remove::<bevy::post_process::bloom::Bloom>();}
        else {w.entity_mut(camera).insert(bevy::post_process::bloom::Bloom {intensity:0.12,..bevy::post_process::bloom::Bloom::NATURAL});}
    }
}
fn spawn_particle(w: &mut World, id: usize, pos: Vec3, dir: Vec3, follow: Option<Entity>,birth_step:u8) {
    let r = w.resource::<Bank>().assets[id].recipe.clone();
    let rot = if r.flight_frame {crate::projectile_visuals::flight_frame(dir)}else if r.league_y_up {Quat::from_rotation_y(dir.x.atan2(dir.z))}else{Quat::from_rotation_arc(Vec3::Y, dir.normalize_or_zero())};
    let spread = Vec3::from_array(r.shape_offset) * 0.01;
    let mut offset = rot * (Vec3::from_array(r.offset) * 0.01 + spread);
    if r.windwall && r.primitive=="oriented" {offset.y=0.04;}
    let size=Vec3::from_array(randomized(&r,"birthScale0",r.size,[rand(w),rand(w),rand(w)]));
    let rotation=Vec3::from_array(randomized(&r,"birthRotation0",r.rotation,[rand(w),rand(w),rand(w)]));
    let velocity=randomized(&r,"birthVelocity",r.velocity,[rand(w),rand(w),rand(w)]);
    let life=randomized(&r,"particleLifetime",[r.lifetime],[rand(w)])[0];
    let frame = if r.random_frame {
        (rand(w)
            * (r.atlas[0].floor() * r.atlas[1].floor())
                .max(r.frames as f32)
                .max(1.)) as u32
    } else {
        r.start_frame as u32
    };
    let mat = material(w, id, 0, frame, birth_step);
    let source_mesh = w.resource::<Bank>().assets[id].mesh.clone();
    let mesh=if r.source_blend_mode==3 {solid_mesh(w,&source_mesh)}else{source_mesh};
    let follow = if r.binding > if r.flight_frame {0.}else{0.5} || r.local {
        follow
    } else {
        None
    };
    let gltf = w.resource::<Bank>().assets[id].gltf.clone();
    let scene = gltf
        .and_then(|h| w.resource::<Assets<Gltf>>().get(&h))
        .and_then(|g| Some((g.scenes.first()?.clone(), g.animations.first()?.clone())));
    // Never submit joint-weighted geometry without its skin and joint hierarchy.
    if r.mesh_animated && scene.is_none() {return;}
    let entity = w
        .spawn((
            MeshMaterial3d(mat),
            Transform::from_translation(pos + offset),
            NotShadowCaster,
            NotShadowReceiver,
            NoFrustumCulling,
            Particle {
                id,
                age: 0.,
                life: life.clamp(0.025,if follow.is_some(){1200.}else{8.}),
                pos: pos + offset,
                vel: rot * Vec3::from_array(velocity) * 0.01,
                dir,
                follow,
                offset:follow.and_then(|e|w.get::<Transform>(e)).map(|tr|pos+offset-tr.translation).unwrap_or(offset),
                frame,birth_step,size,rotation,anchor:follow.and_then(|e|w.get::<Transform>(e)).map(|t|t.translation).unwrap_or(pos),
            },
        ))
        .id();
    if r.source_blend_mode==3{let solid=solid_material(w,id,0,birth_step);w.entity_mut(entity).remove::<MeshMaterial3d<VfxMaterial>>().insert(MeshMaterial3d(solid));}
    if let Some((scene, clip)) = scene {
        let (graph, nodes) = AnimationGraph::from_clips([clip]);
        let graph = w.resource_mut::<Assets<AnimationGraph>>().add(graph);
        w.entity_mut(entity).insert((
            SceneRoot(scene),
            EffectRig {
                graph,
                node: nodes[0],
            },
        ));
    } else {
        w.entity_mut(entity).insert(Mesh3d(mesh));
    }
}
pub fn clear(w: &mut World) {
    // Reuse identical GPU materials on retry. Bound retained curve/atlas variants
    // instead of rebuilding every material after every short training attempt.
    if let Some(mut bank)=w.get_resource_mut::<Bank>(){if bank.materials.len()>8192{bank.materials.clear();}if bank.solids.len()>2048{bank.solids.clear();}}
    let ids: Vec<Entity> = w
        .query_filtered::<Entity, Or<(With<Emitter>, With<Particle>, With<Trail>)>>()
        .iter(w)
        .collect();
    for e in ids {
        w.entity_mut(e).despawn();
    }
}
pub fn diagnostics(w:&World)->serde_json::Value{
 let b=w.resource::<Bank>();
 serde_json::json!({"requestedChampions":b.requested.iter().filter(|v|v.iter().any(|r|*r)).count(),"effectAssets":b.assets.len(),"cachedMaterials":b.materials.len()+b.solids.len()})
}
pub fn stop_bound(w: &mut World, parent: Entity) {
    let emitters:Vec<_>=w.query::<(Entity,&Emitter)>().iter(w).filter(|(_,e)|e.follow==Some(parent)).map(|(id,_)|id).collect();
    for id in emitters{w.entity_mut(id).despawn();}
    for mut trail in w.query::<&mut Trail>().iter_mut(w){if trail.follow==parent{trail.duration=trail.clock;}}
    let ids: Vec<Entity> = w
        .query::<(Entity, &Particle)>()
        .iter(w)
        .filter(|(_, p)| p.follow == Some(parent))
        .map(|(e, _)| e)
        .collect();
    for e in ids {
        w.entity_mut(e).despawn();
    }
}
pub fn stop_phase(w:&mut World,champ:usize,slot:usize,phase:&str,parent:Entity){
    let ids=w.resource::<Bank>().groups.get(&(champ,slot,phase.into())).cloned().unwrap_or_default();
    let emitters=w.query::<(Entity,&Emitter)>().iter(w).filter(|(_,e)|e.follow==Some(parent)&&ids.contains(&e.id)).map(|(e,_)|e).collect::<Vec<_>>();
    let particles=w.query::<(Entity,&Particle)>().iter(w).filter(|(_,p)|p.follow==Some(parent)&&ids.contains(&p.id)).map(|(e,_)|e).collect::<Vec<_>>();
    for e in emitters.into_iter().chain(particles){w.entity_mut(e).despawn();}
    for mut trail in w.query::<&mut Trail>().iter_mut(w){if trail.follow==parent&&ids.contains(&trail.id){trail.duration=trail.clock;}}
}
pub fn update(w: &mut World) {
    let g = w.resource::<crate::Game>();
    if !matches!(g.mode, 0 | 1) || g.resume_remaining>0. {
        return;
    }
    let camera = g
        .camera
        .and_then(|e| w.get::<Transform>(e))
        .map(|t| t.rotation)
        .unwrap_or_default();
    let dt = w.resource::<Time>().delta_secs().min(0.05);
    let mut budget =
        1400usize.saturating_sub(w.query_filtered::<Entity, With<Particle>>().iter(w).count());
    let recipes: Vec<_> = w
        .resource::<Bank>()
        .assets
        .iter()
        .map(|a| a.recipe.clone())
        .collect();
    let rig_children: Vec<Entity> = w
        .query_filtered::<Entity, (With<Mesh3d>, Without<EffectMeshChecked>, Without<Particle>)>()
        .iter(w)
        .collect();
    for entity in rig_children {
        let mut cursor = entity;
        for _ in 0..24 {
            if w.get::<EffectRig>(cursor).is_some() {
                w.entity_mut(entity).insert(RigMaterial(cursor));
                break;
            }
            if let Some(p) = w.get::<ChildOf>(cursor) {
                cursor = p.parent();
            } else {
                break;
            }
        }
        // Scene ownership is stable after spawning. Do not walk the entire
        // terrain/champion mesh hierarchy again on every rendered frame.
        w.entity_mut(entity).insert(EffectMeshChecked);
    }
    let players: Vec<Entity> = w
        .query_filtered::<Entity, (With<AnimationPlayer>, Without<EffectPlayerChecked>)>()
        .iter(w)
        .collect();
    for entity in players {
        let mut cursor = entity;
        for _ in 0..24 {
            if let Some(rig) = w.get::<EffectRig>(cursor).cloned() {
                if let Some(mut p) = w.get_mut::<AnimationPlayer>(entity) {
                    p.play(rig.node).repeat();
                }
                w.entity_mut(entity)
                    .insert((AnimationGraphHandle(rig.graph), RigStarted));
                break;
            }
            if let Some(p) = w.get::<ChildOf>(cursor) {
                cursor = p.parent();
            } else {
                break;
            }
        }
        w.entity_mut(entity).insert(EffectPlayerChecked);
    }
    let linked: Vec<_> = w
        .query::<(Entity, &RigMaterial)>()
        .iter(w)
        .map(|(e, m)| (e, m.0))
        .collect();
    for (e, owner) in linked {
        if let Some(p)=w.get::<Particle>(owner) {
            if recipes[p.id].source_blend_mode==3 {
                let (id,step,birth)=(p.id,((p.age/p.life).clamp(0.,1.)*31.)as u8,p.birth_step);
                let mat=solid_material(w,id,step,birth);
                if let Some(mesh)=w.get::<Mesh3d>(e).map(|m|m.0.clone()) {let mesh=solid_mesh(w,&mesh);w.entity_mut(e).insert(Mesh3d(mesh));}
                w.entity_mut(e).remove::<MeshMaterial3d<VfxMaterial>>().insert((MeshMaterial3d(mat),NotShadowCaster,NotShadowReceiver));
                continue;
            }
        }
        if let Some(mat) = w.get::<MeshMaterial3d<VfxMaterial>>(owner).cloned() {
            w.entity_mut(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(mat);
        }
    }
    let trails: Vec<Entity> = w.query_filtered::<Entity, With<Trail>>().iter(w).collect();
    for e in trails {
        let Some(mut trail) = w.entity_mut(e).take::<Trail>() else {
            continue;
        };
        trail.clock += dt;
        let r = &recipes[trail.id];
        if let Some(parent) = w.get::<Transform>(trail.follow).filter(|_|trail.clock<=trail.duration) {
            let p = parent.translation+trail.offset;
            if trail
                .points
                .last()
                .is_none_or(|(last, _)| last.distance(p) > 0.02)
            {
                let clock = trail.clock;
                trail.points.push((p, clock));
            }
        }
        trail
            .points
            .retain(|(_, t)| trail.clock - t < r.lifetime.clamp(0.08, 1.5));
        if trail.points.len() < 2 && (trail.clock>trail.duration || w.get::<Transform>(trail.follow).is_none()) {
            w.entity_mut(e).despawn();
            continue;
        }
        let mut vertices = vec![];
        let mut normals = vec![];
        let mut uv = vec![];
        let mut colors = vec![];
        let mut indices = vec![];
        for i in 0..trail.points.len() {
            let (p, time) = trail.points[i];
            let next = trail.points[(i + 1).min(trail.points.len() - 1)].0;
            let prev = trail.points[i.saturating_sub(1)].0;
            let direction = (next - prev).normalize_or_zero();
            let side = direction.cross(camera * Vec3::Z).normalize_or_zero();
            let age = ((trail.clock - time) / r.lifetime.max(0.08)).min(1.);
            let s = curve(&r.scale_times, &r.scale_values, r.scale, age);
            let width = (r.size[0] * s[0] * 0.005).abs().min(3.)*(1.-age).sqrt();
            for (sign, v) in [(-1., 0.), (1., 1.)] {
                vertices.push((p + side * width * sign).to_array());
                normals.push((camera * Vec3::Z).to_array());
                uv.push([i as f32 / (trail.points.len() - 1).max(1) as f32, v]);
                let color=Vec4::from_array(curve(&r.color_times,&r.color_values,r.color,age))*Vec4::from_array(r.birth_color);
                colors.push((color*Vec4::new(1.,1.,1.,1.-age)).to_array());
            }
            if i > 0 {
                let j = i as u32 * 2;
                indices.extend_from_slice(&[j - 2, j - 1, j, j, j - 1, j + 1]);
            }
        }
        if let Some(mesh) = w.resource_mut::<Assets<Mesh>>().get_mut(&trail.mesh) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
            mesh.insert_indices(Indices::U32(indices));
        }
        w.entity_mut(e).insert(trail);
    }
    let ids: Vec<Entity> = w
        .query_filtered::<Entity, With<Emitter>>()
        .iter(w)
        .collect();
    for id in ids {
        let Some(mut e) = w.get::<Emitter>(id).copied() else {
            continue;
        };
        let r = &recipes[e.id];
        e.age += dt;
        if let Some(parent) = e.follow {
            if let Some(t) = w.get::<Transform>(parent) {
                e.pos = t.translation + e.offset;
                e.dir = if w.get::<crate::OriginalModel>(parent).is_some() {
                    -t.rotation * Vec3::Z
                } else {
                    t.rotation * Vec3::Y
                };
            } else {
                w.entity_mut(id).despawn();
                continue;
            }
        }
        let duration = if r.continuous && e.duration > 0. {
            e.duration
        } else {
            r.emitter_duration
                .unwrap_or(0.4)
                .clamp(0.05, 2.)
                .min(if e.duration > 0. { e.duration } else { 2. })
        };
        if e.age < r.delay.min(1.) {
            w.entity_mut(id).insert(e);
            continue;
        }
        let burst = r.single;
        // Enrich small authored particles only. Do not duplicate mesh cores,
        // enlarge hit silhouettes, or raise the global 1,400-particle budget.
        let detail=if r.mesh.is_none()&&r.primitive!="ribbon"&&r.source_blend_mode!=2&&r.rate>=5. {1.25}else{1.};
        let count = if burst {
            if e.first {
                ((r.burst_count as f32*detail).ceil() as usize).clamp(1, 48)
            } else {
                0
            }
        } else if e.first {
            ((r.rate * 0.035).ceil() as usize).clamp(1, 4)
        } else {
            e.acc += dt
                * if r.primitive == "ribbon" {
                    30.
                } else {
                    (r.rate*detail).clamp(0., 160.)
                };
            let n = e.acc as usize;
            e.acc -= n as f32;
            n
        };
        for _ in 0..count.min(budget) {
            spawn_particle(w, e.id, e.pos, e.dir, e.follow,((e.age/duration.max(0.01)).clamp(0.,1.)*15.) as u8);
            budget = budget.saturating_sub(1);
        }
        e.first = false;
        if e.age > duration + r.delay.min(1.) || burst {
            w.entity_mut(id).despawn();
        } else {
            w.entity_mut(id).insert(e);
        }
    }
    let ids: Vec<Entity> = w
        .query_filtered::<Entity, With<Particle>>()
        .iter(w)
        .collect();
    for id in ids {
        // Keep the entity in its archetype while integrating it. Removing and
        // reinserting Particle used to move every live effect twice per frame.
        let Some(mut p) = w.get::<Particle>(id).copied() else {
            continue;
        };
        p.age += dt;
        if p.age >= p.life {
            w.entity_mut(id).despawn();
            continue;
        }
        let r = &recipes[p.id];
        let t = (p.age / p.life).clamp(0., 1.);
        if let Some(parent) = p.follow {
            if let Some(tr) = w.get::<Transform>(parent) {
                if r.flight_frame {
                    let weight=crate::vfx_curves::scalar(&r.binding_times,&r.binding_values,r.binding,t).clamp(0.,1.);
                    p.pos+=(tr.translation-p.anchor)*weight+p.vel*dt;
                    p.anchor=tr.translation;
                    p.vel+=crate::projectile_visuals::flight_frame(p.dir)*Vec3::from_array(r.acceleration)*dt*0.01;
                }else{p.pos = tr.translation + p.offset;}
                p.dir = if w.get::<crate::OriginalModel>(parent).is_some() {
                    -tr.rotation * Vec3::Z
                } else {
                    tr.rotation * Vec3::Y
                };
            } else {
                w.entity_mut(id).despawn();
                continue;
            }
        } else {
            p.pos += p.vel * dt;
            p.vel += if r.flight_frame {crate::projectile_visuals::flight_frame(p.dir)*Vec3::from_array(r.acceleration)*dt*0.01}else{Vec3::from_array(r.acceleration) * dt * 0.01};
        }
        let scale = Vec3::from_array(curve(&r.scale_times, &r.scale_values, r.scale, t));
        let size = p.size;
        let size = if r.uniform_scale {
            Vec3::splat(size.x)
        } else {
            size
        };
        let mut actual = if r.uniform_scale {
            Vec3::splat(size.x * scale.x * 0.01)
        } else {
            size * scale * 0.01
        };
        let euler = (p.rotation + Vec3::from_array(r.angular_velocity) * p.age)
            * std::f32::consts::PI
            / 180.;
        // Authored fixed-axis XYZ rotations: intrinsic XYZ reverses this order
        // and sends the positive-height Wind Wall mesh below the terrain.
        let original = Quat::from_euler(EulerRot::ZYX, euler.z, euler.y, euler.x);
        let axis = p.dir.normalize_or_zero();
        let normal = camera * Vec3::Z;
        let mut facing = (normal - axis * normal.dot(axis)).normalize_or_zero();
        if facing.length_squared() < 0.5 {
            facing = (camera * Vec3::Y - axis * (camera * Vec3::Y).dot(axis)).normalize_or_zero();
        }
        let aligned = Quat::from_mat3(&Mat3::from_cols(
            axis.cross(facing).normalize_or_zero(),
            axis,
            facing,
        ));
        let rotation = if r.beam_length>0. {
            actual=Vec3::new((size.x*scale.x*0.01).abs(),r.beam_length,1.);
            Quat::from_rotation_y(axis.x.atan2(axis.z))*Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
        } else if r.windwall && r.mesh.is_some() {
            crate::windwall_rules::mesh_rotation(axis,original)
        } else if r.windwall && r.primitive=="oriented" {
            crate::windwall_rules::ground_rotation(axis)
        } else if r.mesh.is_some() {
            if r.flight_frame {crate::projectile_visuals::mesh_rotation(if r.reverse_mesh{-axis}else{axis},p.rotation,Vec3::from_array(r.angular_velocity)*p.age)}else if r.league_y_up {Quat::from_rotation_y(axis.x.atan2(axis.z))*original}else{Quat::from_rotation_arc(Vec3::Y, axis)*original}
        } else if r.ground {
            Quat::from_rotation_y(axis.x.atan2(axis.z)) * if euler.length_squared()<0.001 {Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)}else{original}
        } else if r.primitive == "ribbon" {
            actual = Vec3::new((size.x * scale.x * 0.01).abs().clamp(0.06, 1.5), 0.9, 1.);
            aligned
        } else if r.primitive == "oriented" || r.primitive == "beam" {
            if r.flight_frame {crate::projectile_visuals::flight_frame(axis)*original}else{Quat::from_rotation_y(axis.x.atan2(axis.z)) * original}
        } else {
            camera * Quat::from_rotation_z(if r.league_y_up {euler.x} else {euler.z})
        };
        if r.mesh.is_none() {
            actual.z = 1.;
            actual.x = actual.x.abs().max(0.025);
            actual.y = actual.y.abs().max(0.025);
        }
        let frame = if r.frames > 1 {
            (p.frame + (p.age * r.fps.unwrap_or(r.frames as f32 / p.life)) as u32) % r.frames
        } else {
            p.frame
        };
        let solid=if r.source_blend_mode==3 {Some(solid_material(w,p.id,(t*31.) as u8,p.birth_step))}else{None};
        w.entity_mut(id).insert((
            Transform::from_translation(p.pos+axis*(r.beam_length*0.5))
                .with_rotation(rotation)
                .with_scale(actual),
            p,
        ));
        if let Some(mat)=solid {w.entity_mut(id).insert(MeshMaterial3d(mat));}
        else{let mat=material(w,p.id,(t*31.) as u8,frame,p.birth_step);w.entity_mut(id).insert(MeshMaterial3d(mat));}
    }
}

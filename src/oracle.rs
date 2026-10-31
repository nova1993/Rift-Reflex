use bevy::prelude::*;
use crate::navigation::Navigation;
#[derive(Component)] pub struct Revealed(pub bool);
#[derive(Component)] struct OriginalMaterial(Handle<StandardMaterial>);
#[derive(Component)] struct Applied(bool);
#[derive(Resource)] struct Silhouette(Handle<StandardMaterial>);
#[derive(Resource)] struct Assets {scene:Handle<Scene>,clip:Handle<AnimationClip>,graph:Handle<AnimationGraph>,node:AnimationNodeIndex,radar:Handle<Mesh>,radar_material:Handle<StandardMaterial>,beam:Handle<Mesh>,beam_texture:Handle<Image>,beam_material:Handle<StandardMaterial>,highlight:Entity}
#[derive(Component)] struct Scanner {radar:Entity}
#[derive(Component)] struct Device;
#[derive(Component)] struct DevicePlaying;
pub fn setup(w:&mut World){
 let server=w.resource::<AssetServer>();
 let scene=server.load("oracle/device.glb#Scene0");let clip=server.load("oracle/device.glb#Animation0");let texture=server.load("oracle/radar.png");
 let beam:Handle<Mesh>=server.load("oracle/beam.glb#Mesh0/Primitive0");let beam_texture:Handle<Image>=server.load("oracle/beam.png");
 let (graph,nodes)=AnimationGraph::from_clips([clip.clone()]);let graph=w.resource_mut::<bevy::asset::Assets<AnimationGraph>>().add(graph);
 let radar_material=w.resource_mut::<bevy::asset::Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgba(2.,0.55,0.4,0.55),base_color_texture:Some(texture),unlit:true,alpha_mode:AlphaMode::Add,cull_mode:None,..default()});
 let radar=w.resource_mut::<bevy::asset::Assets<Mesh>>().add(Plane3d::default().mesh().size(15.,15.));
 let beam_material=w.resource_mut::<bevy::asset::Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgb(0.65,0.65,0.65),base_color_texture:Some(beam_texture.clone()),unlit:true,alpha_mode:AlphaMode::Add,cull_mode:None,..default()});
 let highlight=w.spawn((Transform::default(),Visibility::Hidden)).id();
 let points=[Vec3::new(-0.44,0.6,0.),Vec3::new(0.,-0.6,0.),Vec3::new(0.44,0.6,0.)];
 let fill=w.resource_mut::<bevy::asset::Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgba(1.,0.96,0.52,0.22),unlit:true,alpha_mode:AlphaMode::Add,cull_mode:None,depth_bias:20.,..default()});
 let edge=w.resource_mut::<bevy::asset::Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgb(1.8,1.7,0.85),unlit:true,alpha_mode:AlphaMode::Add,cull_mode:None,depth_bias:20.,..default()});
 let face=w.resource_mut::<bevy::asset::Assets<Mesh>>().add(Triangle3d::new(points[0],points[1],points[2]));
 let child=w.spawn((Mesh3d(face),MeshMaterial3d(fill),Transform::default(),bevy::light::NotShadowCaster)).id();w.entity_mut(highlight).add_child(child);
 for i in 0..3{let a=points[i];let b=points[(i+1)%3];let delta=b-a;let mesh=w.resource_mut::<bevy::asset::Assets<Mesh>>().add(Rectangle::new(0.025,delta.length()));let child=w.spawn((Mesh3d(mesh),MeshMaterial3d(edge.clone()),Transform::from_translation((a+b)*0.5).with_rotation(Quat::from_rotation_z(-delta.x.atan2(delta.y))),bevy::light::NotShadowCaster)).id();w.entity_mut(highlight).add_child(child);}
 w.insert_resource(Assets{scene,clip,graph,node:nodes[0],radar,radar_material,beam,beam_texture,beam_material,highlight});
}
pub fn ready(w:&World)->bool{let a=w.resource::<Assets>();let server=w.resource::<AssetServer>();server.is_loaded_with_dependencies(a.beam.id())&&server.is_loaded_with_dependencies(a.beam_texture.id())&&server.is_loaded_with_dependencies(a.scene.id())&&server.is_loaded_with_dependencies(a.clip.id())}
pub fn spawn(w:&mut World)->Entity{
 let a=w.resource::<Assets>();let (scene,mesh,material,beam,beam_mat)=(a.scene.clone(),a.radar.clone(),a.radar_material.clone(),a.beam.clone(),a.beam_material.clone());
 let radar=w.spawn((Mesh3d(mesh),MeshMaterial3d(material),Transform::from_xyz(0.,0.12,0.),bevy::light::NotShadowCaster)).id();
 let body=w.spawn((SceneRoot(scene),Device,Transform::from_xyz(0.,3.0,0.).with_scale(Vec3::splat(0.011)))).id();
 let light=w.spawn((Mesh3d(beam),MeshMaterial3d(beam_mat),Transform::from_xyz(0.,2.8,0.).with_scale(Vec3::new(0.012,0.018,0.012)),bevy::light::NotShadowCaster)).id();
 w.spawn((Transform::default(),Visibility::Hidden,Scanner{radar})).add_children(&[radar,body,light]).id()
}
pub fn detected(nav:Option<&Navigation>,from:Vec3,to:Vec3)->bool{nav.is_some_and(|n|n.in_brush(to)&&(to-from).with_y(0.).length()<=7.5)}
pub fn tick(w:&mut World,entity:Entity,pos:Vec3,time:f32,enabled:bool){
 w.entity_mut(entity).insert(if enabled{Visibility::Visible}else{Visibility::Hidden});
 if let Some(mut tr)=w.get_mut::<Transform>(entity){tr.translation=pos;}
 if let Some(radar)=w.get::<Scanner>(entity).map(|s|s.radar){if let Some(mut tr)=w.get_mut::<Transform>(radar){tr.rotation=Quat::from_rotation_y(-time*1.6);}}
}
pub fn highlight(w:&mut World,pos:Vec3,camera:Quat,enabled:bool){
 let id=w.resource::<Assets>().highlight;
 w.entity_mut(id).insert((if enabled{Visibility::Visible}else{Visibility::Hidden},Transform::from_translation(pos+Vec3::Y*4.4).with_rotation(camera)));
}
pub fn animate_device(w:&mut World){
 let players=w.query_filtered::<Entity,(With<AnimationPlayer>,Without<DevicePlaying>)>().iter(w).collect::<Vec<_>>();
 for entity in players{let mut cursor=entity;for _ in 0..24{
  if w.get::<Device>(cursor).is_some(){let a=w.resource::<Assets>();let (node,graph)=(a.node,a.graph.clone());if let Some(mut p)=w.get_mut::<AnimationPlayer>(entity){p.play(node).repeat();}w.entity_mut(entity).insert((AnimationGraphHandle(graph),DevicePlaying));break;}
  if let Some(p)=w.get::<ChildOf>(cursor){cursor=p.parent();}else{break;}
 }}
 let running=w.resource::<crate::Game>().mode==1&&w.resource::<crate::Game>().resume_remaining==0.;
 for mut player in w.query_filtered::<&mut AnimationPlayer,With<DevicePlaying>>().iter_mut(w){if running{player.resume_all();}else{player.pause_all();}}
}
pub fn update_materials(w:&mut World){
 let changes:Vec<_>=w.query::<(Entity,&Revealed,Option<&Applied>)>().iter(w).filter(|(_,r,a)|r.0!=a.map_or(false,|a|a.0)).map(|(e,r,_)|(e,r.0)).collect();
 if changes.is_empty(){return;}
 if !w.contains_resource::<Silhouette>(){let red=w.resource_mut::<bevy::asset::Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgb(1.,0.025,0.02),emissive:LinearRgba::new(1.6,0.015,0.01,1.),unlit:true,cull_mode:None,depth_bias:10.,..default()});w.insert_resource(Silhouette(red));}
 let red=w.resource::<Silhouette>().0.clone();
 for (root,reveal) in changes{
  let mut pending=vec![root];let mut meshes=vec![];
  while let Some(entity)=pending.pop(){
   if w.get::<crate::render_quality::ContactShadow>(entity).is_some(){continue;}
   if let Some(children)=w.get::<Children>(entity){pending.extend(children.iter());}
   if let Some(material)=w.get::<MeshMaterial3d<StandardMaterial>>(entity){meshes.push((entity,material.0.clone()));}
  }
  // Async scene children may not exist yet; retry after they instantiate.
  if meshes.is_empty(){continue;}
  for (entity,material) in meshes{
   if reveal&&w.get::<OriginalMaterial>(entity).is_none(){w.entity_mut(entity).insert((OriginalMaterial(material),MeshMaterial3d(red.clone())));}
   else if !reveal{if let Some(old)=w.get::<OriginalMaterial>(entity).map(|o|o.0.clone()){w.entity_mut(entity).insert(MeshMaterial3d(old)).remove::<OriginalMaterial>();}}
  }
  w.entity_mut(root).insert(Applied(reveal));
 }
}

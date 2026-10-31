use bevy::prelude::*;
use crate::navigation::Navigation;
#[derive(Component)] pub struct Revealed(pub bool);
#[derive(Component)] struct OriginalMaterial(Handle<StandardMaterial>);
#[derive(Component)] struct Applied(bool);
#[derive(Resource)] struct Silhouette(Handle<StandardMaterial>);
pub fn spawn(w:&mut World)->Entity{
 let texture=w.resource::<AssetServer>().load("oracle/radar.png");
 let material=w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgb(3.,1.,1.),base_color_texture:Some(texture),unlit:true,alpha_mode:AlphaMode::Add,cull_mode:None,..default()});
 let mesh=w.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(15.,15.));
 w.spawn((Mesh3d(mesh),MeshMaterial3d(material),Transform::default(),Visibility::Hidden,bevy::light::NotShadowCaster)).id()
}
pub fn active(nav:Option<&Navigation>,pos:Vec3)->bool{nav.is_some_and(|n|n.near_brush(pos,7.5))}
pub fn detected(nav:Option<&Navigation>,from:Vec3,to:Vec3)->bool{nav.is_some_and(|n|n.in_brush(to)&&(to-from).with_y(0.).length()<=7.5&&!n.visible(from,to))}
pub fn tick(w:&mut World,entity:Entity,pos:Vec3,time:f32,enabled:bool){
 w.entity_mut(entity).insert(if enabled{Visibility::Visible}else{Visibility::Hidden});
 if let Some(mut tr)=w.get_mut::<Transform>(entity){tr.translation=pos+Vec3::Y*0.12;tr.rotation=Quat::from_rotation_y(-time*1.6);}
}
pub fn update_materials(w:&mut World){
 let changes:Vec<_>=w.query::<(Entity,&Revealed,Option<&Applied>)>().iter(w).filter(|(_,r,a)|r.0!=a.map_or(false,|a|a.0)).map(|(e,r,_)|(e,r.0)).collect();
 if changes.is_empty(){return;}
 if !w.contains_resource::<Silhouette>(){let red=w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgb(1.,0.025,0.02),emissive:LinearRgba::new(1.6,0.015,0.01,1.),unlit:true,cull_mode:None,depth_bias:10.,..default()});w.insert_resource(Silhouette(red));}
 let red=w.resource::<Silhouette>().0.clone();
 for (root,reveal) in changes{
  let mut pending=vec![root];let mut meshes=vec![];
  while let Some(entity)=pending.pop(){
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

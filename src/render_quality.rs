//! Small shared contact shadows complement the client's baked diffuse lighting.
//! No extra texture downloads or per-character shadow maps are needed.
use bevy::{prelude::*, asset::RenderAssetUsages, mesh::PrimitiveTopology,
    light::{NotShadowCaster, NotShadowReceiver}};

#[derive(Component)]
pub struct ContactShadow;
#[derive(Resource)]
struct ContactAssets { mesh: Handle<Mesh>, material: Handle<StandardMaterial> }

pub fn setup(w: &mut World) {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let point = |r: f32, a: f32| [r*a.cos(), 0., r*a.sin()];
    // A dense soft core, a shoulder and an invisible edge; shared by all actors.
    let rings = [(0., 0.24), (0.23, 0.20), (0.48, 0.08), (0.72, 0.)];
    for band in rings.windows(2) {
        for i in 0..32 {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            let b = (i+1) as f32 * std::f32::consts::TAU / 32.;
            for (r, opacity, angle) in [
                (band[0].0,band[0].1,a),(band[1].0,band[1].1,b),(band[1].0,band[1].1,a),
                (band[0].0,band[0].1,a),(band[0].0,band[0].1,b),(band[1].0,band[1].1,b),
            ] { positions.push(point(r,angle)); colors.push([0.015,0.023,0.032,opacity]); }
        }
    }
    let count = positions.len();
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.,1.,0.];count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    let mesh = w.resource_mut::<Assets<Mesh>>().add(mesh);
    let material = w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
        unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None,
        base_color: Color::WHITE, ..default()
    });
    w.insert_resource(ContactAssets { mesh, material });
}
pub fn attach_contact(w: &mut World, owner: Entity) {
    let assets = w.resource::<ContactAssets>();
    let child = w.spawn((ContactShadow, Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(assets.material.clone()), Transform::from_xyz(0.,0.035,0.),
        NotShadowCaster, NotShadowReceiver)).id();
    w.entity_mut(owner).add_child(child);
}
pub fn update_contacts(w: &mut World) {
    let nav = w.resource::<crate::Game>().nav.clone();
    let contacts: Vec<_> = w.query::<(Entity, &ChildOf, &ContactShadow)>().iter(w)
        .filter_map(|(id,parent,_)| w.get::<Transform>(parent.parent()).map(|t|(id,t.translation)))
        .collect();
    for (id,pos) in contacts {
        let ground = nav.as_ref().map_or(pos.y, |n| n.height(pos));
        let height = (pos.y-ground).max(0.);
        if let Some(mut t) = w.get_mut::<Transform>(id) {
            t.translation.y = ground-pos.y+0.035;
            t.scale = Vec3::splat((1.-height*0.15).clamp(0.55,1.));
        }
    }
}

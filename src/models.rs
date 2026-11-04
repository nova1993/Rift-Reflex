use bevy::gltf::Gltf;
#[derive(Clone)]
struct LoadedModel {
    scene: Handle<Scene>,
    graph: Handle<AnimationGraph>,
    nodes: Vec<AnimationNodeIndex>,
}
#[derive(Resource)]
struct ModelBank {
    handles: Vec<Handle<Gltf>>,
    loaded: Vec<Option<LoadedModel>>,
}
#[derive(Component, Clone)]
struct ActorAnimation {
    model: LoadedModel,
    owner: Entity,
}
#[derive(Component)]
struct ActiveAnimation(usize, u32);
#[derive(Component)]
struct OriginalModel;
#[derive(Component)]
struct TemporalEcho {moving:bool,material:Handle<StandardMaterial>}
#[derive(Component)]
struct EchoMaterialChecked;
fn spawn_temporal_echo(w:&mut World,pos:Vec3)->Option<Entity>{
    let model=w.get_resource::<ModelBank>()?.loaded[2].clone()?;
    let material=w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial{base_color:Color::srgba(0.18,0.66,1.,0.32),emissive:LinearRgba::new(0.08,0.35,0.6,1.),unlit:true,alpha_mode:AlphaMode::Blend,cull_mode:None,..default()});
    let root=w.spawn((Transform::from_translation(pos),Visibility::Hidden,TemporalEcho{moving:false,material})).id();
    attach_model(w,root,model,0.011);Some(root)
}
fn attach_model(w: &mut World, owner: Entity, model: LoadedModel, scale: f32) {
    let children = w
        .get::<Children>(owner)
        .map(|c| c.to_vec())
        .unwrap_or_default();
    for child in children {
        despawn(w, child);
    }
    let child = w
        .spawn((
            SceneRoot(model.scene.clone()),
            Transform::from_scale(Vec3::splat(scale)).with_rotation(Quat::from_rotation_y(PI)),
            ActorAnimation { model, owner },
        ))
        .id();
    w.entity_mut(owner).add_child(child).insert(OriginalModel);
    if w.get::<TemporalEcho>(owner).is_none() {
        crate::render_quality::attach_contact(w, owner);
    }
}
fn update_models(w: &mut World) {
    let meshes:Vec<_>=w.query_filtered::<Entity,(With<MeshMaterial3d<StandardMaterial>>,Without<EchoMaterialChecked>)>().iter(w).collect();
    for e in meshes {
        let Some(material)=w.get::<MeshMaterial3d<StandardMaterial>>(e)
            .and_then(|m|w.resource::<Assets<StandardMaterial>>().get(&m.0)) else {continue;};
        // Original terrain/champions already have baked lighting. Rendering
        // these unlit meshes into cascaded shadow maps cannot shade them and
        // needlessly redraws the entire Rift. Contact shadows ground actors.
        if material.unlit {w.entity_mut(e).insert((bevy::light::NotShadowCaster,bevy::light::NotShadowReceiver));}
        let mut cursor=e;
        for _ in 0..30 {
            if let Some(echo)=w.get::<TemporalEcho>(cursor) {
                let mat=echo.material.clone();
                w.entity_mut(e).insert((MeshMaterial3d(mat),bevy::light::NotShadowCaster,bevy::light::NotShadowReceiver));break;
            }
            if let Some(parent)=w.get::<ChildOf>(cursor){cursor=parent.parent();}else{break;}
        }
        w.entity_mut(e).insert(EchoMaterialChecked);
    }
        let names = [
            "Jinx",
            "Vi",
            "Ekko",
            "Caitlyn",
            "Jayce",
            "Viktor",
            "enemy-singed",
            "enemy-mundo",
            "enemy-warwick",
            "enemy-melee-minion",
            "enemy-caster-minion",
            "Riven", "Ahri", "NidaleeCougar", "Sylas", "Nidalee", "Yasuo", "Lux", "Morgana", "Ashe", "Ezreal", "Briar", "Sion", "Blitzcrank", "Xerath", "Veigar",
        ];
    if !w.contains_resource::<ModelBank>() {
        w.insert_resource(ModelBank {
            handles:vec![Handle::default();names.len()],
            loaded: vec![None; names.len()],
        });
    }
    let mut bank = w.remove_resource::<ModelBank>().unwrap();
    let g=w.resource::<Game>();
    let spells=dodge::required(w,g,true);
    let mut needed=vec![training::visual(g)];
    needed.extend(spells.iter().map(|&s|dodge::model_for(s)));
    let effects=[training::effects_player(g),11];
    if g.player==8{needed.extend([13,15]);}
    if g.expedition{needed.extend(0..names.len());}
    let server=w.resource::<AssetServer>();
    for i in needed {if bank.handles[i]==Handle::default(){bank.handles[i]=server.load(format!("models/{}.glb",names[i]));}}
    for champ in effects{league_vfx::request(w,champ);}
    for spell in spells{let (champ,slot)=dodge::effects_for(spell);league_vfx::request_slot(w,champ,slot);}
    for i in 0..bank.handles.len() {
        if bank.loaded[i].is_some() {
            continue;
        }
        if !w.resource::<AssetServer>().is_loaded_with_dependencies(bank.handles[i].id()) {
            continue;
        }
        let loaded = w
            .resource::<Assets<Gltf>>()
            .get(&bank.handles[i])
            .map(|x| (x.scenes.first().cloned(), x.animations.clone()));
        if let Some((Some(scene), clips)) = loaded {
            let (graph, nodes) = AnimationGraph::from_clips(clips);
            let graph = w.resource_mut::<Assets<AnimationGraph>>().add(graph);
            bank.loaded[i] = Some(LoadedModel {
                scene,
                graph,
                nodes,
            });
        }
    }
    let mut g = w.remove_resource::<Game>().unwrap();
    let visual = training::visual(&g);
    if g.visual_champ != visual {
        g.model_ready = false;
        if let Some(hero)=&g.hero {w.entity_mut(hero.root).insert(Visibility::Hidden);}
        if let (Some(hero), Some(model)) = (&g.hero, bank.loaded[visual].clone()) {
            let scale = if visual>=11 {if visual==14 {0.011}else if visual==16 {0.0093}else{0.01}} else {[0.0102, 0.0105, 0.011, 0.0102, 0.01, 0.009][g.champ]};
            // Preview framing only; Riven's gameplay size and collision stay intact.
            let scale=scale*if g.mode==0&&g.player==6{1.28}else{1.};
            attach_model(w, hero.root, model, scale);
            g.visual_champ = visual;
        }
    }
    for e in &g.enemies {
        if w.get::<OriginalModel>(e.model.root).is_some() {
            continue;
        }
        let index = if e.boss {
            [4, 6, 7, 8, 4, 8][g.zone]
        } else if e.kind == 1 {
            10
        } else if e.kind == 2 {
            7
        } else if e.kind == 4 {
            8
        } else {
            9
        };
        if let Some(model) = bank.loaded[index].clone() {
            let scale = if index == 7 {
                0.007
            } else if index == 8 {
                0.008
            } else if index >= 9 {
                0.014
            } else {
                0.01
            };
            attach_model(w, e.model.root, model, scale);
        }
    }
    let players: Vec<Entity> = w
        .query_filtered::<Entity, With<AnimationPlayer>>()
        .iter(w)
        .collect();
    for id in players {
        let mut cursor = id;
        let mut actor = None;
        for _ in 0..30 {
            if let Some(a) = w.get::<ActorAnimation>(cursor) {
                actor = Some(a.clone());
                break;
            }
            if let Some(p) = w.get::<ChildOf>(cursor) {
                cursor = p.parent();
            } else {
                break;
            }
        }
        if let Some(a) = actor {
            let hero = g.hero.as_ref().is_some_and(|h| h.root == a.owner);
            // Reveal after the scene and its animation graph have had a frame
            // to initialize, rather than flashing the bind pose on attachment.
            if hero && g.visual_champ==visual && w.get::<ActiveAnimation>(id).is_some() {
                g.model_ready=true;
                w.entity_mut(a.owner).insert(Visibility::Inherited);
            }
            let trainer = w.get::<dodge::Caster>(a.owner).map(|c|(c.clip,c.idle,c.casting));
            let mut desired = if let Some(echo)=w.get::<TemporalEcho>(a.owner){if echo.moving{2}else{1}}else if let Some((clip,idle,casting))=trainer {if casting {clip}else{idle}} else if hero {
                if g.cast_timer > 0. {
                    g.cast_clip
                } else {
                    let base = if g.player>=6 && g.player!=10 {if g.moving{1}else{0}}else if g.moving{2}else{1};
                    if g.player == 0 && g.rocket {
                        base + 6
                    } else if g.player == 4 && !g.hammer {
                        base + 5
                    } else {
                        base
                    }
                }
            } else {
                let attacking = g
                    .enemies
                    .iter()
                    .find(|e| e.model.root == a.owner)
                    .is_some_and(|e| e.pos.distance(g.pos) < if e.kind == 1 { 10. } else { 2. });
                if attacking { 0 } else { 2 }
            };
            let serial = if hero { g.anim_serial } else { 0 };
            if desired >= a.model.nodes.len() {
                desired = 1.min(a.model.nodes.len().saturating_sub(1));
            }
            if a.model.nodes.is_empty() {
                continue;
            }
            if w.get::<ActiveAnimation>(id)
                .is_none_or(|v| v.0 != desired || (hero && g.cast_timer > 0. && v.1 != serial))
            {
                if let Some(mut player) = w.get_mut::<AnimationPlayer>(id) {
                    // Start at the original clip rate: windup and recovery are not
                    // the same thing. Compressing a two-second clip into 0.38s
                    // caused the violent snapping visible in the old build.
                    player.resume_all();
                }
                let mut transitions = w.entity_mut(id).take::<AnimationTransitions>().unwrap_or_default();
                if let Some(mut player) = w.get_mut::<AnimationPlayer>(id) {
                    let animation = transitions.play(&mut player, a.model.nodes[desired], std::time::Duration::from_millis(if hero && g.cast_timer > 0. { 65 } else { 140 }));
                    if hero && g.cast_timer > 0. {
                        if g.mobility.vi_charging&&desired>=8{animation.repeat();}
                        animation.set_speed(if g.cast_basic { g.stats.attack_speed.min(2.2) } else { 1. });
                    } else {
                        if trainer.is_some_and(|c|c.2) { animation.set_speed(1.); }else{animation.repeat().set_speed(if (hero && g.moving) || (!hero && desired == 2) { (g.stats.speed / 3.4).clamp(0.7, 1.8) } else { 1. });}
                    }
                }
                w.entity_mut(id).insert((
                    AnimationGraphHandle(a.model.graph),
                    ActiveAnimation(desired, serial),
                    transitions,
                ));
            }
            if let Some(mut player) = w.get_mut::<AnimationPlayer>(id) {
                if hero && g.moving && g.cast_timer<=0. {if let Some(animation)=player.animation_mut(a.model.nodes[desired]){animation.set_speed((g.velocity.length()/3.4).clamp(0.5,1.8));}}
                if g.mode == 0 || g.mode == 1 {
                    player.resume_all();
                } else {
                    player.pause_all();
                }
            }
        }
    }
    w.insert_resource(bank);
    w.insert_resource(g);
}


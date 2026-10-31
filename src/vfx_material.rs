//! League's blend modes cannot be represented by StandardMaterial::Add:
//! ONE+ONE particles must retain RGB even when texture alpha is zero.
use bevy::{prelude::*, mesh::MeshVertexBufferLayoutRef, pbr::{MaterialPipeline, MaterialPipelineKey}, render::render_resource::*, shader::ShaderRef};

#[derive(ShaderType, Clone, Debug, Default)]
pub struct VfxUniform {
    pub color: Vec4,
    pub uv: Vec4,
    pub multiply_uv: Vec4,
    pub flags: Vec4,
    pub erosion: Vec4,
    pub mixer: Vec4,
    pub lookup: Vec4,
    pub palette_select: Vec4,
    pub palette_mix: Vec4,
}
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(VfxKey)]
pub struct VfxMaterial {
    #[uniform(0)] pub params: VfxUniform,
    #[texture(1)] #[sampler(2)] pub texture: Handle<Image>,
    #[texture(3)] #[sampler(4)] pub multiply: Option<Handle<Image>>,
    #[texture(5)] #[sampler(6)] pub erosion: Option<Handle<Image>>,
    #[texture(7)] #[sampler(8)] pub palette: Option<Handle<Image>>,
    #[texture(9)] #[sampler(10)] pub gradient: Option<Handle<Image>>,
    pub blend: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct VfxKey { blend: u8 }
impl From<&VfxMaterial> for VfxKey {fn from(m:&VfxMaterial)->Self {Self{blend:m.blend}}}
impl Material for VfxMaterial {
    fn fragment_shader()->ShaderRef {"shaders/league_vfx.wgsl".into()}
    // Soft particle layers use the transparent pass; solid projectile meshes
    // are rendered with StandardMaterial and their original texture instead.
    fn alpha_mode(&self)->AlphaMode {AlphaMode::Blend}
    fn enable_prepass()->bool{false}
    fn enable_shadows()->bool{false}
    fn specialize(_: &MaterialPipeline, descriptor:&mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, key:MaterialPipelineKey<Self>)->Result<(),SpecializedMeshPipelineError>{
        descriptor.primitive.cull_mode=None;
        if let Some(depth)=descriptor.depth_stencil.as_mut(){depth.depth_write_enabled=false;}
        let (src_factor,dst_factor,operation)=match key.bind_group_data.blend {
            0=>(BlendFactor::One,BlendFactor::One,BlendOperation::Add),
            2=>(BlendFactor::Zero,BlendFactor::OneMinusSrc,BlendOperation::Add),
            4=>(BlendFactor::SrcAlpha,BlendFactor::One,BlendOperation::Add),
            5=>(BlendFactor::One,BlendFactor::OneMinusSrcAlpha,BlendOperation::Add),
            6=>(BlendFactor::One,BlendFactor::One,BlendOperation::Min),
            7=>(BlendFactor::One,BlendFactor::One,BlendOperation::Max),
            8=>(BlendFactor::OneMinusDstAlpha,BlendFactor::DstAlpha,BlendOperation::Add),
            _=>(BlendFactor::SrcAlpha,BlendFactor::OneMinusSrcAlpha,BlendOperation::Add),
        };
        if let Some(fragment)=descriptor.fragment.as_mut(){for target in fragment.targets.iter_mut().flatten(){target.blend=if key.bind_group_data.blend==3{None}else{Some(BlendState{color:BlendComponent{src_factor,dst_factor,operation},alpha:BlendComponent::OVER})};}}
        Ok(())
    }
}

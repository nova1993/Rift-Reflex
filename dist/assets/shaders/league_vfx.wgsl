#import bevy_pbr::forward_io::VertexOutput
struct VfxUniform {
    color: vec4<f32>,
    uv: vec4<f32>,
    multiply_uv: vec4<f32>,
    flags: vec4<f32>,
    erosion: vec4<f32>,
    mixer: vec4<f32>,
    lookup: vec4<f32>,
    palette_select: vec4<f32>,
    palette_mix: vec4<f32>,
}
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> fx: VfxUniform;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var base: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var base_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var multiply_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var multiply_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(5) var erosion_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(6) var erosion_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(7) var palette_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(8) var palette_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(9) var gradient_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(10) var gradient_sampler: sampler;
@fragment fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var uv=vec2<f32>(0.0);
#ifdef VERTEX_UVS_A
    uv=in.uv;
#endif
    var tex=textureSample(base,base_sampler,uv*fx.uv.xy+fx.uv.zw);
    if fx.flags.w>0.5 {
        let coord=vec2<f32>(clamp(dot(tex,fx.palette_mix),0.0,1.0)+fx.palette_select.z,fx.palette_select.x+fx.palette_select.w);
        tex=vec4<f32>(textureSample(gradient_map,gradient_sampler,coord).rgb,tex.a);
    }
    var out=tex*fx.color;
#ifdef VERTEX_COLORS
    // SCB mesh RGB may be black even for a white wind effect. Its mesh colour
    // is not the emitter colour; retain mesh alpha, but use recipe RGB.
    if fx.lookup.z>0.5 {out.a*=in.color.a;} else {out*=in.color;}
#endif
    if fx.flags.x>0.5 {
        out*=textureSample(multiply_map,multiply_sampler,uv*fx.multiply_uv.xy+fx.multiply_uv.zw);
    }
    if fx.flags.y>0.5 {
        let mask=dot(textureSample(erosion_map,erosion_sampler,uv),fx.mixer);
        let fade=smoothstep(fx.erosion.x-fx.erosion.y,fx.erosion.x+fx.erosion.y,mask);
        out*=fade;
    }
    // The adapter supplies lookup coordinates separately from the particle mask.
    if fx.flags.z>0.5 {
        let ramp=textureSample(palette_map,palette_sampler,clamp(fx.lookup.xy,vec2<f32>(0.001),vec2<f32>(0.999)));
        out*=ramp;
    }
    // Do not premultiply here: the original blend mode controls source alpha.
    // Original particle shader converts the multiplied authored RGB to linear.
    out=select(vec4<f32>(0.0),out,out==out);
    out=vec4<f32>(pow(clamp(out.rgb,vec3<f32>(0.0),vec3<f32>(8.0)),vec3<f32>(2.2)),clamp(out.a,0.0,1.0));
    // Inverse-multiply blending consumes RGB only. Apply the authored opacity
    // here so zero-alpha subtractive layers neither darken nor accumulate.
    if fx.lookup.w>0.5 {out=vec4<f32>(out.rgb*out.a,out.a);}
    return out;
}

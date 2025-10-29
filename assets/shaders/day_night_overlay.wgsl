#import bevy_sprite::mesh2d_vertex_output::VertexOutput;

struct DayNightOverlayMaterial {
    color: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> material: DayNightOverlayMaterial;

@fragment
fn fragment(vertex: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(material.color.rgb, material.color.a);
}

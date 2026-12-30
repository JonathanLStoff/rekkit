// A sprite in the colour of the quad, without the texels that the original's alpha test leaves out. The runes,
// aura nodes, sparkles, beams and bolts use it. What the original draws with that test off must not.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let texel = pipeline_texture(input.uv) * input.color;
    return select(vec4<f32>(0.0), texel, texel.a > 0.1);
}

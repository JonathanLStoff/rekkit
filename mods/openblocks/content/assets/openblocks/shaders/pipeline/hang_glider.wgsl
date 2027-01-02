// The wing over its player's own eyes: solid cloth, and nothing where the picture is clear.
fn pipeline_fragment(input: PipelineInput) -> PipelineSurface {
    let cloth = pipeline_texture(input.uv);
    if (cloth.a < 0.5) {
        discard;
    }
    return PipelineSurface(vec4<f32>(cloth.rgb * input.color.rgb, 1.0), input.position);
}

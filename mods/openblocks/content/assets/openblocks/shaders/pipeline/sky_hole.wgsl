// No colour, only depth: what is behind it is hidden, and the sky drawn before it stays.
fn pipeline_fragment(input: PipelineInput) -> PipelineSurface {
    return PipelineSurface(vec4<f32>(0.0), input.position);
}

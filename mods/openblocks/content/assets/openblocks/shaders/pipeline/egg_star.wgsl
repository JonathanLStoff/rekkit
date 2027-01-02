// A beam of a golden egg's star. `uv.x` is 0 at the egg and 1 at the beam's end: white with the
// quad's own strength there, and gold that is all gone here.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let along = clamp(input.uv.x, 0.0, 1.0);
    let colour = mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.843, 0.0), along);
    return vec4<f32>(pow(colour, vec3<f32>(2.2)), input.color.a * (1.0 - along));
}

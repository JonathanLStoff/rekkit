// The picture lies on the window, 1024 pixels wide, from the bottom left on.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let pixel = vec2<f32>(input.pixel.x, frame.viewport.y - input.pixel.y);
    return vec4<f32>(pipeline_texture(pixel / 1024.0).rgb, input.color.a);
}

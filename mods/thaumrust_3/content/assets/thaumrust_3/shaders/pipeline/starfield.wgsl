// The star field: layers of one sheet that seem to lie behind the wall and stay with the eye. The quad's colour
// is the axis its wall looks along, its `uv` the first layer and the one after the last. What `stars` holds:
// `shader_data` in src/render/starfield.rs.
fn star_plane(axis: vec3<f32>, point: vec3<f32>) -> vec2<f32> {
    if (axis.x > 0.5) {
        return point.zy;
    }
    if (axis.y > 0.5) {
        return point.xz;
    }
    return point.xy;
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let axis = input.color.rgb;
    let across = input.position - stars[0].xyz;
    let distance = max(abs(dot(across, axis)), 0.001);
    let near = star_plane(axis, input.position);
    let lean = star_plane(axis, across) / distance;
    let last = u32(round(input.uv.y));
    var sum = vec3<f32>(0.0);
    for (var layer = u32(round(input.uv.x)); layer < last; layer = layer + 1u) {
        let base = 1u + 4u * layer;
        let shape = stars[base];
        var offset = stars[base + 3u].xy;
        if (axis.x > 0.5) {
            offset = stars[base + 2u].xy;
        } else if (axis.y > 0.5) {
            offset = stars[base + 2u].zw;
        }
        let at = -(near + lean * shape.x);
        let turned = vec2<f32>(shape.z * at.x - shape.w * at.y, shape.w * at.x + shape.z * at.y);
        let texel = pipeline_texture(offset + shape.y * turned).rgb;
        // The original adds colours as the screen shows them, not as light.
        sum = sum + pow(texel, vec3<f32>(1.0 / 2.2)) * stars[base + 1u].rgb;
    }
    return vec4<f32>(pow(sum, vec3<f32>(2.2)), 1.0);
}

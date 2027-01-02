// A crumb of a block: four by four texels, each row of them one entry of `crumbs`. A texel is its colour in 24
// bits, as a number, or negative where the block has a hole. `uv` counts texels across and rows down.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let column = min(u32(max(input.uv.x, 0.0)), 3u);
    let texel = crumbs[u32(max(input.uv.y, 0.0))][column];
    if (texel < 0.0) {
        return vec4<f32>(0.0);
    }
    let bits = u32(texel);
    let rgb = vec3<f32>(vec3<u32>(bits >> 16u, (bits >> 8u) & 255u, bits & 255u)) / 255.0;
    return vec4<f32>(pow(rgb, vec3<f32>(2.2)), 1.0) * input.color;
}

// A digit in the shape of the game's font, in the colour of the quad. `uv` counts its pixels: 8 across for each
// digit from 0 (10 is a minus), of which it fills 5, and 7 rows down. A row is 5 bits, the left one highest.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    var rows = array<u32, 77>(
        14u, 17u, 19u, 21u, 25u, 17u, 14u,
        4u, 12u, 4u, 4u, 4u, 4u, 31u,
        14u, 17u, 1u, 6u, 8u, 17u, 31u,
        14u, 17u, 1u, 6u, 1u, 17u, 14u,
        3u, 5u, 9u, 17u, 31u, 1u, 1u,
        31u, 16u, 30u, 1u, 1u, 17u, 14u,
        6u, 8u, 16u, 30u, 17u, 17u, 14u,
        31u, 17u, 1u, 2u, 4u, 4u, 4u,
        14u, 17u, 17u, 14u, 17u, 17u, 14u,
        14u, 17u, 17u, 15u, 1u, 2u, 12u,
        0u, 0u, 0u, 31u, 0u, 0u, 0u,
    );
    let across = max(input.uv.x, 0.0);
    let digit = min(u32(across / 8.0), 10u);
    let column = min(u32(across - f32(digit) * 8.0), 4u);
    let row = min(u32(max(input.uv.y, 0.0)), 6u);
    if (((rows[digit * 7u + row] >> (4u - column)) & 1u) == 0u) {
        return vec4<f32>(0.0);
    }
    return input.color;
}

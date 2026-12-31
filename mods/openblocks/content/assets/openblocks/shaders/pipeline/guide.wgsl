// The boxes of a guide's shape along this pixel's ray, their light added up. `uv.x` is the number of
// the slab the quad belongs to; hooks/src/guide/shape_draw.rs writes `slabs` and `cells`.
//
// A slab is five vectors: the shape's lowest corner from the camera and the boxes' scale; the slab's
// low corner in cells and the first word of the cells; its high corner and the first word of the
// bricks; the shape's size and which pixels it is for; its colour as the game writes colours and how
// many things there are. A thing is two corners from the camera, after all slabs: a creature or a
// chest, drawn after a shape's first turn. 0 is for all pixels, 2 for those whose ray meets a thing and
// no see-through block, 1 for the others. After the things come the lowest corners of those blocks,
// their number times 256 with the things'. After such a block nothing behind it can be drawn.
const GUIDE_THINGS: u32 = 5120u;
const GUIDE_BLENDED: u32 = 5248u;

fn guide_meets_thing(per: vec3<f32>, scene: f32, counts: u32) -> bool {
    for (var i = 0u; i < counts / 256u; i++) {
        let low = slabs[GUIDE_BLENDED + i].xyz - frame.eye;
        let a = low * per;
        let b = (low + vec3<f32>(1.0)) * per;
        let enter = max(guide_most(min(a, b)), 0.0);
        if enter < guide_least(max(a, b)) && enter < scene {
            return false;
        }
    }
    for (var i = 0u; i < counts % 256u; i++) {
        let a = (slabs[GUIDE_THINGS + i * 2u].xyz - frame.eye) * per;
        let b = (slabs[GUIDE_THINGS + i * 2u + 1u].xyz - frame.eye) * per;
        let enter = max(guide_most(min(a, b)), 0.0);
        if enter < guide_least(max(a, b)) && enter < scene {
            return true;
        }
    }
    return false;
}

fn guide_bit(first: f32, at: vec3<i32>, size: vec3<i32>) -> bool {
    let bit = u32(at.x + size.x * (at.y + size.y * at.z));
    let word = u32(first) + (bit >> 5u);
    let four = bitcast<vec4<u32>>(cells[word >> 2u]);
    return ((four[word & 3u] >> (bit & 31u)) & 1u) == 1u;
}

fn guide_most(v: vec3<f32>) -> f32 { return max(v.x, max(v.y, v.z)); }
fn guide_least(v: vec3<f32>) -> f32 { return min(v.x, min(v.y, v.z)); }

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let head = u32(input.uv.x + 0.5) * 5u;
    let scale = slabs[head].w;
    let low = slabs[head + 1u].xyz;
    let high = slabs[head + 2u].xyz;
    let size = vec3<i32>(slabs[head + 3u].xyz);
    let bricks = (size + 7) / 8;
    let eye = frame.eye - slabs[head].xyz;
    var way = normalize(input.position - frame.eye);
    way = select(way, vec3<f32>(1e-6), abs(way) < vec3<f32>(1e-6));
    let per = 1.0 / way;
    let ahead = vec3<i32>(way > vec3<f32>(0.0));
    let a = (low - eye) * per;
    let b = (high - eye) * per;
    let scene = pipeline_scene_distance(input);
    var at = max(guide_most(min(a, b)), 0.0);
    let end = min(guide_least(max(a, b)), scene);
    if at >= end {
        discard;
    }
    let part = slabs[head + 3u].w;
    if part > 0.5 && guide_meets_thing(per, scene, u32(slabs[head + 4u].w)) != (part > 1.5) {
        discard;
    }
    let first = vec3<i32>(low);
    let last = vec3<i32>(high) - 1;
    var cell = clamp(vec3<i32>(floor(eye + way * at)), first, last);
    // A box is 0.05 to 0.95 wide and high, and grows from the middle of its cell's floor.
    let lower = vec3<f32>(0.5 - 0.45 * scale, 0.05 * scale, 0.5 - 0.45 * scale);
    let upper = vec3<f32>(0.5 + 0.45 * scale, 0.95 * scale, 0.5 + 0.45 * scale);
    var light = 0.0;
    for (var turn = 0; turn < 1024; turn++) {
        let brick = cell / 8;
        let filled = guide_bit(slabs[head + 2u].w, brick, bricks);
        if filled && guide_bit(slabs[head + 1u].w, cell, size) {
            let c = (vec3<f32>(cell) + lower - eye) * per;
            let d = (vec3<f32>(cell) + upper - eye) * per;
            let sides = min(c, d);
            let enter = guide_most(sides);
            if enter < guide_least(max(c, d)) && enter > 0.0 && enter < scene {
                let on = (eye + way * enter - vec3<f32>(cell) - lower) / scale + vec3<f32>(0.05);
                var uv = vec2<f32>(on.x, 1.0 - on.y);
                if sides.y == enter {
                    uv = on.xz;
                } else if sides.x == enter {
                    uv = vec2<f32>(on.z, 1.0 - on.y);
                }
                light += pipeline_texture(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.999))).a;
            }
        }
        // On to the next cell, or past the rest of an empty brick.
        let unit = select(8, 1, filled);
        let block = cell / unit;
        let leave = (vec3<f32>((block + ahead) * unit) - eye) * per;
        at = guide_least(leave);
        if at >= end {
            break;
        }
        let inside = clamp(vec3<i32>(floor(eye + way * at)), block * unit, block * unit + unit - 1);
        let beyond = select(block * unit - 1, (block + 1) * unit, ahead == vec3<i32>(1));
        cell = select(inside, beyond, leave == vec3<f32>(at));
        if any(cell < first) || any(cell > last) {
            break;
        }
    }
    // The original adds colours as they are written, so this undoes what the game does to a shader's.
    let sum = min(slabs[head + 4u].xyz * light, vec3<f32>(1.0));
    return vec4<f32>(pow(sum, vec3<f32>(2.2)), 1.0);
}

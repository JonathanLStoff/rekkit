//! Writes the model files of the trophy items: an item cannot draw a baked mob, so the same draw as
//! the block's is recorded and written down. After a change of a pose or a new version of the game:
//!
//! `make hooks-cargo MOD=openblocks CMD="test write_the_item_models -- --ignored"`
//!
//! with `ENTITY_MODELS` the path of `entity-models.json` in the game's prepared resources and
//! `ITEM_MODELS` that of `content/assets/openblocks/models/item/trophy` in the mod.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

use mod_api::serde_json::{Value, from_str, json, to_string_pretty};

use super::*;

const PARENT: &str = "openblocks:item/trophy";

/// Rows of a turn and a move.
type Frame = [[f32; 4]; 3];

const STILL: Frame = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];

fn apply(frame: &Frame, [x, y, z]: [f32; 3]) -> [f32; 3] {
    frame.map(|[a, b, c, d]| a * x + b * y + c * z + d)
}

/// `inner` first, then `outer`.
fn chain(outer: &Frame, inner: &Frame) -> Frame {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let sum: f32 = (0..3).map(|i| outer[row][i] * inner[i][column]).sum();
            if column == 3 {
                sum + outer[row][3]
            } else {
                sum
            }
        })
    })
}

fn about(axis: usize, radians: f32) -> Frame {
    let (sin, cos) = radians.sin_cos();
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut frame = STILL;
    (frame[a][a], frame[a][b]) = (cos, -sin);
    (frame[b][a], frame[b][b]) = (sin, cos);
    frame
}

fn moved(by: [f32; 3]) -> Frame {
    let mut frame = STILL;
    for (row, by) in frame.iter_mut().zip(by) {
        row[3] = by;
    }
    frame
}

fn sized(by: [f32; 3]) -> Frame {
    let mut frame = STILL;
    for (i, by) in by.into_iter().enumerate() {
        frame[i][i] = by;
    }
    frame
}

struct Quad {
    sprite: String,
    corners: [[f32; 3]; 4],
    uvs: [[f32; 2]; 4],
}

/// A drawing that is kept instead of shown.
struct Record {
    frames: Vec<Frame>,
    quads: Vec<Quad>,
    unlit: bool,
}

impl Record {
    fn new() -> Self {
        Self {
            frames: vec![STILL],
            quads: Vec::new(),
            unlit: false,
        }
    }

    fn turn(&mut self, by: Frame) {
        let frame = self.frames.last_mut().unwrap();
        *frame = chain(frame, &by);
    }

    fn add(&mut self, sprite: &str, corners: [[f32; 3]; 4], uvs: [[f32; 2]; 4]) {
        let frame = self.frames.last().unwrap();
        let corners = corners.map(|corner| apply(frame, corner));
        let sprite = if sprite.contains(':') {
            sprite.to_owned()
        } else {
            format!("minecraft:{sprite}")
        };
        self.quads.push(Quad {
            sprite,
            corners,
            uvs,
        });
    }

    fn part(&mut self, part: &ModelPart, sprite: &str) {
        self.push();
        self.turn(moved([part.x, part.y, part.z].map(|v| v / 16.0)));
        self.turn(about(2, part.z_rot));
        self.turn(about(1, part.y_rot));
        self.turn(about(0, part.x_rot));
        self.turn(sized([part.x_scale, part.y_scale, part.z_scale]));
        for polygon in &part.polygons {
            let mut corners = polygon.vertices;
            // Counterclockwise as seen from the side it faces, also of a mirrored box.
            let [a, b, c] = [0, 1, 2].map(|i| corners[i].pos);
            let side = |from: [f32; 3], to: [f32; 3]| [0, 1, 2].map(|i| to[i] - from[i]);
            let ([x, y, z], [u, v, w]) = (side(a, b), side(b, c));
            let out = [y * w - z * v, z * u - x * w, x * v - y * u];
            if (0..3).map(|i| out[i] * polygon.normal[i]).sum::<f32>() < 0.0 {
                corners.reverse();
            }
            let points = corners.map(|corner| corner.pos.map(|v| v / 16.0));
            self.add(sprite, points, corners.map(|corner| [corner.u, corner.v]));
        }
        for (_, child) in part.children() {
            self.part(child, sprite);
        }
        self.pop();
    }
}

impl BlockEntityDrawContext for Record {
    fn push(&mut self) {
        self.frames.push(*self.frames.last().unwrap());
    }

    fn pop(&mut self) {
        self.frames.pop();
    }

    fn translate(&mut self, by: [f32; 3]) {
        self.turn(moved(by));
    }

    fn rotate_about(&mut self, _: [f32; 3], degrees: f32, _: [f32; 3]) {
        self.turn(about(1, degrees.to_radians()));
    }

    fn scale(&mut self, by: [f32; 3]) {
        self.turn(sized(by));
    }

    fn unlit(&mut self, on: bool) {
        self.unlit = on;
    }

    /// An item does not glow, and its eyes are on the skin below them too.
    fn model_part(&mut self, part: &ModelPart, sprite: &str, _: u32) -> bool {
        if !self.unlit {
            self.part(part, sprite);
        }
        true
    }

    fn quad(&mut self, sprite: &str, corners: [[f32; 3]; 4], uv: [f32; 4], _: u32) -> bool {
        let [left, top, right, bottom] = uv;
        let uvs = [[left, top], [left, bottom], [right, bottom], [right, top]];
        self.add(sprite, corners, uvs);
        true
    }
}

struct Files(Value);

impl Files {
    fn part(&self, model: &Value) -> ModelPart {
        let numbers = |value: &Value| -> Vec<f32> {
            let list = value.as_array().unwrap();
            list.iter().map(|v| v.as_f64().unwrap() as f32).collect()
        };
        let list = |name: &str| model[name].as_array().unwrap().iter();
        let polygons = list("polygons")
            .zip(list("normals"))
            .map(|(polygon, normal)| {
                let corner = |i: usize| {
                    let v = numbers(&polygon[i]);
                    ModelVertex::new([v[0], v[1], v[2]], v[3], v[4])
                };
                let normal = numbers(normal).try_into().unwrap();
                ModelPolygon::new(std::array::from_fn(corner), normal)
            });
        let children = model["children"].as_object().unwrap().iter();
        let children = children.map(|(name, child)| (name.clone(), self.part(child)));
        let p = numbers(&model["pose"]);
        let mut pose = PartPose::offset_and_rotation(p[0], p[1], p[2], p[3], p[4], p[5]);
        (pose.x_scale, pose.y_scale, pose.z_scale) = (p[6], p[7], p[8]);
        ModelPart::new(polygons.collect(), children.collect(), pose)
    }
}

impl Source for Files {
    fn model(&self, layer: &Layer, poses: &[Pose]) -> Option<Arc<ModelPart>> {
        let mut model = self.part(self.0.get(layer.model)?);
        pose(&mut model, poses);
        Some(Arc::new(model))
    }

    fn block(&self, draw: &mut dyn BlockEntityDrawContext, id: &str) {
        let whole = [0.0, 0.0, 1.0, 1.0];
        if id == "minecraft:red_mushroom" {
            // `block/cross`: seen from both sides.
            let (low, high) = (0.5 - 0.45, 0.5 + 0.45);
            for (from, to) in [
                ([low, low], [high, high]),
                ([high, high], [low, low]),
                ([low, high], [high, low]),
                ([high, low], [low, high]),
            ] {
                let at = |[x, z]: [f32; 2], y| [x, y, z];
                let corners = [at(from, 1.0), at(from, 0.0), at(to, 0.0), at(to, 1.0)];
                draw.quad("block/red_mushroom", corners, whole, WHITE);
            }
            return;
        }
        let box_ = rekkit_hooks::model_box::block_box([0.0; 3], [1.0; 3]);
        for (corners, _) in box_ {
            let on = |axis: usize, value: f32| corners.iter().all(|corner| corner[axis] == value);
            let sprite = if on(1, 0.0) || on(1, 1.0) {
                "block/pumpkin_top"
            } else if on(2, 0.0) {
                "block/carved_pumpkin"
            } else {
                "block/pumpkin_side"
            };
            draw.quad(sprite, corners, whole, WHITE);
        }
    }
}

/// The places and the texture's places are each written once.
fn obj(quads: &[Quad]) -> String {
    fn index(known: &mut Vec<String>, line: String) -> usize {
        let at = known.iter().position(|one| *one == line);
        1 + at.unwrap_or_else(|| {
            known.push(line);
            known.len() - 1
        })
    }
    let short = |v: f32| {
        let text = format!("{v:.5}");
        let text = text.trim_end_matches('0').trim_end_matches('.');
        if text == "-0" {
            "0".to_owned()
        } else {
            text.to_owned()
        }
    };
    let (mut points, mut uvs, mut faces) = (Vec::new(), Vec::new(), String::new());
    let mut sprite = "";
    for quad in quads {
        if quad.sprite != sprite {
            sprite = &quad.sprite;
            writeln!(faces, "usemtl {sprite}").unwrap();
        }
        faces.push('f');
        for (corner, uv) in quad.corners.iter().zip(quad.uvs) {
            let point = index(&mut points, format!("v {}", corner.map(short).join(" ")));
            let uv = index(&mut uvs, format!("vt {}", uv.map(short).join(" ")));
            write!(faces, " {point}/{uv}").unwrap();
        }
        faces.push('\n');
    }
    let head = ["mtllib trophies.mtl".to_owned()];
    [&head[..], &points, &uvs].concat().join("\n") + "\n" + &faces
}

fn save(name: &str, text: &str) {
    let folder = std::env::var("ITEM_MODELS").expect("the folder of the models");
    std::fs::write(Path::new(&folder).join(name), text).unwrap();
}

/// Writes a model and answers the sprites on it.
fn save_model(name: &str, quads: &[Quad], render_type: &str) -> Vec<String> {
    save(&format!("{name}.obj"), &obj(quads));
    let model = json!({
        "parent": PARENT,
        "loader": "neoforge:obj",
        "model": format!("openblocks:models/item/trophy/{name}.obj"),
        "render_type": render_type,
    });
    save(
        &format!("{name}.json"),
        &(to_string_pretty(&model).unwrap() + "\n"),
    );
    quads.iter().map(|quad| quad.sprite.clone()).collect()
}

#[test]
#[ignore = "writes files, and needs the game's prepared resources"]
fn write_the_item_models() {
    let path = std::env::var("ENTITY_MODELS").expect("the path of entity-models.json");
    let files = Files(from_str(&std::fs::read_to_string(path).unwrap()).unwrap());
    let mut sprites = Vec::new();
    for kind in Trophy::all() {
        let mut record = Record::new();
        draw_mob(&files, &mut record, kind, ITEMS_FACE);
        let name = kind.mob().trim_start_matches("minecraft:");
        sprites.extend(save_model(name, &record.quads, "minecraft:cutout"));
        if let Some(clear) = mob(kind).clear {
            let mut record = Record::new();
            standing(&mut record, kind, ITEMS_FACE, |draw, mob| {
                let model = files.model(&clear, mob.poses).unwrap();
                draw.model_part(&model, clear.sprite, WHITE);
            });
            save_model("slime_outside", &record.quads, "minecraft:translucent");
        }
    }
    let materials: BTreeMap<_, _> = sprites.iter().map(|sprite| (sprite, ())).collect();
    let mut text = String::new();
    for sprite in materials.keys() {
        writeln!(text, "newmtl {sprite}\nmap_Kd {sprite}").unwrap();
    }
    save("trophies.mtl", &text);
}

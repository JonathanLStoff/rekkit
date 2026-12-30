pub type Faces = [bool; 6];

pub fn toggle_face(faces: &mut Faces, side: usize) {
    if let Some(face) = faces.get_mut(side) {
        *face = !*face;
    }
}

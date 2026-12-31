//! Reads the shape of a model at its highest level of detail.
//!
//! A model is split in three files: `.mdl` has the structure, `.vvd` has the
//! vertices and `.vtx` has the triangles. The layouts follow the public
//! `studio.h` and `optimize.h` of the Source SDK. The model is shown in the
//! first pose of its first animation, which is the idle one.

use crate::bytes::Reader;

/// Corner of a triangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelVertex {
    /// Position in Source units.
    pub position: [f32; 3],
    /// Direction the surface faces.
    pub normal: [f32; 3],
    /// Texture coordinates.
    pub uv: [f32; 2],
}

/// Triangles that share a material, three corners for each one.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelMesh {
    /// Material name, without the folder and the extension.
    pub material: String,
    /// Corners, clockwise when seen from outside.
    pub vertices: Vec<ModelVertex>,
}

/// Size of a vertex in the `.vvd` file.
const VERTEX_SIZE: usize = 48;

/// Size of a bone in the `.mdl` file.
const BONE_SIZE: usize = 216;

/// Largest number of items accepted in a list, far above what models have. It
/// keeps damaged files from exhausting the memory.
const MAX_ITEMS: usize = 1 << 20;

/// Folders where the materials of a model may be, in order.
pub fn material_folders(mdl: &[u8]) -> Option<Vec<String>> {
    let [count, start] = pair(mdl, 212)?;
    (0..count)
        .map(|index| {
            let at = Reader::at(mdl, start + index * 4).size()?;
            Reader::at(mdl, at).text()
        })
        .collect()
}

/// Decodes a model. Returns `None` if the files are damaged or not supported.
///
/// `skin` chooses among the sets of materials of the model.
pub fn decode(mdl: &[u8], vvd: &[u8], vtx: &[u8], skin: usize) -> Option<Vec<ModelMesh>> {
    if mdl.get(..4)? != b"IDST" || vvd.get(..4)? != b"IDSV" {
        return None;
    }
    let vertices = vertices(vvd, &pose(mdl)?)?;
    let materials = materials(mdl, skin)?;
    let mut meshes = Vec::new();
    // The two files describe the same tree: parts, models and meshes.
    let [part_count, parts] = pair(mdl, 232)?;
    let [_, vtx_parts] = pair(vtx, 28)?;
    for part in 0..part_count {
        let part_at = parts + part * 16;
        let vtx_part_at = vtx_parts + part * 8;
        let model_count = Reader::at(mdl, part_at + 4).size()?;
        // Only the first model of each part is visible by default.
        if model_count == 0 {
            continue;
        }
        let model_at = part_at + Reader::at(mdl, part_at + 12).size()?;
        let vtx_model_at = vtx_part_at + pair(vtx, vtx_part_at)?[1];
        let [mesh_count, first_mesh] = pair(mdl, model_at + 72)?;
        let first_vertex = Reader::at(mdl, model_at + 84).size()? / VERTEX_SIZE;
        // The first level of detail is the best one.
        let detail_at = vtx_model_at + pair(vtx, vtx_model_at)?[1];
        let vtx_meshes = detail_at + pair(vtx, detail_at)?[1];
        for mesh in 0..mesh_count {
            let mesh_at = model_at + first_mesh + mesh * 116;
            let material = Reader::at(mdl, mesh_at).size()?;
            let mesh_vertex = first_vertex + Reader::at(mdl, mesh_at + 12).size()?;
            let vtx_mesh_at = vtx_meshes + mesh * 9;
            let corners = triangles(vtx, vtx_mesh_at)?
                .into_iter()
                .map(|index| vertices.get(mesh_vertex + index).copied())
                .collect::<Option<_>>()?;
            meshes.push(ModelMesh {
                material: materials.get(material)?.clone(),
                vertices: corners,
            });
        }
    }
    Some(meshes)
}

/// Bone of a model in the first frame of the idle animation.
#[derive(Clone, Copy)]
struct Bone {
    /// Takes a point to the space of the bone, one row for each axis.
    to_bone: [[f32; 4]; 3],
    /// Rotation, as a quaternion with the real part at the end.
    rotation: [f32; 4],
    /// Position.
    position: [f32; 3],
}

/// Reads how the idle animation places each bone. Models are often built in
/// another position, with their parts taken apart.
fn pose(mdl: &[u8]) -> Option<Vec<Bone>> {
    let [count, first] = pair(mdl, 156)?;
    // A vertex only has one byte for the bone.
    let count = count.min(256);
    // At first relative to the parent.
    let mut bones = (0..count)
        .map(|index| {
            let at = first + index * BONE_SIZE;
            Some(Bone {
                position: floats(Reader::at(mdl, at + 32))?,
                rotation: floats(Reader::at(mdl, at + 44))?,
                to_bone: [
                    floats(Reader::at(mdl, at + 96))?,
                    floats(Reader::at(mdl, at + 112))?,
                    floats(Reader::at(mdl, at + 128))?,
                ],
            })
        })
        .collect::<Option<Vec<_>>>()?;
    animate(mdl, first, &mut bones)?;
    for index in 0..count {
        let parent = Reader::at(mdl, first + index * BONE_SIZE + 4).size()?;
        // The root has -1. A parent always comes before its children.
        if parent < index {
            let Bone {
                rotation, position, ..
            } = bones[parent];
            let bone = &mut bones[index];
            let moved = rotate(rotation, bone.position);
            bone.position = [0, 1, 2].map(|axis| moved[axis] + position[axis]);
            bone.rotation = combine(rotation, bone.rotation);
        }
    }
    Some(bones)
}

/// Changes the bones that the first animation moves to where they are in its
/// first frame. `first` is the place of the bones in the file.
fn animate(mdl: &[u8], first: usize, bones: &mut [Bone]) -> Option<()> {
    let [animations, description] = pair(mdl, 180)?;
    if animations == 0 {
        return Some(());
    }
    let [block, start] = pair(mdl, description + 52)?;
    // Other blocks are in another file. None of the elements needs them.
    if block != 0 {
        return Some(());
    }
    let mut at = description + start;
    loop {
        let mut data = Reader::at(mdl, at);
        let index = usize::from(data.u8()?);
        let flags = data.u8()?;
        let next = usize::from(data.u16()?);
        let Some(bone) = bones.get_mut(index) else {
            return Some(());
        };
        let bone_at = first + index * BONE_SIZE;
        let mut values = at + 4;
        if flags & 0x02 != 0 {
            bone.rotation = quaternion_48([data.u16()?, data.u16()?, data.u16()?]);
        } else if flags & 0x20 != 0 {
            let low = u64::from(data.u32()?);
            bone.rotation = quaternion_64(low | u64::from(data.u32()?) << 32);
        } else if flags & 0x08 != 0 {
            let rest = floats(Reader::at(mdl, bone_at + 60))?;
            let scale = floats(Reader::at(mdl, bone_at + 84))?;
            bone.rotation = from_angles(first_values(mdl, values, rest, scale)?);
            values += 6;
        }
        if flags & 0x01 != 0 {
            bone.position = [data.u16()?, data.u16()?, data.u16()?].map(half);
        } else if flags & 0x04 != 0 {
            let scale = floats(Reader::at(mdl, bone_at + 72))?;
            bone.position = first_values(mdl, values, bone.position, scale)?;
        }
        if next == 0 {
            return Some(());
        }
        at += next;
    }
}

/// Reads three numbers in the first frame, when each one has its own list of
/// values. The places of the lists are at `lists`.
fn first_values(mdl: &[u8], lists: usize, rest: [f32; 3], scale: [f32; 3]) -> Option<[f32; 3]> {
    let mut places = Reader::at(mdl, lists);
    let mut values = rest;
    for (value, scale) in values.iter_mut().zip(scale) {
        // Without a list the number never changes.
        let place = usize::from(places.u16()?);
        if place != 0 {
            // They come after the two bytes that tell how many there are.
            let change = Reader::at(mdl, lists + place + 2).u16()?;
            *value += f32::from(change.cast_signed()) * scale;
        }
    }
    Some(values)
}

impl Bone {
    /// Moves a vertex to its place.
    fn apply(&self, vertex: ModelVertex) -> ModelVertex {
        let to_bone = |[x, y, z]: [f32; 3], w: f32| {
            self.to_bone
                .map(|[a, b, c, d]| a.mul_add(x, b.mul_add(y, c.mul_add(z, d * w))))
        };
        let turned = rotate(self.rotation, to_bone(vertex.position, 1.0));
        ModelVertex {
            position: [0, 1, 2].map(|axis| turned[axis] + self.position[axis]),
            normal: rotate(self.rotation, to_bone(vertex.normal, 0.0)),
            uv: vertex.uv,
        }
    }
}

/// Reads some decimal numbers.
fn floats<const N: usize>(mut reader: Reader) -> Option<[f32; N]> {
    let mut numbers = [0.0; N];
    for number in &mut numbers {
        *number = f32::from_bits(reader.u32()?);
    }
    Some(numbers)
}

/// Turns a vector by a quaternion.
fn rotate([x, y, z, w]: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let axis = [x, y, z];
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let inner = cross(axis, v);
    let outer = cross(axis, [0, 1, 2].map(|i| inner[i] + w * v[i]));
    [0, 1, 2].map(|i| v[i] + 2.0 * outer[i])
}

/// Joins two rotations. The second one happens first.
fn combine(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// Unpacks a number stored in 16 bits.
fn half(bits: u16) -> f32 {
    let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
    let exponent = i32::from(bits >> 10 & 0x1f);
    let fraction = f32::from(bits & 0x3ff) / 1024.0;
    if exponent == 0 {
        sign * fraction * 2.0f32.powi(-14)
    } else {
        sign * (1.0 + fraction) * 2.0f32.powi(exponent - 15)
    }
}

/// Turns the angles around the X, Y and Z axes, in this order, into a
/// quaternion.
fn from_angles(angles: [f32; 3]) -> [f32; 4] {
    let [(sx, cx), (sy, cy), (sz, cz)] = angles.map(|angle| (angle / 2.0).sin_cos());
    [
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
        cx * cy * cz + sx * sy * sz,
    ]
}

/// Finds the real part, which the packed formats leave out except for its sign.
fn complete([x, y, z]: [f32; 3], negative: bool) -> [f32; 4] {
    let w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
    [x, y, z, if negative { -w } else { w }]
}

/// Unpacks a rotation stored in 48 bits.
fn quaternion_48([x, y, z]: [u16; 3]) -> [f32; 4] {
    let unpack = |bits: u16, half: f32| (f32::from(bits) - half) / half;
    let vector = [
        unpack(x, 32768.0),
        unpack(y, 32768.0),
        unpack(z & 0x7fff, 16384.0),
    ];
    complete(vector, z & 0x8000 != 0)
}

/// Unpacks a rotation stored in 64 bits.
fn quaternion_64(bits: u64) -> [f32; 4] {
    // 21 bits always fit exactly in a decimal number.
    let unpack = |shift: u32| ((bits >> shift & 0x1f_ffff) as f32 - 1_048_576.0) / 1_048_576.5;
    complete([unpack(0), unpack(21), unpack(42)], bits >> 63 != 0)
}

/// Reads two numbers in a row: usually the size and the place of a list.
fn pair(data: &[u8], at: usize) -> Option<[usize; 2]> {
    let mut reader = Reader::at(data, at);
    let pair = [reader.size()?, reader.size()?];
    // Sums of a few of these numbers cannot overflow.
    (pair[0] <= MAX_ITEMS && pair[1] <= u32::MAX as usize / 2).then_some(pair)
}

/// Material names in the order the meshes refer to them.
fn materials(mdl: &[u8], skin: usize) -> Option<Vec<String>> {
    let [count, start] = pair(mdl, 204)?;
    let names: Vec<String> = (0..count)
        .map(|index| {
            let at = start + index * 64;
            Reader::at(mdl, at + Reader::at(mdl, at).size()?).text()
        })
        .collect::<Option<_>>()?;
    let [slots, skins] = pair(mdl, 220)?;
    let table = Reader::at(mdl, 228).size()?;
    let skin = if skin < skins { skin } else { 0 };
    (0..slots)
        .map(|slot| {
            let index = Reader::at(mdl, table + (skin * slots + slot) * 2).u16()?;
            names.get(usize::from(index)).cloned()
        })
        .collect()
}

/// Reads every vertex of the best level of detail, moved by its bone.
///
/// shortcut: only the first bone of each vertex counts, which is enough for
/// machines. Mix the three of them for models with skin or cloth.
fn vertices(vvd: &[u8], bones: &[Bone]) -> Option<Vec<ModelVertex>> {
    let total = Reader::at(vvd, 16).size()?;
    let [fixups, fixup_table] = pair(vvd, 48)?;
    let data = Reader::at(vvd, 56).size()?;
    // Some files store the vertices in pieces that must be put in order.
    let ranges = if fixups == 0 {
        vec![(0, total)]
    } else {
        (0..fixups)
            .map(|index| {
                let [first, count] = pair(vvd, fixup_table + index * 12 + 4)?;
                Some((first, count))
            })
            .collect::<Option<_>>()?
    };
    let mut vertices = Vec::new();
    for (first, count) in ranges {
        for index in first..first.checked_add(count)? {
            let at = data + index * VERTEX_SIZE;
            let bone = usize::from(Reader::at(vvd, at + 12).u8()?);
            let mut reader = Reader::at(vvd, at + 16);
            let mut numbers = [0.0; 8];
            for number in &mut numbers {
                *number = f32::from_bits(reader.u32()?);
            }
            let [x, y, z, nx, ny, nz, u, v] = numbers;
            vertices.push(bones.get(bone)?.apply(ModelVertex {
                position: [x, y, z],
                normal: [nx, ny, nz],
                uv: [u, v],
            }));
        }
    }
    Some(vertices)
}

/// Lists the corners of the triangles of a mesh, as positions in the vertices
/// of that mesh.
fn triangles(vtx: &[u8], mesh_at: usize) -> Option<Vec<usize>> {
    let [groups, first_group] = pair(vtx, mesh_at)?;
    let mut corners = Vec::new();
    for group in 0..groups {
        let at = mesh_at + first_group + group * 25;
        let [_, group_vertices] = pair(vtx, at)?;
        let [indices, first_index] = pair(vtx, at + 8)?;
        for index in 0..indices {
            let vertex = Reader::at(vtx, at + first_index + index * 2).u16()?;
            let vertex_at = at + group_vertices + usize::from(vertex) * 9;
            corners.push(usize::from(Reader::at(vtx, vertex_at + 4).u16()?));
        }
    }
    Some(corners)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_rotations_turn_the_axes() {
        // Both formats with the rotation that most models of the game have,
        // which takes X to Y, Y to Z and Z to X.
        let half = (1_048_576 + 524_288) as u64;
        for rotation in [
            quaternion_48([0xbfff, 0xbfff, 0x6000]),
            quaternion_64(half | half << 21 | half << 42),
        ] {
            let turned = rotate(rotation, [1.0, 2.0, 3.0]);
            for (found, expected) in turned.into_iter().zip([3.0, 1.0, 2.0]) {
                assert!((found - expected).abs() < 0.001, "{turned:?}");
            }
        }
    }

    #[test]
    fn rotations_are_joined_in_order() {
        let quarter = std::f32::consts::FRAC_PI_2;
        // First around X, which takes Y to Z, and then around Z.
        let both = combine(
            from_angles([0.0, 0.0, quarter]),
            from_angles([quarter, 0.0, 0.0]),
        );
        for rotation in [both, from_angles([quarter, 0.0, quarter])] {
            let turned = rotate(rotation, [1.0, 2.0, 3.0]);
            for (found, expected) in turned.into_iter().zip([3.0, 1.0, 2.0]) {
                assert!((found - expected).abs() < 0.001, "{turned:?}");
            }
        }
        assert_eq!([0x3c00, 0xc100, 0x0000].map(half), [1.0, -2.5, 0.0]);
    }

    #[test]
    fn damaged_files_are_refused() {
        assert_eq!(decode(b"", b"", b"", 0), None);
        let mut mdl = b"IDST".to_vec();
        let mut vvd = b"IDSV".to_vec();
        mdl.resize(400, 0xff);
        vvd.resize(400, 0xff);
        assert_eq!(decode(&mdl, &vvd, &[0xff; 400], 0), None);
        assert_eq!(material_folders(&mdl), None);
    }
}

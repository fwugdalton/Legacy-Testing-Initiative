//! Reads the shape of a model at its highest level of detail.
//!
//! A model is split in three files: `.mdl` has the structure, `.vvd` has the
//! vertices and `.vtx` has the triangles. The layouts follow the public
//! `studio.h` and `optimize.h` of the Source SDK. Animations are ignored, so
//! the model is shown in the pose it was built in.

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
    let vertices = vertices(vvd)?;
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

/// Reads every vertex of the best level of detail.
fn vertices(vvd: &[u8]) -> Option<Vec<ModelVertex>> {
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
            let mut reader = Reader::at(vvd, data + index * VERTEX_SIZE + 16);
            let mut numbers = [0.0; 8];
            for number in &mut numbers {
                *number = f32::from_bits(reader.u32()?);
            }
            let [x, y, z, nx, ny, nz, u, v] = numbers;
            vertices.push(ModelVertex {
                position: [x, y, z],
                normal: [nx, ny, nz],
                uv: [u, v],
            });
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

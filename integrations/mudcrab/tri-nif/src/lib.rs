//! Converter adapter for Mudcrab's vendored NIF model before basis conversion.
#![forbid(unsafe_code)]
use mudcrab_character::{morph, tri::Head};
use project_wormhole_nif::model::all::{MorphTarget, StaticMesh};

/// Prepare a target for SkeletalMesh::morph_targets. Keep authored normals
/// unchanged because TRI supplies no normal deltas.
pub fn head_target(
    mesh: &StaticMesh,
    head: &Head,
    name: &str,
) -> Result<MorphTarget, &'static str> {
    if mesh.positions.len() != head.positions.len()
        || mesh
            .positions
            .iter()
            .zip(&head.positions)
            .any(|(point, base)| point.to_array() != *base)
        || mesh.triangles.len() != head.triangles.len()
        || mesh
            .triangles
            .iter()
            .zip(&head.triangles)
            .any(|(face, indices)| face.to_array().map(u32::from) != *indices)
    {
        return Err("TRI and NIF must have identical source geometry");
    }
    let target =
        morph::find(&head.morphs, name.as_bytes()).map_err(|_| "missing or ambiguous morph")?;
    let zeros = vec![[0.; 3]; mesh.positions.len()];
    let deltas = morph::evaluate(&zeros, &[(target, 1.)]).map_err(|_| "invalid target")?;
    Ok(MorphTarget {
        name: name.to_owned(),
        positions: deltas.into_iter().map(Into::into).collect(),
        normals: vec![Default::default(); mesh.positions.len()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mudcrab_character::tri::{Morph, Offsets};

    #[test]
    fn converts_signed_offsets_and_rejects_reordering() {
        let mut mesh = StaticMesh {
            name: None,
            positions: vec![
                [0., 0., 0.].into(),
                [1., 0., 0.].into(),
                [0., 1., 0.].into(),
            ],
            triangles: vec![[0, 1, 2].into()],
            normals: vec![],
            uvs: vec![],
            colors: vec![],
        };
        let head = Head {
            flags: 0,
            reserved: [0; 4],
            positions: mesh.positions.iter().map(|p| p.to_array()).collect(),
            triangles: vec![[0, 1, 2]],
            uvs: vec![],
            uv_triangles: vec![],
            morphs: vec![Morph {
                name: b"Nose".to_vec(),
                offsets: Offsets::Sparse(vec![(1, [0., -1., 2.])]),
            }],
        };
        let target = head_target(&mesh, &head, "Nose").unwrap();
        assert_eq!(target.positions[1].to_array(), [0., -1., 2.]);
        assert_eq!(target.normals.len(), 3);
        mesh.positions.swap(0, 1);
        assert!(head_target(&mesh, &head, "Nose").is_err());
    }
}

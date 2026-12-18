use bevy_asset::Assets;
use bevy_mesh::{Mesh, Mesh3d, PrimitiveTopology, VertexAttributeValues};
use mudcrab_character::tri::{Limits, Tri, decode};
use mudcrab_character_bevy::{Channel, Error, head_instance, update};

fn positions(mesh: &Mesh) -> &[[f32; 3]] {
    let VertexAttributeValues::Float32x3(points) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
    else {
        panic!()
    };
    points
}

#[test]
fn decoded_face_updates_only_one_actor_and_checks_winding() {
    let mut bytes = b"FRTRI003".to_vec();
    bytes.extend(
        [3, 1, 0, 0, 0, 1, 1, 1, 0, 0]
            .into_iter()
            .flat_map(u32::to_le_bytes),
    );
    bytes.resize(64, 0);
    bytes.extend(
        [0., 0., 0., 1., 0., 0., 0., 1., 0.]
            .into_iter()
            .flat_map(f32::to_le_bytes),
    );
    bytes.extend([0, 1, 2].into_iter().flat_map(u32::to_le_bytes));
    bytes.extend([0; 20]);
    bytes.extend(b"\x02\0\0\0A\0");
    bytes.extend(0.5f32.to_le_bytes());
    bytes.extend(
        [2, -4, 0, 0, 0, 0, 0, 0, 0]
            .into_iter()
            .flat_map(i16::to_le_bytes),
    );
    let Tri::Head(mut head) = decode(&bytes, Limits::default()).unwrap() else {
        panic!()
    };
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, head.positions.clone());
    let mut assets = Assets::default();
    let neutral = Mesh3d(assets.add(mesh));
    let instance = head_instance(&mut assets, &neutral, &head, &[0, 1, 2], &[(b"A", 0.5)]).unwrap();
    assert_eq!(
        positions(assets.get(&instance.0).unwrap())[0],
        [0.5, -1., 0.]
    );
    assert_eq!(positions(assets.get(&neutral.0).unwrap()), head.positions);
    head.triangles[0].swap(1, 2);
    assert_eq!(
        head_instance(&mut assets, &neutral, &head, &[0, 1, 2], &[]).unwrap_err(),
        Error::WrongMesh
    );
}

#[test]
fn body_and_uv_seams_are_atomic() {
    let mut data = b"PIRT".to_vec();
    for components in [&[2i16, -4, 0][..], &[1, 2][..]] {
        data.extend(b"\x01\0\x01S\x01\0\x01A");
        data.extend(0.5f32.to_le_bytes());
        data.extend([1, 0, 0, 0]);
        data.extend(components.iter().flat_map(|x| x.to_le_bytes()));
    }
    let Tri::Body(body) = decode(&data, Limits::default()).unwrap() else {
        panic!()
    };
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.; 3]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.; 2]; 3]);
    let xyz = [(&body.positions[0].morphs[0], 1.)];
    let uv = [(&body.uvs[0].morphs[0], 0.5)];
    let points = || Channel {
        base: &[[0.; 3]; 2],
        indices: &[0, 1, 0],
        targets: &xyz,
    };
    let failed = Channel {
        base: &[[0.; 2]; 2],
        indices: &[0, 2, 1],
        targets: &uv,
    };
    assert!(update(&mut mesh, points(), Some(failed)).is_err());
    assert_eq!(positions(&mesh), [[0.; 3]; 3]);
    let texture = Channel {
        base: &[[0.; 2]; 2],
        indices: &[0, 1, 1],
        targets: &uv,
    };
    update(&mut mesh, points(), Some(texture)).unwrap();
    assert_eq!(positions(&mesh), [[1., -2., 0.], [0.; 3], [1., -2., 0.]]);
    let VertexAttributeValues::Float32x2(values) = mesh.attribute(Mesh::ATTRIBUTE_UV_0).unwrap()
    else {
        panic!()
    };
    assert_eq!(values, &[[0.25, 0.5], [0.; 2], [0.; 2]]);
}

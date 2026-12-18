use mudcrab_tri::{Limits, Offsets, Tri, decode};

fn parse(bytes: &[u8]) -> Result<Tri, mudcrab_tri::Error> {
    decode(bytes, Limits::default())
}

fn header(counts: [u32; 10]) -> Vec<u8> {
    let mut bytes = b"FRTRI003".to_vec();
    bytes.extend(counts.into_iter().flat_map(u32::to_le_bytes));
    bytes.resize(64, 0);
    bytes
}

fn face() -> Vec<u8> {
    let mut bytes = header([1, 0, 0, 0, 0, 1, 1, 1, 0, 0]);
    bytes.extend(
        [10., 20., 30., 0., 0.]
            .into_iter()
            .flat_map(f32::to_le_bytes),
    );
    bytes.extend(b"\x02\0\0\0A\0");
    bytes.extend(0.5f32.to_le_bytes());
    bytes.extend([2, -4, 0].into_iter().flat_map(i16::to_le_bytes));
    bytes
}

fn table(components: &[i16]) -> Vec<u8> {
    let mut bytes = b"\x01\0\x01S\x01\0\x01A".to_vec();
    bytes.extend(0.5f32.to_le_bytes());
    bytes.extend([1, 0, 0, 0]);
    bytes.extend(components.iter().flat_map(|x| x.to_le_bytes()));
    bytes
}

#[test]
fn pynifly_reference_vectors() {
    let Tri::Head(head) = parse(&face()).unwrap() else {
        panic!()
    };
    assert_eq!(head.positions, [[10., 20., 30.]]);
    assert_eq!(head.morphs[0].name, b"A");
    let Offsets::Dense(values) = &head.morphs[0].offsets else {
        panic!()
    };
    assert_eq!(values, &[[1., -2., 0.]]);
    for magic in [b"PIRT", b"\0IRT"] {
        let mut data = magic.to_vec();
        data.extend(table(&[2, -4, 0]));
        data.extend([0, 0]);
        assert_eq!(parse(&data).is_ok(), magic == b"PIRT");
        let Tri::Body(body) = decode(
            &data,
            Limits {
                allow_zero_magic: true,
                ..Limits::default()
            },
        )
        .unwrap() else {
            panic!()
        };
        assert_eq!(body.positions[0].name, b"S");
        let Offsets::Sparse(values) = &body.positions[0].morphs[0].offsets else {
            panic!()
        };
        assert_eq!(values, &[(0, [1., -2., 0.])]);
    }
}

#[test]
fn uv_only_and_signed_extremes() {
    let mut data = b"PIRT\0\0".to_vec();
    data.extend(table(&[i16::MIN, 3]));
    let Tri::Body(body) = parse(&data).unwrap() else {
        panic!()
    };
    let Offsets::Sparse(values) = &body.uvs[0].morphs[0].offsets else {
        panic!()
    };
    assert_eq!(values, &[(0, [-16384., 1.5])]);
}

#[test]
fn two_modifiers_share_one_absolute_pool() {
    let mut data = header([1, 0, 0, 0, 0, 0, 0, 0, 2, 2]);
    data.extend(
        [1., 2., 3., 2., 2., 3., 0., 2., 3.]
            .into_iter()
            .flat_map(f32::to_le_bytes),
    );
    for name in b"AB" {
        data.extend([2, 0, 0, 0, *name, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
    }
    let Tri::Head(head) = parse(&data).unwrap() else {
        panic!()
    };
    for (target, x) in head.morphs.iter().zip([1., -1.]) {
        let Offsets::Sparse(values) = &target.offsets else {
            panic!()
        };
        assert_eq!(values, &[(0, [x, 0., 0.])]);
    }
    *data.last_mut().unwrap() = 1;
    assert!(parse(&data).is_err());
    data[44] = 1;
    assert!(parse(&data).is_err());
}

#[test]
fn independent_texture_indices() {
    let mut data = header([3, 1, 0, 0, 0, 1, 1, 0, 0, 0]);
    data.resize(100, 0);
    data.extend([0, 1, 2].into_iter().flat_map(u32::to_le_bytes));
    data.extend([0; 20]);
    let Tri::Head(head) = parse(&data).unwrap() else {
        panic!()
    };
    assert_eq!(head.triangles, [[0, 1, 2]]);
    assert_eq!(head.uv_triangles, [[0; 3]]);
    *data.last_mut().unwrap() = 1;
    assert!(parse(&data).is_err());
}

#[test]
fn reject_truncations_and_trailing_data() {
    let mut body = b"PIRT".to_vec();
    body.extend(table(&[2, -4, 0]));
    let boundary = body.len();
    body.extend(table(&[1, 2]));
    for mut bytes in [face(), body] {
        for end in 0..bytes.len() {
            let valid = bytes.starts_with(b"PIRT") && end == boundary;
            assert_eq!(parse(&bytes[..end]).is_ok(), valid, "at {end}");
        }
        bytes.push(0);
        assert!(parse(&bytes).is_err());
    }
}

#[test]
fn malformed_counts_names_values_and_budgets() {
    for (offset, invalid) in [
        (8, u32::MAX),
        (16, 1),
        (64, f32::NAN.to_bits()),
        (84, 0),
        (90, f32::MAX.to_bits()),
    ] {
        let mut bytes = face();
        bytes[offset..offset + 4].copy_from_slice(&invalid.to_le_bytes());
        assert!(parse(&bytes).is_err());
    }
    let mut bytes = face();
    bytes[89] = 1;
    assert!(parse(&bytes).is_err());
    for limits in [
        Limits {
            storage_bytes: 1,
            ..Default::default()
        },
        Limits {
            entries: 1,
            ..Default::default()
        },
        Limits {
            input_bytes: 1,
            ..Default::default()
        },
        Limits {
            name_bytes: 1,
            ..Default::default()
        },
    ] {
        assert!(decode(&face(), limits).is_err());
    }
    let mut bytes = b"PIRT".to_vec();
    bytes.extend(table(&[1, 2, 3]));
    bytes[16] = 2;
    bytes.extend([0; 8]);
    assert_eq!(parse(&bytes).unwrap_err().reason, "duplicate sparse index");
}

#[test]
fn same_target_name_in_different_shapes_stays_scoped() {
    let mut bytes = b"PIRT\x02\0".to_vec();
    let first = table(&[0, 0, 0]);
    let mut second = table(&[1, 2, 3]);
    second[3] = b'T';
    bytes.extend_from_slice(&first[2..]);
    bytes.extend_from_slice(&second[2..]);
    let Tri::Body(body) = parse(&bytes).unwrap() else {
        panic!()
    };
    assert_eq!(body.positions.len(), 2);
    assert_eq!(body.positions[1].name, b"T");
    let Offsets::Sparse(values) = &body.positions[0].morphs[0].offsets else {
        panic!()
    };
    assert_eq!(values, &[(0, [0.; 3])]);
}

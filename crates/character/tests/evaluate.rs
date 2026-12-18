use mudcrab_character::{
    morph::{Error, evaluate, expand, find},
    tri::{Morph, Offsets},
};

#[test]
fn combine_and_reset_without_drift() {
    let base = [[10., 20., 30.]];
    let dense = Morph {
        name: b"A".to_vec(),
        offsets: Offsets::Dense(vec![[1., -2., 0.]]),
    };
    let sparse = Morph {
        name: b"B".to_vec(),
        offsets: Offsets::Sparse(vec![(0, [2., 0., 1.])]),
    };
    let posed = evaluate(&base, &[(&dense, 0.5), (&sparse, -1.)]).unwrap();
    assert_eq!(posed, [[8.5, 19., 29.]]);
    assert_eq!(expand(&posed, &[0, 0]).unwrap(), [posed[0]; 2]);
    assert_eq!(evaluate(&base, &[(&dense, 0.)]).unwrap(), base);
    assert_eq!(evaluate(&base, &[]).unwrap(), base);
    assert_eq!(
        evaluate(&base, &[(&dense, f32::NAN)]),
        Err(Error::NonFinite)
    );
    assert_eq!(evaluate(&[], &[(&dense, 1.)]), Err(Error::WrongVertexCount));
    assert_eq!(evaluate(&[], &[(&sparse, 1.)]), Err(Error::InvalidIndex));
}

#[test]
fn duplicate_names_are_ambiguous() {
    let target = || Morph::<2> {
        name: b"UV".to_vec(),
        offsets: Offsets::Sparse(vec![]),
    };
    let targets = [target(), target()];
    assert_eq!(find(&targets, b"UV").unwrap_err(), Error::AmbiguousName);
    assert_eq!(find(&targets, b"uv").unwrap_err(), Error::UnknownName);
}

//! Evaluate in source space, without changing the neutral mesh.
use crate::tri::{Morph, Offsets};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnknownName,
    AmbiguousName,
    WrongVertexCount,
    InvalidIndex,
    NonFinite,
}

/// Names are case-sensitive bytes. Resolve within one shape and channel.
pub fn find<'a, const N: usize>(
    targets: &'a [Morph<N>],
    name: &[u8],
) -> Result<&'a Morph<N>, Error> {
    let mut matching = targets.iter().filter(|target| target.name == name);
    let target = matching.next().ok_or(Error::UnknownName)?;
    if matching.next().is_some() {
        return Err(Error::AmbiguousName);
    }
    Ok(target)
}

/// Use an empty target list to restore the neutral pose. Weights can be signed.
pub fn evaluate<const N: usize>(
    base: &[[f32; N]],
    active: &[(&Morph<N>, f32)],
) -> Result<Vec<[f32; N]>, Error> {
    let mut output = base.to_vec();
    for &(target, weight) in active {
        if !weight.is_finite() {
            return Err(Error::NonFinite);
        }
        let add = |point: &mut [f32; N], delta: &[f32; N]| {
            for axis in 0..N {
                point[axis] += delta[axis] * weight;
            }
        };
        match &target.offsets {
            Offsets::Dense(values) => {
                if values.len() != base.len() {
                    return Err(Error::WrongVertexCount);
                }
                for (point, delta) in output.iter_mut().zip(values) {
                    add(point, delta);
                }
            }
            Offsets::Sparse(values) => {
                for (index, delta) in values {
                    add(
                        output.get_mut(*index as usize).ok_or(Error::InvalidIndex)?,
                        delta,
                    );
                }
            }
        }
    }
    if output.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::NonFinite);
    }
    Ok(output)
}

/// Expand source data after conversion has split vertices at seams.
pub fn expand<const N: usize>(
    source: &[[f32; N]],
    render_to_source: &[u32],
) -> Result<Vec<[f32; N]>, Error> {
    render_to_source
        .iter()
        .map(|&i| source.get(i as usize).copied().ok_or(Error::InvalidIndex))
        .collect()
}

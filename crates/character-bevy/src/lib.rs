//! CPU mesh editing for an actor-local Bevy mesh retained in the main world.
#![forbid(unsafe_code)]
use bevy_mesh::{Mesh, VertexAttributeValues};
use mudcrab_character::{morph, tri::Morph};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    AttributeUnavailable,
    WrongMesh,
    Morph(morph::Error),
}

impl From<morph::Error> for Error {
    fn from(error: morph::Error) -> Self {
        Self::Morph(error)
    }
}

/// Neutral source coordinates and the converter's render-to-source correspondence.
/// Supply coordinates and deltas in the same local space as the mesh.
pub struct Channel<'a, const N: usize> {
    pub base: &'a [[f32; N]],
    pub indices: &'a [u32],
    pub targets: &'a [(&'a Morph<N>, f32)],
}

impl<const N: usize> Channel<'_, N> {
    fn values(&self) -> Result<Vec<[f32; N]>, Error> {
        let source = morph::evaluate(self.base, self.targets)?;
        Ok(morph::expand(&source, self.indices)?)
    }
}

/// Rebuild from neutral geometry and preserve the original on any failure.
/// The caller owns topology verification and asset isolation.
pub fn update(
    mesh: &mut Mesh,
    positions: Channel<3>,
    uvs: Option<Channel<2>>,
) -> Result<(), Error> {
    let Ok(VertexAttributeValues::Float32x3(current)) =
        mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Err(Error::AttributeUnavailable);
    };
    if positions.indices.len() != current.len() {
        return Err(Error::WrongMesh);
    }
    let points = positions.values()?;
    let texture = if let Some(channel) = uvs {
        let Ok(VertexAttributeValues::Float32x2(existing)) =
            mesh.try_attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            return Err(Error::AttributeUnavailable);
        };
        if existing.len() != points.len() || channel.indices.len() != points.len() {
            return Err(Error::WrongMesh);
        }
        Some(channel.values()?)
    } else {
        None
    };
    let mut edited = mesh.clone();
    edited
        .try_insert_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .map_err(|_| Error::AttributeUnavailable)?;
    if let Some(texture) = texture {
        edited
            .try_insert_attribute(Mesh::ATTRIBUTE_UV_0, texture)
            .map_err(|_| Error::AttributeUnavailable)?;
    }
    *mesh = edited;
    Ok(())
}

use bevy_asset::Assets;
use bevy_mesh::{Mesh3d, PrimitiveTopology};
use mudcrab_character::tri::Head;

/// Create an actor-specific Mesh3d from a neutral, loaded head primitive.
/// Pass the original handle on every edit. Only accepts unchanged local axes,
/// triangle order and winding. A converter must supply the seam correspondence.
pub fn head_instance(
    meshes: &mut Assets<Mesh>,
    neutral: &Mesh3d,
    head: &Head,
    indices: &[u32],
    weights: &[(&[u8], f32)],
) -> Result<Mesh3d, Error> {
    let mesh = meshes.get(&neutral.0).ok_or(Error::AttributeUnavailable)?;
    let Ok(VertexAttributeValues::Float32x3(base)) = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Err(Error::AttributeUnavailable);
    };
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList
        || base.len() != indices.len()
        || base
            .iter()
            .zip(indices)
            .any(|(point, &index)| head.positions.get(index as usize) != Some(point))
    {
        return Err(Error::WrongMesh);
    }
    let topology = mesh
        .try_indices_option()
        .map_err(|_| Error::AttributeUnavailable)?;
    let mut expected = head.triangles.iter().flatten();
    let mut matches = |index: usize| {
        if let Some(source) = indices.get(index) {
            expected.next() == Some(source)
        } else {
            false
        }
    };
    let valid = match topology {
        Some(values) => values.iter().all(&mut matches),
        None => (0..base.len()).all(&mut matches),
    };
    if !valid || expected.next().is_some() {
        return Err(Error::WrongMesh);
    }
    let active = weights
        .iter()
        .map(|&(name, weight)| Ok((morph::find(&head.morphs, name)?, weight)))
        .collect::<Result<Vec<_>, Error>>()?;
    let points = Channel {
        base: &head.positions,
        indices,
        targets: &active,
    }
    .values()?;
    let mut edited = mesh.clone();
    edited
        .try_insert_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .map_err(|_| Error::AttributeUnavailable)?;
    Ok(Mesh3d(meshes.add(edited)))
}

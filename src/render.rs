//! Conversion from CPU-side greedy chunk meshes to Bevy render meshes.

use bevy::{
    render::render_asset::RenderAssetUsages,
    prelude::Mesh,
    render::mesh::{Indices, PrimitiveTopology},
};

use crate::{
    mesh::ChunkMesh,
    voxel::BlockId,
};

/// Convert the selected block material's quads into a renderable triangle mesh.
///
/// Vertex positions remain chunk-local; the renderer places the resulting mesh
/// entity at the chunk's world-space origin. Returns None when the material has
/// no visible faces in this chunk.
pub fn build_bevy_mesh(chunk: &ChunkMesh, block: BlockId) -> Option<Mesh> {
    let selected: Vec<_> = chunk.quads.iter().filter(|quad| quad.block == block).collect();
    if selected.is_empty() {
        return None;
    }

    let mut positions = Vec::<[f32; 3]>::with_capacity(selected.len() * 4);
    let mut normals = Vec::<[f32; 3]>::with_capacity(selected.len() * 4);
    let mut uvs = Vec::<[f32; 2]>::with_capacity(selected.len() * 4);
    let mut indices = Vec::<u32>::with_capacity(selected.len() * 6);

    for quad in selected {
        let axis = quad.normal.iter().position(|value| *value != 0)
            .expect("mesh quad must have one non-zero normal component");
        let u_axis = (axis + 1) % 3;
        let v_axis = (axis + 2) % 3;

        let p00 = quad.origin.map(f32::from);
        let mut p10 = p00;
        let mut p11 = p00;
        let mut p01 = p00;

        p10[u_axis] += f32::from(quad.width);
        p11[u_axis] += f32::from(quad.width);
        p11[v_axis] += f32::from(quad.height);
        p01[v_axis] += f32::from(quad.height);

        let corners = if quad.normal[axis] > 0 {
            [p00, p10, p11, p01]
        } else {
            [p00, p01, p11, p10]
        };

        let normal = quad.normal.map(f32::from);
        let width = f32::from(quad.width);
        let height = f32::from(quad.height);
        let face_uvs = if quad.normal[axis] > 0 {
            [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]]
        } else {
            [[0.0, 0.0], [0.0, height], [width, height], [width, 0.0]]
        };

        let base = positions.len() as u32;
        positions.extend(corners);
        normals.extend([normal; 4]);
        uvs.extend(face_uvs);
        indices.extend([
            base, base + 1, base + 2,
            base, base + 2, base + 3,
        ]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    Some(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{prelude::Vec3, render::mesh::{Indices, VertexAttributeValues}};

    use crate::{
        mesh::build_chunk_mesh,
        voxel::{BlockPos, VoxelWorld, GRASS, STONE},
    };

    #[test]
    fn one_block_generates_four_vertices_per_face_and_six_indices_per_face() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), STONE);
        let chunk = build_chunk_mesh(&world, crate::voxel::ChunkPos::new(0, 0, 0));
        let render_mesh = build_bevy_mesh(&chunk, STONE).expect("stone mesh");

        let positions = match render_mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() {
            VertexAttributeValues::Float32x3(values) => values,
            other => panic!("unexpected position attribute: {other:?}"),
        };
        assert_eq!(positions.len(), 24);
        match render_mesh.indices().unwrap() {
            Indices::U32(values) => assert_eq!(values.len(), 36),
            other => panic!("unexpected index format: {other:?}"),
        }
    }

    #[test]
    fn material_without_visible_faces_produces_no_mesh() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), STONE);
        let chunk = build_chunk_mesh(&world, crate::voxel::ChunkPos::new(0, 0, 0));
        assert!(build_bevy_mesh(&chunk, GRASS).is_none());
    }

    #[test]
    fn generated_triangle_winding_matches_outward_face_normals() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), STONE);
        let chunk = build_chunk_mesh(&world, crate::voxel::ChunkPos::new(0, 0, 0));
        let render_mesh = build_bevy_mesh(&chunk, STONE).unwrap();
        let positions = match render_mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() {
            VertexAttributeValues::Float32x3(values) => values,
            _ => unreachable!(),
        };
        let normals = match render_mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap() {
            VertexAttributeValues::Float32x3(values) => values,
            _ => unreachable!(),
        };
        let indices = match render_mesh.indices().unwrap() {
            Indices::U32(values) => values,
            _ => unreachable!(),
        };

        for triangle in indices.chunks_exact(3) {
            let a = Vec3::from_array(positions[triangle[0] as usize]);
            let b = Vec3::from_array(positions[triangle[1] as usize]);
            let c = Vec3::from_array(positions[triangle[2] as usize]);
            let geometric_normal = (b - a).cross(c - a).normalize();
            let expected = Vec3::from_array(normals[triangle[0] as usize]);
            assert!(geometric_normal.dot(expected) > 0.99);
        }
    }
}

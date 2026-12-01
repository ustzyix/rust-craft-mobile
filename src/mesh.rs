//! Deterministic greedy meshing for server-owned voxel chunk data.
//!
//! This module produces plain mesh descriptions only. It does not create Bevy
//! render assets/entities and never changes authoritative world data.

use crate::voxel::{
    BlockId, BlockPos, ChunkPos, VoxelWorld, AIR, CHUNK_SIZE,
};

/// One axis-aligned rectangle representing a run of coplanar visible block faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshQuad {
    pub block: BlockId,
    /// Outward normal, with exactly one component equal to -1 or 1.
    pub normal: [i8; 3],
    /// Lower corner in chunk-local block coordinates; face plane may equal 16.
    pub origin: [u8; 3],
    /// Rectangle extents along the two axes perpendicular to the normal.
    pub width: u8,
    pub height: u8,
}

/// CPU-side chunk mesh description. Positions are local to the chunk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChunkMesh {
    pub quads: Vec<MeshQuad>,
}

impl ChunkMesh {
    pub fn quad_count(&self) -> usize {
        self.quads.len()
    }

    pub fn is_empty(&self) -> bool {
        self.quads.is_empty()
    }
}

/// Build a deterministic greedy mesh for a loaded chunk.
///
/// A missing neighboring chunk is treated as AIR, so its boundary remains
/// visible until that neighbor is loaded and the mesh is rebuilt. Faces
/// between two loaded solid blocks are culled, including across chunk edges.
pub fn build_chunk_mesh(world: &VoxelWorld, chunk_pos: ChunkPos) -> ChunkMesh {
    if world.chunk(chunk_pos).is_none() {
        return ChunkMesh::default();
    }

    let mut mesh = ChunkMesh::default();
    let size = CHUNK_SIZE as i32;
    let origin = [
        i64::from(chunk_pos.x) * i64::from(size),
        i64::from(chunk_pos.y) * i64::from(size),
        i64::from(chunk_pos.z) * i64::from(size),
    ];

    // Sweep X, Y, then Z. For each plane, build a 2D mask and merge equal
    // block/normal cells into maximal rectangles in stable scan order.
    for axis in 0..3 {
        let u_axis = (axis + 1) % 3;
        let v_axis = (axis + 2) % 3;

        for slice in -1..size {
            let plane = slice + 1;
            let mut mask = vec![None; CHUNK_SIZE * CHUNK_SIZE];

            for v in 0..size {
                for u in 0..size {
                    let mut a = [0_i32; 3];
                    let mut b = [0_i32; 3];
                    a[axis] = slice;
                    b[axis] = slice + 1;
                    a[u_axis] = u;
                    b[u_axis] = u;
                    a[v_axis] = v;
                    b[v_axis] = v;

                    let block_a = sample_local(world, origin, a);
                    let block_b = sample_local(world, origin, b);
                    // Emit a face only when its solid block belongs to this
                    // chunk. Neighbor samples are used for occlusion, not ownership.
                    let face = if slice >= 0 && block_a != AIR && block_b == AIR {
                        Some((block_a, 1_i8))
                    } else if slice + 1 < size && block_a == AIR && block_b != AIR {
                        Some((block_b, -1_i8))
                    } else {
                        None
                    };
                    mask[(v as usize) * CHUNK_SIZE + u as usize] = face;
                }
            }

            // Greedy rectangle extraction. Width is merged first, then height.
            for v in 0..CHUNK_SIZE {
                let mut u = 0;
                while u < CHUNK_SIZE {
                    let index = v * CHUNK_SIZE + u;
                    let Some((block, sign)) = mask[index] else {
                        u += 1;
                        continue;
                    };

                    let mut width = 1;
                    while u + width < CHUNK_SIZE
                        && mask[v * CHUNK_SIZE + u + width] == Some((block, sign))
                    {
                        width += 1;
                    }

                    let mut height = 1;
                    'height: while v + height < CHUNK_SIZE {
                        for offset in 0..width {
                            if mask[(v + height) * CHUNK_SIZE + u + offset]
                                != Some((block, sign))
                            {
                                break 'height;
                            }
                        }
                        height += 1;
                    }

                    let mut quad_origin = [0_u8; 3];
                    quad_origin[axis] = plane as u8;
                    quad_origin[u_axis] = u as u8;
                    quad_origin[v_axis] = v as u8;
                    let mut normal = [0_i8; 3];
                    normal[axis] = sign;
                    mesh.quads.push(MeshQuad {
                        block,
                        normal,
                        origin: quad_origin,
                        width: width as u8,
                        height: height as u8,
                    });

                    for row in 0..height {
                        for column in 0..width {
                            mask[(v + row) * CHUNK_SIZE + u + column] = None;
                        }
                    }
                    u += width;
                }
            }
        }
    }

    mesh
}

fn sample_local(world: &VoxelWorld, chunk_origin: [i64; 3], local: [i32; 3]) -> BlockId {
    let coords = [
        chunk_origin[0] + i64::from(local[0]),
        chunk_origin[1] + i64::from(local[1]),
        chunk_origin[2] + i64::from(local[2]),
    ];
    let pos = BlockPos::new(
        coords[0].clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
        coords[1].clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
        coords[2].clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
    );
    world.get_block(pos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voxel::{DIRT, GRASS, STONE};

    #[test]
    fn one_solid_block_has_six_visible_quads() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), STONE);
        let mesh = build_chunk_mesh(&world, ChunkPos::new(0, 0, 0));
        assert_eq!(mesh.quad_count(), 6);
    }

    #[test]
    fn two_adjacent_blocks_have_ten_visible_quads() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), STONE);
        world.set_block(BlockPos::new(1, 0, 0), STONE);
        let mesh = build_chunk_mesh(&world, ChunkPos::new(0, 0, 0));
        assert_eq!(mesh.quad_count(), 6); // greedy merges coplanar outer faces
        let unit_faces: usize = mesh.quads.iter()
            .map(|quad| usize::from(quad.width) * usize::from(quad.height))
            .sum();
        assert_eq!(unit_faces, 10);
    }

    #[test]
    fn solid_chunk_greedy_mesh_is_six_quads() {
        let mut world = VoxelWorld::default();
        for y in 0..CHUNK_SIZE as i32 {
            for z in 0..CHUNK_SIZE as i32 {
                for x in 0..CHUNK_SIZE as i32 {
                    world.set_block(BlockPos::new(x, y, z), STONE);
                }
            }
        }
        let mesh = build_chunk_mesh(&world, ChunkPos::new(0, 0, 0));
        assert_eq!(mesh.quad_count(), 6);
        assert!(mesh.quads.iter().all(|quad| quad.width == 16 && quad.height == 16));
    }

    #[test]
    fn absent_neighbor_exposes_chunk_boundary() {
        let mut world = VoxelWorld::default();
        for y in 0..CHUNK_SIZE as i32 {
            for z in 0..CHUNK_SIZE as i32 {
                for x in 0..CHUNK_SIZE as i32 {
                    world.set_block(BlockPos::new(x, y, z), GRASS);
                }
            }
        }
        let mesh = build_chunk_mesh(&world, ChunkPos::new(0, 0, 0));
        assert_eq!(mesh.quad_count(), 6);
        assert!(mesh.quads.iter().any(|quad| quad.normal == [1, 0, 0]));
    }

    #[test]
    fn loaded_solid_neighbor_culls_shared_chunk_boundary() {
        let mut world = VoxelWorld::default();
        for y in 0..CHUNK_SIZE as i32 {
            for z in 0..CHUNK_SIZE as i32 {
                for x in 0..(CHUNK_SIZE as i32 * 2) {
                    world.set_block(BlockPos::new(x, y, z), DIRT);
                }
            }
        }
        let left = build_chunk_mesh(&world, ChunkPos::new(0, 0, 0));
        let right = build_chunk_mesh(&world, ChunkPos::new(1, 0, 0));
        assert!(!left.quads.iter().any(|quad| quad.normal == [1, 0, 0]));
        assert!(!right.quads.iter().any(|quad| quad.normal == [-1, 0, 0]));
    }

    #[test]
    fn negative_chunk_coordinates_use_world_neighbor_sampling() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(-1, 0, 0), STONE);
        world.set_block(BlockPos::new(-2, 0, 0), STONE);
        let mesh = build_chunk_mesh(&world, ChunkPos::new(-1, 0, 0));
        assert_eq!(mesh.quad_count(), 6);
        let unit_faces: usize = mesh.quads.iter()
            .map(|quad| usize::from(quad.width) * usize::from(quad.height))
            .sum();
        assert_eq!(unit_faces, 10);
    }

    #[test]
    fn mesh_does_not_include_positive_neighbor_owned_boundary_face() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), STONE);
        world.set_block(BlockPos::new(16, 0, 0), DIRT);

        let mesh = build_chunk_mesh(&world, ChunkPos::new(0, 0, 0));
        assert!(!mesh.quads.iter().any(|quad| {
            quad.normal == [-1, 0, 0] && quad.origin[0] == 16
        }));
    }

    #[test]
    fn mesh_does_not_include_negative_neighbor_owned_boundary_face() {
        let mut world = VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), STONE);
        world.set_block(BlockPos::new(-1, 0, 0), DIRT);

        let mesh = build_chunk_mesh(&world, ChunkPos::new(0, 0, 0));
        assert!(!mesh.quads.iter().any(|quad| {
            quad.normal == [1, 0, 0] && quad.origin[0] == 0
        }));
    }

    #[test]
    fn missing_chunk_produces_empty_mesh() {
        let world = VoxelWorld::default();
        assert!(build_chunk_mesh(&world, ChunkPos::new(7, 0, 0)).is_empty());
    }
}

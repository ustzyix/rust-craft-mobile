//! Core voxel data model. Rendering and world generation are deliberately kept
//! out of this module so the same authoritative data can be used by the
//! in-process server now and a networked server later.

use bevy::prelude::Resource;
use std::collections::HashMap;

/// Edge length of a cubic world chunk, in blocks.
pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

/// Stable numeric block identifier. Zero is reserved for empty space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BlockId(pub u16);

pub const AIR: BlockId = BlockId(0);
pub const GRASS: BlockId = BlockId(1);
pub const DIRT: BlockId = BlockId(2);
pub const STONE: BlockId = BlockId(3);

/// Integer position in world-block coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Convert a world position into its chunk and in-chunk coordinates.
    /// Euclidean division is required so negative positions map correctly.
    pub fn split(self) -> (ChunkPos, LocalBlockPos) {
        let size = CHUNK_SIZE as i32;
        let chunk = ChunkPos::new(
            self.x.div_euclid(size),
            self.y.div_euclid(size),
            self.z.div_euclid(size),
        );
        let local = LocalBlockPos::new(
            self.x.rem_euclid(size) as u8,
            self.y.rem_euclid(size) as u8,
            self.z.rem_euclid(size) as u8,
        );
        (chunk, local)
    }
}

/// Integer position of a chunk in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ChunkPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

/// Coordinates constrained to the range 0..CHUNK_SIZE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalBlockPos {
    pub x: u8,
    pub y: u8,
    pub z: u8,
}

impl LocalBlockPos {
    pub fn new(x: u8, y: u8, z: u8) -> Self {
        assert!(
            (x as usize) < CHUNK_SIZE
                && (y as usize) < CHUNK_SIZE
                && (z as usize) < CHUNK_SIZE,
            "local block coordinates must be inside a chunk"
        );
        Self { x, y, z }
    }

    /// X-major, then Z, then Y storage order.
    pub fn index(self) -> usize {
        (self.y as usize * CHUNK_SIZE + self.z as usize) * CHUNK_SIZE
            + self.x as usize
    }
}

/// Authoritative block storage for one chunk. This is data only: no Bevy
/// entity or mesh is allocated per block.
#[derive(Debug, Clone)]
pub struct VoxelChunk {
    blocks: Box<[BlockId; CHUNK_VOLUME]>,
    revision: u64,
}

impl Default for VoxelChunk {
    fn default() -> Self {
        Self {
            blocks: Box::new([AIR; CHUNK_VOLUME]),
            revision: 0,
        }
    }
}

impl VoxelChunk {
    pub fn get(&self, pos: LocalBlockPos) -> BlockId {
        self.blocks[pos.index()]
    }

    /// Set a block and return whether the stored value changed.
    pub fn set(&mut self, pos: LocalBlockPos, block: BlockId) -> bool {
        let index = pos.index();
        if self.blocks[index] == block {
            return false;
        }
        self.blocks[index] = block;
        self.revision = self.revision.wrapping_add(1);
        true
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.iter().all(|block| *block == AIR)
    }
}

/// Server-owned world data. Client rendering consumes snapshots/updates and
/// must not become the authority for block state.
#[derive(Debug, Default, Resource)]
pub struct VoxelWorld {
    chunks: HashMap<ChunkPos, VoxelChunk>,
}

impl VoxelWorld {
    pub fn chunk(&self, pos: ChunkPos) -> Option<&VoxelChunk> {
        self.chunks.get(&pos)
    }

    pub fn chunk_mut(&mut self, pos: ChunkPos) -> &mut VoxelChunk {
        self.chunks.entry(pos).or_default()
    }

    pub fn get_block(&self, pos: BlockPos) -> BlockId {
        let (chunk_pos, local_pos) = pos.split();
        self.chunk(chunk_pos)
            .map(|chunk| chunk.get(local_pos))
            .unwrap_or(AIR)
    }

    /// Set a world block. Returns true only when its value changes.
    pub fn set_block(&mut self, pos: BlockPos, block: BlockId) -> bool {
        let (chunk_pos, local_pos) = pos.split();
        self.chunk_mut(chunk_pos).set(local_pos, block)
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_contains_exactly_sixteen_cubed_blocks() {
        assert_eq!(CHUNK_VOLUME, 4096);
        assert_eq!(LocalBlockPos::new(15, 15, 15).index(), CHUNK_VOLUME - 1);
    }

    #[test]
    fn world_coordinates_split_across_positive_chunk_boundary() {
        let (chunk, local) = BlockPos::new(16, 31, 32).split();
        assert_eq!(chunk, ChunkPos::new(1, 1, 2));
        assert_eq!(local, LocalBlockPos::new(0, 15, 0));
    }

    #[test]
    fn negative_world_coordinates_use_euclidean_chunk_mapping() {
        let (chunk, local) = BlockPos::new(-1, -16, -17).split();
        assert_eq!(chunk, ChunkPos::new(-1, -1, -2));
        assert_eq!(local, LocalBlockPos::new(15, 0, 15));
    }

    #[test]
    fn chunk_defaults_to_air_and_tracks_changes() {
        let mut chunk = VoxelChunk::default();
        let pos = LocalBlockPos::new(3, 4, 5);
        assert_eq!(chunk.get(pos), AIR);
        assert!(chunk.is_empty());
        assert!(chunk.set(pos, STONE));
        assert_eq!(chunk.get(pos), STONE);
        assert_eq!(chunk.revision(), 1);
        assert!(!chunk.set(pos, STONE));
        assert_eq!(chunk.revision(), 1);
    }

    #[test]
    fn world_reads_missing_chunks_as_air_and_stores_blocks() {
        let mut world = VoxelWorld::default();
        let pos = BlockPos::new(-17, 4, 33);
        assert_eq!(world.get_block(pos), AIR);
        assert!(world.set_block(pos, GRASS));
        assert_eq!(world.get_block(pos), GRASS);
        assert_eq!(world.chunk_count(), 1);
    }
}

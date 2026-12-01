//! Deterministic, server-side terrain generation for voxel chunks.
//!
//! Generation is intentionally independent from rendering. A generated chunk
//! is ordinary authoritative voxel data and can later be meshed by the client.

use bevy::prelude::Resource;
use noise::{NoiseFn, Perlin};

use crate::voxel::{
    BlockId, ChunkPos, LocalBlockPos, VoxelChunk, AIR, DIRT, GRASS, STONE, CHUNK_SIZE,
};

/// Parameters controlling the height-map terrain generator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainConfig {
    /// Height of the terrain before applying noise.
    pub base_height: i32,
    /// Maximum vertical displacement from the base height.
    pub amplitude: f64,
    /// Noise sampling frequency. Smaller values produce broader terrain.
    pub frequency: f64,
    /// Number of dirt blocks directly below the grass surface.
    pub dirt_depth: i32,
    /// Seed used to create the deterministic noise field.
    pub seed: u32,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            base_height: 8,
            amplitude: 6.0,
            frequency: 0.035,
            dirt_depth: 3,
            seed: 0x5255_5354,
        }
    }
}

/// Pure terrain generator. The same seed and configuration always produce
/// identical block data, regardless of generation order or device.
#[derive(Resource, Debug, Clone)]
pub struct TerrainGenerator {
    config: TerrainConfig,
    noise: Perlin,
}

impl Default for TerrainGenerator {
    fn default() -> Self {
        Self::new(TerrainConfig::default())
    }
}

impl TerrainGenerator {
    pub fn new(config: TerrainConfig) -> Self {
        let noise = Perlin::new(config.seed);
        Self { config, noise }
    }

    pub fn config(&self) -> TerrainConfig {
        self.config
    }

    /// Return the surface Y coordinate for a world X/Z column.
    pub fn surface_height(&self, world_x: i32, world_z: i32) -> i32 {
        let sample = self.noise.get([
            f64::from(world_x) * self.config.frequency,
            f64::from(world_z) * self.config.frequency,
        ]);
        self.config.base_height + (sample * self.config.amplitude).round() as i32
    }

    /// Generate one complete 16³ chunk without mutating a world or creating
    /// render entities. Chunks above the terrain naturally contain AIR.
    pub fn generate_chunk(&self, chunk_pos: ChunkPos) -> VoxelChunk {
        let mut chunk = VoxelChunk::default();
        let size = CHUNK_SIZE as i64;
        let origin_x = i64::from(chunk_pos.x) * size;
        let origin_y = i64::from(chunk_pos.y) * size;
        let origin_z = i64::from(chunk_pos.z) * size;

        for local_z in 0..CHUNK_SIZE {
            let world_z = (origin_z + local_z as i64)
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;

            for local_x in 0..CHUNK_SIZE {
                let world_x = (origin_x + local_x as i64)
                    .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
                let surface_y = self.surface_height(world_x, world_z);

                for local_y in 0..CHUNK_SIZE {
                    let world_y = (origin_y + local_y as i64)
                        .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
                    let depth = i64::from(surface_y) - i64::from(world_y);

                    let block = if depth < 0 {
                        AIR
                    } else if depth == 0 {
                        GRASS
                    } else if depth <= i64::from(self.config.dirt_depth.max(0)) {
                        DIRT
                    } else {
                        STONE
                    };

                    if block != AIR {
                        chunk.set(
                            LocalBlockPos::new(
                                local_x as u8,
                                local_y as u8,
                                local_z as u8,
                            ),
                            block,
                        );
                    }
                }
            }
        }

        chunk
    }

    /// Convenience helper for tests and server systems that need a block
    /// classification at a world position without generating a full chunk.
    pub fn block_at(&self, world_x: i32, world_y: i32, world_z: i32) -> BlockId {
        let depth = i64::from(self.surface_height(world_x, world_z)) - i64::from(world_y);
        if depth < 0 {
            AIR
        } else if depth == 0 {
            GRASS
        } else if depth <= i64::from(self.config.dirt_depth.max(0)) {
            DIRT
        } else {
            STONE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_and_config_produce_identical_surface_heights() {
        let config = TerrainConfig { seed: 12345, ..Default::default() };
        let a = TerrainGenerator::new(config);
        let b = TerrainGenerator::new(config);

        for x in -64..64 {
            for z in -64..64 {
                assert_eq!(a.surface_height(x, z), b.surface_height(x, z));
            }
        }
    }

    #[test]
    fn different_seeds_change_the_noise_field() {
        let a = TerrainGenerator::new(TerrainConfig { seed: 1, ..Default::default() });
        let b = TerrainGenerator::new(TerrainConfig { seed: 2, ..Default::default() });

        let differs = (-32..32).any(|x| {
            (-32..32).any(|z| a.surface_height(x, z) != b.surface_height(x, z))
        });
        assert!(differs);
    }

    #[test]
    fn terrain_layers_are_grass_dirt_then_stone() {
        let generator = TerrainGenerator::default();
        let surface = generator.surface_height(0, 0);

        assert_eq!(generator.block_at(0, surface + 1, 0), AIR);
        assert_eq!(generator.block_at(0, surface, 0), GRASS);
        assert_eq!(generator.block_at(0, surface - 1, 0), DIRT);
        assert_eq!(generator.block_at(0, surface - 3, 0), DIRT);
        assert_eq!(generator.block_at(0, surface - 4, 0), STONE);
    }

    #[test]
    fn generated_chunk_contains_expected_surface_layers() {
        let generator = TerrainGenerator::default();
        let chunk = generator.generate_chunk(ChunkPos::new(0, 0, 0));

        let mut found_grass = false;
        let mut found_dirt = false;
        let mut found_stone = false;
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let surface = generator.surface_height(x as i32, z as i32);
                if (0..CHUNK_SIZE as i32).contains(&surface) {
                    let local = LocalBlockPos::new(x as u8, surface as u8, z as u8);
                    assert_eq!(chunk.get(local), GRASS);
                    found_grass = true;
                    if surface >= 1 {
                        assert_eq!(chunk.get(LocalBlockPos::new(x as u8, (surface - 1) as u8, z as u8)), DIRT);
                        found_dirt = true;
                    }
                    if surface >= 4 {
                        assert_eq!(chunk.get(LocalBlockPos::new(x as u8, (surface - 4) as u8, z as u8)), STONE);
                        found_stone = true;
                    }
                }
            }
        }
        assert!(found_grass && found_dirt && found_stone);
    }

    #[test]
    fn chunks_above_surface_are_empty() {
        let generator = TerrainGenerator::default();
        let chunk = generator.generate_chunk(ChunkPos::new(0, 2, 0));
        assert!(chunk.is_empty());
    }

    #[test]
    fn negative_chunk_coordinates_generate_valid_data() {
        let generator = TerrainGenerator::default();
        let chunk = generator.generate_chunk(ChunkPos::new(-1, 0, -1));
        assert!(!chunk.is_empty());
    }
}

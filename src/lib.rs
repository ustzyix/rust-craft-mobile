use bevy::prelude::*;
use bevy::input::touch::Touches;

#[cfg(feature = "developer-diagnostics")]
mod diagnostics;

pub mod mesh;\npub mod physics;
pub mod render;
pub mod terrain;
pub mod voxel;

#[bevy_main]
fn main() {
    let default_plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            resizable: false,
            mode: bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
            ..default()
        }),
        ..default()
    });

    #[cfg(feature = "developer-diagnostics")]
    let default_plugins = default_plugins.set(bevy::log::LogPlugin {
        // INFO is the default for third-party targets; the app's own diagnostics
        // remain DEBUG so useful app-level detail is retained without Naga spam.
        level: bevy::log::Level::INFO,
        filter: "wgpu=info,wgpu_core=info,wgpu_hal=info,bevy_render=info,bevy_asset=info,bevy_winit=info,naga=warn,naga_oil=warn,rust_craft_mobile=debug".to_string(),
        custom_layer: diagnostics::custom_layer,
        ..default()
    });

    let mut app = App::new();
    app.add_plugins(default_plugins);
    app.add_plugins((ServerPlugin, ClientPlugin));

    #[cfg(feature = "developer-diagnostics")]
    app.add_systems(Startup, diagnostics::startup_diagnostics);

    app.run();
}

/// Module owning world data, physics, mining/placing, and deterministic terrain.
pub struct ServerPlugin;
impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<voxel::VoxelWorld>();
        app.init_resource::<terrain::TerrainGenerator>();
        app.add_systems(Startup, generate_starting_world);
    }
}

/// Module owning 3D rendering, audio, camera, and mobile touch input.
pub struct ClientPlugin;
impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_initial_scene.after(generate_starting_world));
        app.add_systems(Update, rotate_cube_with_touch);
    }
}

/// Generate a bounded 3×3 surface area and one supporting chunk layer below it.
/// The server remains authoritative; rendering consumes the resulting world data.
fn generate_starting_world(
    mut world: ResMut<voxel::VoxelWorld>,
    generator: Res<terrain::TerrainGenerator>,
) {
    use voxel::{BlockPos, ChunkPos, LocalBlockPos, AIR, CHUNK_SIZE};

    for chunk_y in -1..=0 {
        for chunk_z in -1..=1 {
            for chunk_x in -1..=1 {
                let chunk_pos = ChunkPos::new(chunk_x, chunk_y, chunk_z);
                let generated = generator.generate_chunk(chunk_pos);
                for local_y in 0..CHUNK_SIZE {
                    for local_z in 0..CHUNK_SIZE {
                        for local_x in 0..CHUNK_SIZE {
                            let local = LocalBlockPos::new(
                                local_x as u8,
                                local_y as u8,
                                local_z as u8,
                            );
                            let block = generated.get(local);
                            if block == AIR {
                                continue;
                            }
                            let world_pos = BlockPos::new(
                                chunk_x * CHUNK_SIZE as i32 + local_x as i32,
                                chunk_y * CHUNK_SIZE as i32 + local_y as i32,
                                chunk_z * CHUNK_SIZE as i32 + local_z as i32,
                            );
                            world.set_block(world_pos, block);
                        }
                    }
                }
            }
        }
    }
}

#[derive(Component)]
struct DemoCube;

#[derive(Component)]
struct TerrainChunk;

fn setup_initial_scene(
    mut commands: Commands,
    world: Res<voxel::VoxelWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    use voxel::{ChunkPos, DIRT, GRASS, STONE};

    let grass_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.58, 0.20),
        perceptual_roughness: 1.0,
        ..default()
    });
    let dirt_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.24, 0.13),
        perceptual_roughness: 1.0,
        ..default()
    });
    let stone_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.43, 0.45, 0.48),
        perceptual_roughness: 1.0,
        ..default()
    });

    for chunk_y in -1..=0 {
        for chunk_z in -1..=1 {
            for chunk_x in -1..=1 {
                let chunk_pos = ChunkPos::new(chunk_x, chunk_y, chunk_z);
                let cpu_mesh = mesh::build_chunk_mesh(&world, chunk_pos);
                let chunk_origin = Vec3::new(
                    (chunk_x * voxel::CHUNK_SIZE as i32) as f32,
                    (chunk_y * voxel::CHUNK_SIZE as i32) as f32,
                    (chunk_z * voxel::CHUNK_SIZE as i32) as f32,
                );

                for (block, material) in [
                    (GRASS, grass_material.clone()),
                    (DIRT, dirt_material.clone()),
                    (STONE, stone_material.clone()),
                ] {
                    let Some(render_mesh) = render::build_bevy_mesh(&cpu_mesh, block) else {
                        continue;
                    };
                    commands.spawn((
                        TerrainChunk,
                        Mesh3d(meshes.add(render_mesh)),
                        MeshMaterial3d(material),
                        Transform::from_translation(chunk_origin),
                    ));
                }
            }
        }
    }

    // Keep the original Green Cube as a visible device-regression marker.
    commands.spawn((
        DemoCube,
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.65, 0.25))),
        Transform::from_xyz(8.0, 18.0, 8.0),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 14_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -std::f32::consts::FRAC_PI_4,
            -std::f32::consts::FRAC_PI_8,
            0.0,
        )),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(28.0, 27.0, 34.0).looking_at(Vec3::new(8.0, 5.0, 8.0), Vec3::Y),
    ));
}

/// Drag one finger across the screen to rotate the demo cube.
/// Horizontal movement rotates around world Y; vertical movement around local X.
fn rotate_cube_with_touch(
    touches: Res<Touches>,
    mut cubes: Query<&mut Transform, With<DemoCube>>,
) {
    const RADIANS_PER_PIXEL: f32 = 0.008;

    let Some(touch) = touches.iter().next() else {
        return;
    };

    let delta = touch.delta();
    if delta == Vec2::ZERO {
        return;
    }

    for mut transform in &mut cubes {
        transform.rotation =
            Quat::from_rotation_y(delta.x * RADIANS_PER_PIXEL) * transform.rotation;
        transform.rotation *= Quat::from_rotation_x(delta.y * RADIANS_PER_PIXEL);
    }
}

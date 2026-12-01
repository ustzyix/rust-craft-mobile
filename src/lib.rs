use bevy::prelude::*;
use bevy::input::touch::Touches;

#[cfg(feature = "developer-diagnostics")]
mod diagnostics;

pub mod mesh;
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

/// Module owning world data, terrain generation, physics, and game rules.
pub struct ServerPlugin;
impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        // The server owns authoritative block data and deterministic generation.
        app.init_resource::<voxel::VoxelWorld>();
        app.init_resource::<terrain::TerrainGenerator>();
    }
}

/// Module owning 3D rendering, audio, and mobile touch input.
pub struct ClientPlugin;
impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_initial_scene);
        app.add_systems(Update, rotate_cube_with_touch);
    }
}

#[derive(Component)]
struct DemoCube;

fn setup_initial_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        DemoCube,
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.65, 0.25))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    commands.spawn((
        PointLight {
            intensity: 1_500_000.0,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(2.5, 2.5, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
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

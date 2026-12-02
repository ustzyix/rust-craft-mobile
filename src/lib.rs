use bevy::prelude::*;
use bevy::input::touch::Touches;

#[cfg(feature = "developer-diagnostics")]
mod diagnostics;

pub mod mesh;
pub mod physics;
pub mod render;
pub mod resources;
pub mod resource_archive;
pub mod resource_atlas;
pub mod resource_image;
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
    #[cfg(feature = "developer-diagnostics")]
    app.add_systems(Update, diagnostics::capture_window_events);
    #[cfg(feature = "developer-diagnostics")]
    if let Some(render_app) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render_app.add_systems(
            bevy::render::Render,
            diagnostics::capture_surface_status
                .after(bevy::render::view::prepare_windows),
        );
    }

    app.run();
}

/// Module owning world data, physics, mining/placing, and deterministic terrain.
pub struct ServerPlugin;
impl Plugin for ServerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<voxel::VoxelWorld>();
        app.init_resource::<terrain::TerrainGenerator>();
        app.init_resource::<PlayerInput>();
        app.add_systems(Startup, (generate_starting_world, spawn_player).chain());
        app.add_systems(Update, simulate_player.after(collect_player_input));
    }
}

/// Module owning 3D rendering, audio, camera, and mobile touch input.
pub struct ClientPlugin;
impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchControlState>();
        app.add_systems(Startup, (setup_initial_scene.after(spawn_player), spawn_player_visual.after(spawn_player), setup_touch_controls));
        app.add_systems(Update, collect_player_input);
        app.add_systems(Update, update_touch_ui.after(collect_player_input));
        app.add_systems(Update, sync_player_visual.after(simulate_player));
        app.add_systems(Update, follow_player_camera.after(sync_player_visual).after(collect_player_input));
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

/// Server-owned simulation state for the local player.
#[derive(Component)]
struct PlayerBody(physics::KinematicBody);

#[derive(Component)]
struct PlayerVisual;

/// Frame-scoped input intent collected by the client and consumed by the
/// authoritative local simulation. A future network client can replace this
/// resource bridge with validated server commands without changing physics.
#[derive(Resource, Default)]
struct PlayerInput {
    /// Camera-relative client input converted to world-space before simulation.
    world_movement: Vec2,
    jump_pressed: bool,
}

#[derive(Resource)]
struct TouchControlState {
    movement_touch: Option<u64>,
    look_touch: Option<u64>,
    jump_touch: Option<u64>,
    movement_origin: Vec2,
    movement_axis: Vec2,
    camera_yaw: f32,
    camera_pitch: f32,
}

impl Default for TouchControlState {
    fn default() -> Self {
        Self {
            movement_touch: None,
            look_touch: None,
            jump_touch: None,
            movement_origin: Vec2::ZERO,
            movement_axis: Vec2::ZERO,
            camera_yaw: 7.0_f32.atan2(9.0),
            camera_pitch: 5.0_f32.atan2(130.0_f32.sqrt()),
        }
    }
}

#[derive(Component)]
struct TouchJoystickKnob;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TouchZone { Movement, Look, Jump, Ignore }

const JOYSTICK_RADIUS: f32 = 54.0;
const TOUCH_LOOK_SENSITIVITY: f32 = 0.006;
const CAMERA_MIN_PITCH: f32 = -0.25;
const CAMERA_MAX_PITCH: f32 = 0.95;

/// Apply screen-space drag to camera angles. Screen Y grows downward, while
/// camera pitch grows upward, so vertical input is negated here.
fn apply_camera_look_delta(yaw: f32, pitch: f32, delta: Vec2) -> (f32, f32) {
    (
        yaw - delta.x * TOUCH_LOOK_SENSITIVITY,
        (pitch + delta.y * TOUCH_LOOK_SENSITIVITY)
            .clamp(CAMERA_MIN_PITCH, CAMERA_MAX_PITCH),
    )
}

fn classify_touch_zone(position: Vec2, screen_size: Vec2) -> TouchZone {
    if position.x < screen_size.x * 0.48 && position.y > screen_size.y * 0.45 {
        TouchZone::Movement
    } else if position.x > screen_size.x * 0.72 && position.y > screen_size.y * 0.72 {
        TouchZone::Jump
    } else if position.x >= screen_size.x * 0.48 {
        TouchZone::Look
    } else {
        TouchZone::Ignore
    }
}

fn clamp_joystick_delta(delta: Vec2, radius: f32) -> Vec2 {
    (delta / radius).clamp_length_max(1.0)
}

const PLAYER_HALF_EXTENTS: [f32; 3] = [0.3, 0.9, 0.3];
const PLAYER_MOVE_SPEED: f32 = 4.5;
const PLAYER_GRAVITY: f32 = 18.0;
const PLAYER_JUMP_SPEED: f32 = 7.0;

/// Find a clear spawn position above the generated surface. The body is tested
/// against authoritative blocks before it is accepted.
fn find_player_spawn(
    world: &voxel::VoxelWorld,
    generator: &terrain::TerrainGenerator,
) -> Option<physics::Aabb> {
    for (x, z) in [(8, 8), (7, 8), (9, 8), (8, 7), (8, 9), (6, 8), (10, 8), (8, 6), (8, 10)] {
        let surface = generator.surface_height(x, z);
        let bounds = physics::Aabb::new(
            [x as f32 + 0.5, surface as f32 + 1.0 + PLAYER_HALF_EXTENTS[1], z as f32 + 0.5],
            PLAYER_HALF_EXTENTS,
        );
        if !body_overlaps_solid(world, &bounds) {
            return Some(bounds);
        }
    }
    None
}

fn body_overlaps_solid(world: &voxel::VoxelWorld, body: &physics::Aabb) -> bool {
    use voxel::BlockPos;
    let min = body.min();
    let max = body.max();
    for x in min[0].floor() as i32..=(max[0] - 1.0e-5).floor() as i32 {
        for y in min[1].floor() as i32..=(max[1] - 1.0e-5).floor() as i32 {
            for z in min[2].floor() as i32..=(max[2] - 1.0e-5).floor() as i32 {
                if world.get_block(BlockPos::new(x, y, z)) != voxel::AIR {
                    return true;
                }
            }
        }
    }
    false
}

fn spawn_player(
    mut commands: Commands,
    world: Res<voxel::VoxelWorld>,
    generator: Res<terrain::TerrainGenerator>,
) {
    let Some(bounds) = find_player_spawn(&world, &generator) else {
        warn!("Player spawn skipped: no collision-free spawn column found");
        return;
    };
    // The server creates simulation state only. ClientPlugin attaches render components.
    commands.spawn(PlayerBody(physics::KinematicBody::new(bounds)));
}

/// Client-owned creation of the Player's render representation.
fn spawn_player_visual(
    mut commands: Commands,
    players: Query<(Entity, &PlayerBody)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, player) in &players {
        let center = player.0.bounds.center;
        commands.entity(entity).insert((
            PlayerVisual,
            Mesh3d(meshes.add(Cuboid::new(0.6, 1.8, 0.6))),
            MeshMaterial3d(materials.add(Color::srgb(0.18, 0.42, 0.82))),
            Transform::from_xyz(center[0], center[1], center[2]),
        ));
    }
}

/// Convert the local keyboard state into normalized client movement intent.
fn keyboard_movement_axis(keys: &ButtonInput<KeyCode>) -> Vec2 {
    let mut axis = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { axis.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { axis.x += 1.0; }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { axis.y -= 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { axis.y += 1.0; }
    axis.normalize_or_zero()
}

/// Convert normalized local input into world-space movement using client camera yaw.
fn camera_relative_movement(movement: Vec2, yaw: f32) -> Vec2 {
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    Vec2::new(
        movement.x * cos_yaw + movement.y * sin_yaw,
        -movement.x * sin_yaw + movement.y * cos_yaw,
    )
}

/// Client-owned keyboard and multitouch collection. Device input and camera state
/// are converted into a world-space command before crossing the simulation boundary.
fn collect_player_input(
    touches: Res<Touches>,
    windows: Query<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mut input: ResMut<PlayerInput>,
    mut controls: ResMut<TouchControlState>,
) {
    let screen_size = windows.get_single()
        .map(|window| Vec2::new(window.width(), window.height()))
        .unwrap_or(Vec2::splat(1.0));

    input.jump_pressed = keys.just_pressed(KeyCode::Space);

    // Assign each newly pressed finger to exactly one control zone.
    for touch in touches.iter_just_pressed() {
        let id = touch.id();
        match classify_touch_zone(touch.start_position(), screen_size) {
            TouchZone::Movement if controls.movement_touch.is_none() => {
                controls.movement_touch = Some(id);
                controls.movement_origin = touch.start_position();
            }
            TouchZone::Look if controls.look_touch.is_none() => {
                controls.look_touch = Some(id);
            }
            TouchZone::Jump if controls.jump_touch.is_none() => {
                controls.jump_touch = Some(id);
                input.jump_pressed = true;
            }
            _ => {}
        }
    }

    if let Some(id) = controls.movement_touch {
        if let Some(touch) = touches.get_pressed(id) {
            controls.movement_axis =
                clamp_joystick_delta(touch.position() - controls.movement_origin, JOYSTICK_RADIUS);
        } else {
            controls.movement_touch = None;
            controls.movement_axis = Vec2::ZERO;
        }
    } else {
        controls.movement_axis = Vec2::ZERO;
    }

    if let Some(id) = controls.look_touch {
        if let Some(touch) = touches.get_pressed(id) {
            let (yaw, pitch) = apply_camera_look_delta(
                controls.camera_yaw,
                controls.camera_pitch,
                touch.delta(),
            );
            controls.camera_yaw = yaw;
            controls.camera_pitch = pitch;
        } else {
            controls.look_touch = None;
        }
    }

    if let Some(id) = controls.jump_touch {
        if touches.get_pressed(id).is_none() {
            controls.jump_touch = None;
        }
    }

    let local_movement = if controls.movement_touch.is_some() {
        controls.movement_axis
    } else {
        keyboard_movement_axis(&keys)
    };
    input.world_movement = camera_relative_movement(local_movement, controls.camera_yaw);
}

/// Authoritative movement: consumes only world-space PlayerInput and mutates
/// server-owned body state. It does not read client controls or render transforms.
fn simulate_player(
    time: Res<Time>,
    input: Res<PlayerInput>,
    world: Res<voxel::VoxelWorld>,
    mut players: Query<&mut PlayerBody>,
) {
    let velocity = input.world_movement * PLAYER_MOVE_SPEED;
    for mut player in &mut players {
        player.0.step(
            &world,
            [velocity.x, velocity.y],
            input.jump_pressed,
            time.delta_secs(),
            PLAYER_GRAVITY,
            PLAYER_JUMP_SPEED,
        );
    }
}

/// Client-owned presentation sync from authoritative body state to Bevy Transform.
fn sync_player_visual(
    mut players: Query<(&PlayerBody, &mut Transform), With<PlayerVisual>>,
) {
    for (player, mut transform) in &mut players {
        transform.translation = Vec3::from_array(player.0.bounds.center);
    }
}

fn follow_player_camera(
    controls: Res<TouchControlState>,
    players: Query<&Transform, (With<PlayerVisual>, Without<Camera3d>)>,
    mut cameras: Query<&mut Transform, (With<Camera3d>, Without<PlayerVisual>)>,
) {
    let Ok(player) = players.get_single() else { return; };
    let target = player.translation;
    let horizontal = controls.camera_pitch.cos() * 12.2;
    let offset = Vec3::new(
        controls.camera_yaw.sin() * horizontal,
        controls.camera_pitch.sin() * 12.2,
        controls.camera_yaw.cos() * horizontal,
    );
    for mut camera in &mut cameras {
        camera.translation = target + offset;
        camera.look_at(target + Vec3::Y * 0.35, Vec3::Y);
    }
}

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

/// Spawn visible mobile controls. Touch zones are evaluated from screen-space
/// coordinates; these nodes provide a visual guide and feedback.
fn setup_touch_controls(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                bottom: Val::Px(24.0),
                width: Val::Px(144.0),
                height: Val::Px(144.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.12, 0.16, 0.20, 0.30)),
        ))
        .with_children(|parent| {
            parent.spawn((
                TouchJoystickKnob,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(44.0),
                    top: Val::Px(44.0),
                    width: Val::Px(56.0),
                    height: Val::Px(56.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.72, 0.82, 0.92, 0.62)),
            ));
        });

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(32.0),
            bottom: Val::Px(34.0),
            width: Val::Px(88.0),
            height: Val::Px(88.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.20, 0.52, 0.82, 0.62)),
    )).with_children(|parent| {
        parent.spawn((
            Text::new("JUMP"),
            TextFont { font_size: 16.0, ..default() },
            TextColor(Color::WHITE),
        ));
    });
}

fn update_touch_ui(
    controls: Res<TouchControlState>,
    mut knobs: Query<&mut Node, With<TouchJoystickKnob>>,
) {
    for mut node in &mut knobs {
        node.left = Val::Px(44.0 + controls.movement_axis.x * 36.0);
        node.top = Val::Px(44.0 + controls.movement_axis.y * 36.0);
    }
}


#[cfg(test)]
mod player_controller_tests {
    use super::*;
    use crate::voxel::{BlockPos, ChunkPos, LocalBlockPos, CHUNK_SIZE};

    fn generated_test_world(generator: &terrain::TerrainGenerator) -> voxel::VoxelWorld {
        let mut world = voxel::VoxelWorld::default();
        for chunk_y in -1..=0 {
            for chunk_z in -1..=1 {
                for chunk_x in -1..=1 {
                    let chunk = generator.generate_chunk(ChunkPos::new(chunk_x, chunk_y, chunk_z));
                    for y in 0..CHUNK_SIZE {
                        for z in 0..CHUNK_SIZE {
                            for x in 0..CHUNK_SIZE {
                                let block = chunk.get(LocalBlockPos::new(x as u8, y as u8, z as u8));
                                if block != voxel::AIR {
                                    world.set_block(BlockPos::new(
                                        chunk_x * CHUNK_SIZE as i32 + x as i32,
                                        chunk_y * CHUNK_SIZE as i32 + y as i32,
                                        chunk_z * CHUNK_SIZE as i32 + z as i32,
                                    ), block);
                                }
                            }
                        }
                    }
                }
            }
        }
        world
    }

    #[test]
    fn touch_zones_assign_movement_look_and_jump_without_overlap() {
        let size = Vec2::new(400.0, 800.0);
        assert_eq!(classify_touch_zone(Vec2::new(60.0, 700.0), size), TouchZone::Movement);
        assert_eq!(classify_touch_zone(Vec2::new(300.0, 500.0), size), TouchZone::Look);
        assert_eq!(classify_touch_zone(Vec2::new(350.0, 750.0), size), TouchZone::Jump);
        assert_eq!(classify_touch_zone(Vec2::new(40.0, 200.0), size), TouchZone::Ignore);
    }

    #[test]
    fn joystick_input_is_clamped_to_unit_circle() {
        let axis = clamp_joystick_delta(Vec2::new(200.0, 200.0), JOYSTICK_RADIUS);
        assert!((axis.length() - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn camera_drag_moves_view_in_the_same_direction_as_the_finger() {
        let (left_yaw, _) = apply_camera_look_delta(0.0, 0.0, Vec2::new(-10.0, 0.0));
        let (right_yaw, _) = apply_camera_look_delta(0.0, 0.0, Vec2::new(10.0, 0.0));
        let (_, up_pitch) = apply_camera_look_delta(0.0, 0.0, Vec2::new(0.0, -10.0));
        let (_, down_pitch) = apply_camera_look_delta(0.0, 0.0, Vec2::new(0.0, 10.0));

        assert!(left_yaw > 0.0, "left drag should rotate the view left");
        assert!(right_yaw < 0.0, "right drag should rotate the view right");
        assert!(up_pitch < 0.0, "up drag should move the view upward");
        assert!(down_pitch > 0.0, "down drag should move the view downward");
    }

    #[test]
    fn camera_relative_input_is_converted_to_world_space_before_simulation() {
        let forward = camera_relative_movement(Vec2::new(0.0, -1.0), 0.0);
        assert!((forward.x).abs() < 1.0e-6);
        assert!((forward.y + 1.0).abs() < 1.0e-6);

        let rotated = camera_relative_movement(Vec2::new(0.0, -1.0), std::f32::consts::FRAC_PI_2);
        assert!((rotated.x + 1.0).abs() < 1.0e-6);
        assert!((rotated.y).abs() < 1.0e-6);
    }

    #[test]
    fn camera_pitch_is_clamped_to_safe_limits() {
        assert_eq!(2.0_f32.clamp(CAMERA_MIN_PITCH, CAMERA_MAX_PITCH), CAMERA_MAX_PITCH);
        assert_eq!((-2.0_f32).clamp(CAMERA_MIN_PITCH, CAMERA_MAX_PITCH), CAMERA_MIN_PITCH);
    }

    #[test]
    fn diagonal_keyboard_movement_is_normalized() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::KeyD);
        let movement = keyboard_movement_axis(&keys);
        assert!((movement.length() - 1.0).abs() < 1.0e-6);
        assert!(movement.x > 0.0);
        assert!(movement.y < 0.0);
    }

    #[test]
    fn player_spawn_is_above_surface_and_does_not_overlap_solid_blocks() {
        let generator = terrain::TerrainGenerator::default();
        let world = generated_test_world(&generator);
        let body = find_player_spawn(&world, &generator).expect("generated area should have a safe spawn");
        assert!(!body_overlaps_solid(&world, &body));
        let x = body.center[0].floor() as i32;
        let z = body.center[2].floor() as i32;
        let surface = generator.surface_height(x, z);
        assert!((body.min()[1] - (surface as f32 + 1.0)).abs() < 1.0e-4);
    }

    #[test]
    fn spawn_validator_rejects_body_intersecting_a_solid_voxel() {
        let mut world = voxel::VoxelWorld::default();
        world.set_block(BlockPos::new(0, 0, 0), voxel::STONE);
        let body = physics::Aabb::new([0.5, 0.5, 0.5], [0.3, 0.3, 0.3]);
        assert!(body_overlaps_solid(&world, &body));
    }
}

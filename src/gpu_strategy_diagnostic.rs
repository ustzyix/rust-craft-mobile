//! Isolated runtime experiment for Bevy 0.15 custom material sampling.
//! Compiled only into the dedicated gpu-strategy-diagnostic APK.

use bevy::{
    pbr::{Material, MaterialPlugin, MeshMaterial3d},
    prelude::*,
    reflect::TypePath,
    render::{
        render_asset::RenderAssetUsages,
        render_resource::{AsBindGroup, ShaderRef, TextureDimension, TextureFormat},
    },
};

pub struct GpuStrategyDiagnosticPlugin;

impl Plugin for GpuStrategyDiagnosticPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<AtlasDiagnosticMaterial>::default(),
            MaterialPlugin::<ArrayDiagnosticMaterial>::default(),
        ))
        .add_systems(Startup, setup_diagnostic_scene);
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct AtlasDiagnosticMaterial {
    #[uniform(0)]
    atlas_rect: Vec4,
    #[texture(1)]
    #[sampler(2)]
    texture: Handle<Image>,
}

impl Material for AtlasDiagnosticMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/diagnostic_atlas.wgsl".into()
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct ArrayDiagnosticMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    texture: Handle<Image>,
    #[uniform(2)]
    layer: u32,
}

impl Material for ArrayDiagnosticMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/diagnostic_array.wgsl".into()
    }
}

fn setup_diagnostic_scene(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut atlas_materials: ResMut<Assets<AtlasDiagnosticMaterial>>,
    mut array_materials: ResMut<Assets<ArrayDiagnosticMaterial>>,
) {
    let atlas = images.add(make_atlas_image());
    let array = images.add(make_array_image());

    let face_rotations = [
        Quat::IDENTITY,                                      // local +Z
        Quat::from_rotation_y(std::f32::consts::PI),         // local -Z
        Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2), // local +X
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),  // local -X
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),  // local +Y
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), // local -Y
    ];

    // Each row is a distinct face orientation. UV offsets deliberately cover
    // positive, negative, and exact integer boundaries before fragment fract().
    let uv_offsets = [0.001, 0.999, -0.001, -0.999, 1.0, 2.25];

    for (index, rotation) in face_rotations.into_iter().enumerate() {
        let tile = (index % 2) as f32;
        let atlas_rect = if tile == 0.0 {
            Vec4::new(1.5 / 36.0, 1.5 / 18.0, 15.0 / 36.0, 15.0 / 18.0)
        } else {
            Vec4::new(19.5 / 36.0, 1.5 / 18.0, 15.0 / 36.0, 15.0 / 18.0)
        };
        let atlas_material = atlas_materials.add(AtlasDiagnosticMaterial {
            atlas_rect,
            texture: atlas.clone(),
        });
        let array_material = array_materials.add(ArrayDiagnosticMaterial {
            texture: array.clone(),
            layer: tile as u32,
        });

        let mut make_mesh = || {
            let mut mesh = Cuboid::new(0.72, 0.72, 0.72).mesh().build();
            if let Some(bevy::render::mesh::VertexAttributeValues::Float32x2(uvs)) =
                mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
            {
                for uv in uvs {
                    uv[0] = uv[0] * 2.0 + uv_offsets[index];
                    uv[1] = uv[1] * 2.0 + uv_offsets[index];
                }
            }
            meshes.add(mesh)
        };

        let column = (index % 3) as f32;
        let row = (index / 3) as f32;
        let y = 0.45 - row * 1.05;
        let x_atlas = -2.25 + (column - 1.0) * 0.9;
        let x_array = 2.25 + (column - 1.0) * 0.9;

        commands.spawn((
            Mesh3d(make_mesh()),
            MeshMaterial3d(atlas_material),
            Transform::from_xyz(x_atlas, y, 0.0).with_rotation(rotation),
        ));
        commands.spawn((
            Mesh3d(make_mesh()),
            MeshMaterial3d(array_material),
            Transform::from_xyz(x_array, y, 0.0).with_rotation(rotation),
        ));
    }

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 10.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, -0.5, 0.0)),
    ));
    commands.spawn((
        Text2d::new("ATLAS"),
        TextFont { font_size: 24.0, ..default() },
        Transform::from_xyz(-2.25, 1.35, 0.0),
    ));
    commands.spawn((
        Text2d::new("TEXTURE ARRAY"),
        TextFont { font_size: 24.0, ..default() },
        Transform::from_xyz(2.25, 1.35, 0.0),
    ));

    info!(
        "GPU_STRATEGY_DIAGNOSTIC scene=face_uv_matrix faces=6 uv_offsets=near_zero,near_one,negative,integer,repeat atlas_edge_bands=magenta,lime atlas_tiles=2 array_layers=2"
    );
}

fn make_atlas_image() -> Image {
    // Two 16x16 tiles, each surrounded by a one-pixel edge-extruded gutter.
    let mut pixels = Vec::with_capacity(36 * 18 * 4);
    for y in 0usize..18 {
        for x in 0usize..36 {
            let tile = (x / 18).min(1);
            let local_x = (x % 18).saturating_sub(1).min(15);
            let local_y = y.saturating_sub(1).min(15);
            let checker = ((local_x / 4) + (local_y / 4)) % 2 == 0;
            let edge = local_x == 0 || local_x == 15 || local_y == 0 || local_y == 15;
            let color = if tile == 0 {
                if edge {
                    [255, 0, 255, 255]
                } else if checker {
                    [235, 45, 45, 255]
                } else {
                    [245, 210, 40, 255]
                }
            } else if edge {
                [0, 255, 80, 255]
            } else if checker {
                [35, 70, 235, 255]
            } else {
                [35, 220, 210, 255]
            };
            pixels.extend_from_slice(&color);
        }
    }
    Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: 36,
            height: 18,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

fn make_array_image() -> Image {
    let mut pixels = Vec::with_capacity(16 * 32 * 4);
    for y in 0usize..32 {
        for x in 0usize..16 {
            let layer_y = y % 16;
            let checker = ((x / 4) + (layer_y / 4)) % 2 == 0;
            let edge = x == 0 || x == 15 || layer_y == 0 || layer_y == 15;
            let color = if y < 16 {
                if edge {
                    [255, 0, 255, 255]
                } else if checker {
                    [235, 45, 45, 255]
                } else {
                    [245, 210, 40, 255]
                }
            } else if edge {
                [0, 255, 80, 255]
            } else if checker {
                [35, 70, 235, 255]
            } else {
                [35, 220, 210, 255]
            };
            pixels.extend_from_slice(&color);
        }
    }
    let mut image = Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: 16,
            height: 32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.reinterpret_stacked_2d_as_array(2);
    image
}

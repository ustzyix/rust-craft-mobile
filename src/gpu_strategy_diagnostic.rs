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

    let atlas_material = atlas_materials.add(AtlasDiagnosticMaterial {
        // The first half of the atlas contains the red/blue checker tile.
        atlas_rect: Vec4::new(1.5 / 36.0, 1.5 / 18.0, 15.0 / 36.0, 15.0 / 18.0),
        texture: atlas,
    });
    let array_material = array_materials.add(ArrayDiagnosticMaterial {
        texture: array,
        layer: 0,
    });

    let mut test_mesh = Cuboid::new(2.0, 2.0, 2.0).mesh().build();
    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x2(uvs)) =
        test_mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    {
        for uv in uvs {
            uv[0] *= 3.0;
            uv[1] *= 3.0;
        }
    }
    let mesh = meshes.add(test_mesh);

    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(atlas_material),
        Transform::from_xyz(-2.2, 0.0, 0.0),
    ));
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(array_material),
        Transform::from_xyz(2.2, 0.0, 0.0),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 2.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.7,
            -0.5,
            0.0,
        )),
    ));
    commands.spawn((
        Text2d::new("ATLAS"),
        TextFont { font_size: 28.0, ..default() },
        Transform::from_xyz(-2.2, 1.8, 0.0),
    ));
    commands.spawn((
        Text2d::new("TEXTURE ARRAY"),
        TextFont { font_size: 28.0, ..default() },
        Transform::from_xyz(2.2, 1.8, 0.0),
    ));

    info!("GPU_STRATEGY_DIAGNOSTIC scene=ready alternatives=atlas,array uv_repeat=3x3");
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
            let color = if tile == 0 {
                if checker { [235, 45, 45, 255] } else { [245, 210, 40, 255] }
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
            let color = if y < 16 {
                if checker { [235, 45, 45, 255] } else { [245, 210, 40, 255] }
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

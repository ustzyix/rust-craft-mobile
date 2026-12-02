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

use crate::{
    resource_atlas::CpuTextureAtlas,
    resource_image::DecodedTexture,
    resources::ResourceId,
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
    // Both GPU paths are generated from the same project-owned source textures.
    // The atlas path consumes the real CPU packer output and its actual regions.
    let source_textures = make_source_textures();
    let cpu_atlas = CpuTextureAtlas::build(&source_textures)
        .expect("bounded synthetic textures must fit the production CPU atlas");
    let atlas_rects = source_textures
        .iter()
        .map(|texture| {
            let region = cpu_atlas
                .region(&texture.id)
                .expect("every source texture must have a packed atlas region");
            atlas_rect_for_region(&cpu_atlas, region)
        })
        .collect::<Vec<_>>();
    let atlas = images.add(Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: cpu_atlas.width,
            height: cpu_atlas.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &cpu_atlas.rgba8,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    ));
    let array = images.add(make_array_image(&source_textures));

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
        let tile = index % source_textures.len();
        let atlas_rect = atlas_rects[tile];
        let atlas_material = atlas_materials.add(AtlasDiagnosticMaterial {
            atlas_rect,
            texture: atlas.clone(),
        });
        let array_material = array_materials.add(ArrayDiagnosticMaterial {
            texture: array.clone(),
            layer: tile as u32,
        });

        let mut make_mesh = || {
            let mut mesh = Cuboid::new(1.0, 1.0, 1.0).mesh().build();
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
        let y = 0.65 - row * 1.45;
        let x_atlas = -2.5 + (column - 1.0) * 1.25;
        let x_array = 2.5 + (column - 1.0) * 1.25;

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
        Transform::from_xyz(0.0, 0.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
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
        Transform::from_xyz(-2.5, 1.75, 0.0),
    ));
    commands.spawn((
        Text2d::new("TEXTURE ARRAY"),
        TextFont { font_size: 24.0, ..default() },
        Transform::from_xyz(2.5, 1.75, 0.0),
    ));

    info!(
        "GPU_STRATEGY_DIAGNOSTIC scene=face_uv_matrix faces=6 uv_offsets=near_zero,near_one,negative,integer,repeat atlas_source=CpuTextureAtlas shelf_packed=true gutter_px=2 atlas_tiles=2 array_layers=2 shared_source_textures=true"
    );
}

fn make_source_textures() -> Vec<DecodedTexture> {
    let specifications = [
        ("rustcraft:block/00_magenta_tile", [235, 45, 45, 255], [245, 210, 40, 255], [255, 0, 255, 255]),
        ("rustcraft:block/01_lime_tile", [35, 70, 235, 255], [35, 220, 210, 255], [0, 255, 80, 255]),
    ];

    specifications
        .into_iter()
        .map(|(id, checker_a, checker_b, edge_color)| {
            let mut rgba8 = Vec::with_capacity(16 * 16 * 4);
            for y in 0usize..16 {
                for x in 0usize..16 {
                    let edge = x < 3 || x >= 13 || y < 3 || y >= 13;
                    let checker = ((x / 4) + (y / 4)) % 2 == 0;
                    let color = if edge {
                        edge_color
                    } else if checker {
                        checker_a
                    } else {
                        checker_b
                    };
                    rgba8.extend_from_slice(&color);
                }
            }

            DecodedTexture {
                id: ResourceId::parse(id).expect("static diagnostic resource ID is valid"),
                file: format!("synthetic/{id}.png"),
                width: 16,
                height: 16,
                rgba8,
            }
        })
        .collect()
}

fn atlas_rect_for_region(atlas: &CpuTextureAtlas, region: crate::resource_atlas::AtlasRegion) -> Vec4 {
    // Match CpuTextureAtlas::map_fragment_tile_uv: map repeated tile UVs to
    // the first/last interior texel centers, never to the gutter itself.
    Vec4::new(
        (region.x as f32 + 0.5) / atlas.width as f32,
        (region.y as f32 + 0.5) / atlas.height as f32,
        region.width.get().saturating_sub(1) as f32 / atlas.width as f32,
        region.height.get().saturating_sub(1) as f32 / atlas.height as f32,
    )
}

fn make_array_image(textures: &[DecodedTexture]) -> Image {
    assert!(!textures.is_empty(), "diagnostic texture array needs at least one layer");
    let width = textures[0].width;
    let height = textures[0].height;
    let mut pixels = Vec::with_capacity(
        textures.len() * width as usize * height as usize * 4,
    );

    for texture in textures {
        assert_eq!(texture.width, width, "array layer widths must match");
        assert_eq!(texture.height, height, "array layer heights must match");
        pixels.extend_from_slice(&texture.rgba8);
    }

    let mut image = Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width,
            height: height * textures.len() as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.reinterpret_stacked_2d_as_array(textures.len() as u32);
    image
}

// Moteur 3D maison (etape 5) : fenetre winit + rendu wgpu.
// Cubes 3D avec tampon de profondeur + interface 2D (rectangles, texte) en superposition.

use crate::TypeCase;
use fontdue::{Font, FontSettings};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

pub type PostDraw = Box<dyn FnOnce(&mut Moteur3D)>;
/// Couleur d'une surbrillance et cases concernées.
pub type Surbrillance<'a> = (&'a [(i32, i32)], [f32; 3]);

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    mvp: [[f32; 4]; 4],
    color: [f32; 3],
    _pad: f32,
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct UiVertex {
    pos: [f32; 2],
    color: [f32; 4],
    uv: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct UiUniforms {
    proj: [[f32; 4]; 4],
}

const SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4<f32>,
    color: vec3<f32>,
    _pad: f32,
};
@group(0) @binding(0)
var<storage, read> u: Uniforms;

struct VertexInput { @location(0) position: vec3<f32>, };
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
};
@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = u.mvp * vec4<f32>(model.position, 1.0);
    out.color = u.color;
    return out;
}
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
"#;

const UI_SHADER: &str = r#"
struct UiUniforms { proj: mat4x4<f32>, };
@group(0) @binding(0) var<uniform> u: UiUniforms;
@group(1) @binding(0) var t: texture_2d<f32>;
@group(1) @binding(1) var s: sampler;

struct In {
    @location(0) pos: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec2<f32>,
};
struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
};
@vertex
fn vs(in: In) -> Out {
    var out: Out;
    out.clip = u.proj * vec4<f32>(in.pos, 0.0, 1.0);
    out.color = in.color;
    out.uv = in.uv;
    return out;
}
@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    let a = textureSample(t, s, in.uv).r;
    return vec4<f32>(in.color.rgb, in.color.a * a);
}
"#;

const CUBE_VERTICES: &[Vertex] = &[
    Vertex {
        position: [-0.5, -0.5, -0.5],
    },
    Vertex {
        position: [0.5, -0.5, -0.5],
    },
    Vertex {
        position: [0.5, 0.5, -0.5],
    },
    Vertex {
        position: [-0.5, 0.5, -0.5],
    },
    Vertex {
        position: [-0.5, -0.5, 0.5],
    },
    Vertex {
        position: [0.5, -0.5, 0.5],
    },
    Vertex {
        position: [0.5, 0.5, 0.5],
    },
    Vertex {
        position: [-0.5, 0.5, 0.5],
    },
];
const CUBE_INDICES: &[u16] = &[
    0, 1, 2, 2, 3, 0, 4, 5, 6, 6, 7, 4, 0, 4, 7, 7, 3, 0, 1, 5, 6, 6, 2, 1, 3, 7, 6, 6, 2, 3, 0, 4,
    5, 5, 1, 0,
];

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const ATLAS_SIZE: u32 = 1024;

#[derive(Clone, Copy)]
struct Glyph {
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    width: i32,
    height: i32,
    advance: f32,
    xmin: i32,
    ymin: i32,
}

pub struct Camera3D {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}
impl Camera3D {
    pub fn new(aspect: f32) -> Self {
        Self {
            position: Vec3::new(0.0, 8.0, 8.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fov_y: 45.0_f32.to_radians(),
            aspect,
            near: 0.1,
            far: 200.0,
        }
    }
    pub fn view_proj(&self) -> Mat4 {
        Mat4::perspective_rh(self.fov_y, self.aspect, self.near, self.far)
            * Mat4::look_at_rh(self.position, self.target, self.up)
    }
}

pub struct Moteur3D {
    pub window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    render_pipeline: wgpu::RenderPipeline,
    cube_vertex_buffer: wgpu::Buffer,
    cube_index_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    cube_uniform_cursor: u32,
    pub size: winit::dpi::PhysicalSize<u32>,
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    pub camera: Camera3D,
    // UI
    font: Option<Font>,
    atlas_texture: wgpu::Texture,
    atlas_data: Vec<u8>,
    atlas_cursor_x: u32,
    atlas_cursor_y: u32,
    atlas_row_height: u32,
    glyphs: HashMap<(char, u32), Glyph>,
    ui_pipeline: wgpu::RenderPipeline,
    ui_uniform_buffer: wgpu::Buffer,
    ui_bind_group_atlas: wgpu::BindGroup,
    ui_bind_group_white: wgpu::BindGroup,
    ui_uniform_bind_group: wgpu::BindGroup,
    ui_vertices: Vec<UiVertex>,
    ui_draws: Vec<(u32, u32, usize, Option<[u32; 4]>)>, // start, count, bg index, scissor
    ui_clip_rect: Option<(f32, f32, f32, f32)>,
    // Mesure du contenu dessiné (boîte englobante) pour la taille minimale.
    mesure_en_cours: bool,
    mesure_active: bool,
    mesure_min: (f32, f32),
    mesure_max: (f32, f32),
    // Plancher vertical : les éléments dessinés plus haut sont comptés à partir de ce y.
    mesure_plancher_haut: f32,
    // Dessins différés (infobulles) pour qu'ils passent au-dessus de tout.
    pub ui_post_draws: Vec<PostDraw>,
    // Animation du modèle Dev.
    dev_yaw: f32,
    dev_phase: f32,
    dev_intensite: f32,
    dev_derniere_pos: Option<(f32, f32)>,
    dev_dernier_temps: Option<std::time::Instant>,
    /// Dernier sort pris en compte : (numéro, x, z de la cible).
    dev_dernier_sort: Option<(u32, f32, f32)>,
    /// Vrai tant que le héros doit encore se tourner vers cette cible.
    dev_a_tourner: bool,
}

/// Angle du héros placé en `depuis` pour faire face à `vers` (coordonnées x, z).
fn angle_vers(depuis: (f32, f32), vers: (f32, f32)) -> Option<f32> {
    let (dx, dz) = (vers.0 - depuis.0, vers.1 - depuis.1);
    (dx.hypot(dz) > 0.001).then(|| dx.atan2(dz))
}

impl Moteur3D {
    pub async fn nouveau(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        // Vulkan seul d'abord : interroger toutes les API graphiques ralentit nettement le démarrage.
        let mut choix = None;
        for backends in [wgpu::Backends::VULKAN, wgpu::Backends::all()] {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends,
                flags: wgpu::InstanceFlags::default(),
                backend_options: wgpu::BackendOptions::default(),
                display: None,
                memory_budget_thresholds: Default::default(),
            });
            let Ok(surface) = instance.create_surface(window.clone()) else {
                continue;
            };
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::default(),
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                    apply_limit_buckets: false,
                })
                .await;
            if let Ok(adapter) = adapter {
                choix = Some((surface, adapter));
                break;
            }
        }
        let (surface, adapter) = choix.expect("aucun adaptateur graphique compatible");
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("creation du device graphique impossible");

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps.formats[0];
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Srgb,
        };
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader3D"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });

        let cube_vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Cube VB"),
            contents: bytemuck::cast_slice(CUBE_VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let cube_index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Cube IB"),
            contents: bytemuck::cast_slice(CUBE_INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Uniform"),
            size: 256 * 8192,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: true,
                    min_binding_size: Some(
                        std::num::NonZeroU64::new(std::mem::size_of::<Uniforms>() as u64)
                            .expect("taille non nulle"),
                    ),
                },
                count: None,
            }],
            label: Some("bgl"),
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniform_buffer,
                    offset: 0,
                    size: Some(
                        std::num::NonZeroU64::new(std::mem::size_of::<Uniforms>() as u64)
                            .expect("taille non nulle"),
                    ),
                }),
            }],
            label: Some("bg"),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pl"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute {
                        offset: 0,
                        shader_location: 0,
                        format: wgpu::VertexFormat::Float32x3,
                    }],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let camera = Camera3D::new(size.width as f32 / size.height as f32);

        // Depth texture
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            size: wgpu::Extent3d {
                width: size.width.max(1),
                height: size.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            label: Some("depth"),
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // Font
        let font = Font::from_bytes(
            include_bytes!("../assets/fonts/DejaVuSans.ttf").as_slice(),
            FontSettings::default(),
        )
        .ok();

        // Atlas texture (R8Unorm)
        let atlas_texture = device.create_texture(&wgpu::TextureDescriptor {
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            label: Some("atlas"),
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let atlas_view = atlas_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let atlas_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        // White texture 1x1
        let white_texture = device.create_texture(&wgpu::TextureDescriptor {
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            label: Some("white"),
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &white_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(1),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let white_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // UI pipeline
        let ui_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("UIShader"),
            source: wgpu::ShaderSource::Wgsl(UI_SHADER.into()),
        });
        let ui_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("ui-bgl0"),
        });
        let ui_tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("ui-bgl1"),
        });
        let ui_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui-pl"),
            bind_group_layouts: &[Some(&ui_layout), Some(&ui_tex_layout)],
            immediate_size: 0,
        });
        let ui_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui-pipeline"),
            layout: Some(&ui_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &ui_shader,
                entry_point: Some("vs"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<UiVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                        wgpu::VertexAttribute {
                            offset: 8,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x4,
                        },
                        wgpu::VertexAttribute {
                            offset: 24,
                            shader_location: 2,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                    ],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &ui_shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let ui_uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ui-ub"),
            contents: bytemuck::cast_slice(&[UiUniforms {
                proj: Mat4::IDENTITY.to_cols_array_2d(),
            }]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let ui_bind_group_atlas = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &ui_tex_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&atlas_sampler),
                },
            ],
            label: Some("ui-bg-atlas"),
        });
        let ui_bind_group_white = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &ui_tex_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&white_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&atlas_sampler),
                },
            ],
            label: Some("ui-bg-white"),
        });
        let ui_uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &ui_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ui_uniform_buffer.as_entire_binding(),
            }],
            label: Some("ui-bg-uniform"),
        });

        Self {
            window,
            surface,
            device,
            queue,
            config,
            render_pipeline,
            cube_vertex_buffer,
            cube_index_buffer,
            uniform_buffer,
            bind_group,
            cube_uniform_cursor: 0,
            size,
            depth_texture,
            depth_view,
            camera,
            font,
            atlas_texture,
            atlas_data: vec![0u8; (ATLAS_SIZE * ATLAS_SIZE) as usize],
            atlas_cursor_x: 1,
            atlas_cursor_y: 1,
            atlas_row_height: 0,
            glyphs: HashMap::new(),
            ui_pipeline,
            ui_uniform_buffer,
            ui_bind_group_atlas,
            ui_bind_group_white,
            ui_uniform_bind_group,
            ui_vertices: Vec::new(),
            ui_draws: Vec::new(),
            ui_clip_rect: None,
            mesure_en_cours: false,
            mesure_active: false,
            mesure_min: (f32::INFINITY, f32::INFINITY),
            mesure_max: (f32::NEG_INFINITY, f32::NEG_INFINITY),
            mesure_plancher_haut: f32::NEG_INFINITY,
            ui_post_draws: Vec::new(),
            dev_yaw: 0.0,
            dev_phase: 0.0,
            dev_intensite: 0.0,
            dev_derniere_pos: None,
            dev_dernier_temps: None,
            dev_dernier_sort: None,
            dev_a_tourner: false,
        }
    }

    /// Tourne le héros vers la cible d'un nouveau sort à la prochaine image.
    pub fn regarder(&mut self, sort: Option<(u32, f32, f32)>) {
        if sort != self.dev_dernier_sort {
            self.dev_dernier_sort = sort;
            self.dev_a_tourner = sort.is_some();
        }
    }

    pub fn redimensionner(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.camera.aspect = new_size.width as f32 / new_size.height as f32;
            self.depth_texture = self.device.create_texture(&wgpu::TextureDescriptor {
                size: wgpu::Extent3d {
                    width: new_size.width,
                    height: new_size.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                label: Some("depth"),
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            self.depth_view = self
                .depth_texture
                .create_view(&wgpu::TextureViewDescriptor::default());
        }
    }

    /// Dessine une boîte avec une matrice modèle complète (translation +
    /// rotation + échelle). `dessiner_cube` en est un simple wrapper pour les
    /// cas sans rotation.
    pub fn dessiner_boite_matrice(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        vp: Mat4,
        model: Mat4,
        color: [f32; 3],
    ) {
        let mvp = vp * model;
        let uniforms = Uniforms {
            mvp: mvp.to_cols_array_2d(),
            color,
            _pad: 0.0,
        };
        let align = 256u32;
        let offset = self.cube_uniform_cursor * align;
        self.cube_uniform_cursor += 1;
        self.queue.write_buffer(
            &self.uniform_buffer,
            offset as u64,
            bytemuck::cast_slice(&[uniforms]),
        );
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("rp"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.set_bind_group(0, &self.bind_group, &[offset]);
        render_pass.set_vertex_buffer(0, self.cube_vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.cube_index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        render_pass.draw_indexed(0..CUBE_INDICES.len() as u32, 0, 0..1);
        drop(render_pass);
    }

    pub fn dessiner_cube(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        vp: Mat4,
        pos: Vec3,
        scale: Vec3,
        color: [f32; 3],
    ) {
        let model = Mat4::from_translation(pos) * Mat4::from_scale(scale);
        self.dessiner_boite_matrice(encoder, view, vp, model, color);
    }

    /// Modèle 3D dédié à la classe Dev : silhouette composée de cubes
    /// (casque, torse, épaulières, bras, ceinture, jambes, bottes) orientée
    /// selon `yaw` (rotation autour de l'axe vertical). Le pivot est au sol :
    /// les pieds reposent sur y = 0 quand `pos.y` vaut 0,5.
    pub fn dessiner_modele_dev(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        vp: Mat4,
        pos: Vec3,
        yaw: f32,
    ) {
        // Palette : ardoise sombre + accents dorés/cyan + rappel vert discret.
        let ardoise = [0.24, 0.26, 0.30];
        let ardoise_fonce = [0.14, 0.16, 0.19];
        let or = [0.82, 0.68, 0.22];
        let cyan = [0.20, 0.78, 0.88];
        let vert_discret = [0.22, 0.52, 0.32];

        // Transformation d'une pièce : translation du modèle, yaw, offset local,
        // puis échelle. L'offset est exprimé dans l'espace local du modèle,
        // donc la pièce tourne avec le yaw.
        let piece = |pos: Vec3, yaw: f32, offset: Vec3, scale: Vec3| -> Mat4 {
            Mat4::from_translation(pos)
                * Mat4::from_rotation_y(yaw)
                * Mat4::from_translation(offset)
                * Mat4::from_scale(scale)
        };

        // Torse.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.0, 0.225, 0.0),
                Vec3::new(0.55, 0.65, 0.32),
            ),
            ardoise,
        );
        // Rappel vert discret (plaque de poitrine).
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.0, 0.20, 0.18),
                Vec3::new(0.12, 0.40, 0.06),
            ),
            vert_discret,
        );
        // Casque.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.0, 0.75, 0.0),
                Vec3::new(0.40, 0.40, 0.40),
            ),
            ardoise,
        );
        // Visière.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.0, 0.70, 0.22),
                Vec3::new(0.26, 0.12, 0.06),
            ),
            cyan,
        );
        // Épaulières.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(-0.30, 0.45, 0.0),
                Vec3::new(0.20, 0.16, 0.26),
            ),
            or,
        );
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.30, 0.45, 0.0),
                Vec3::new(0.20, 0.16, 0.26),
            ),
            or,
        );
        // Ceinture.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.0, -0.12, 0.0),
                Vec3::new(0.60, 0.10, 0.34),
            ),
            or,
        );
        // Bras.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(-0.34, 0.15, 0.0),
                Vec3::new(0.16, 0.58, 0.16),
            ),
            ardoise_fonce,
        );
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.34, 0.15, 0.0),
                Vec3::new(0.16, 0.58, 0.16),
            ),
            ardoise_fonce,
        );
        // Jambes.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(-0.13, -0.25, 0.0),
                Vec3::new(0.18, 0.30, 0.18),
            ),
            ardoise_fonce,
        );
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.13, -0.25, 0.0),
                Vec3::new(0.18, 0.30, 0.18),
            ),
            ardoise_fonce,
        );
        // Bottes.
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(-0.13, -0.45, 0.04),
                Vec3::new(0.20, 0.10, 0.24),
            ),
            ardoise_fonce,
        );
        self.dessiner_boite_matrice(
            encoder,
            view,
            vp,
            piece(
                pos,
                yaw,
                Vec3::new(0.13, -0.45, 0.04),
                Vec3::new(0.20, 0.10, 0.24),
            ),
            ardoise_fonce,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn dessiner_modele_dev_anime(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        vp: Mat4,
        pos: Vec3,
        yaw: f32,
        phase_marche: f32,
        intensite: f32,
    ) {
        let k = intensite.clamp(0.0, 1.0);
        let osc = phase_marche.sin() * k;
        let bob_y = phase_marche.sin().abs() * 0.035 * k;

        let base = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);

        let ardoise = [0.23, 0.25, 0.30];
        let ardoise_fonce = [0.13, 0.15, 0.19];
        let or = [0.85, 0.72, 0.28];
        let cyan = [0.22, 0.80, 0.90];
        let vert_discret = [0.22, 0.56, 0.34];

        let mut draw_part = move |m: &mut Self, local: Mat4, color: [f32; 3]| {
            m.dessiner_boite_matrice(encoder, view, vp, base * local, color);
        };

        let buste = Mat4::from_translation(Vec3::new(0.0, bob_y, 0.0));
        draw_part(
            self,
            buste
                * Mat4::from_translation(Vec3::new(0.0, 0.22, 0.0))
                * Mat4::from_scale(Vec3::new(0.50, 0.62, 0.30)),
            ardoise,
        );
        draw_part(
            self,
            buste
                * Mat4::from_translation(Vec3::new(0.0, 0.24, 0.16))
                * Mat4::from_scale(Vec3::new(0.14, 0.22, 0.10)),
            vert_discret,
        );
        draw_part(
            self,
            buste
                * Mat4::from_translation(Vec3::new(0.0, 0.24, -0.18))
                * Mat4::from_scale(Vec3::new(0.26, 0.30, 0.14)),
            ardoise_fonce,
        );
        draw_part(
            self,
            buste
                * Mat4::from_translation(Vec3::new(0.0, -0.11, 0.0))
                * Mat4::from_scale(Vec3::new(0.54, 0.09, 0.32)),
            or,
        );

        draw_part(
            self,
            buste
                * Mat4::from_translation(Vec3::new(0.0, 0.74, 0.0))
                * Mat4::from_scale(Vec3::new(0.38, 0.38, 0.36)),
            ardoise,
        );
        for x in [-0.09_f32, 0.0_f32, 0.09_f32] {
            let z = if x == 0.0 { 0.19 } else { 0.18 };
            let w = if x == 0.0 { 0.11 } else { 0.10 };
            draw_part(
                self,
                buste
                    * Mat4::from_translation(Vec3::new(x, 0.74, z))
                    * Mat4::from_scale(Vec3::new(w, 0.11, 0.10)),
                cyan,
            );
        }
        draw_part(
            self,
            buste
                * Mat4::from_translation(Vec3::new(0.0, 0.99, -0.02))
                * Mat4::from_scale(Vec3::new(0.09, 0.13, 0.09)),
            or,
        );

        let angle_bras = osc * 0.55;
        for (cote, signe) in [(-1.0_f32, 1.0_f32), (1.0_f32, -1.0_f32)] {
            let pivot_epaule = buste
                * Mat4::from_translation(Vec3::new(cote * 0.34, 0.45, 0.0))
                * Mat4::from_rotation_x(signe * angle_bras);
            draw_part(
                self,
                pivot_epaule * Mat4::from_scale(Vec3::new(0.18, 0.16, 0.20)),
                or,
            );
            draw_part(
                self,
                pivot_epaule
                    * Mat4::from_translation(Vec3::new(cote * 0.02, -0.31, 0.0))
                    * Mat4::from_scale(Vec3::new(0.15, 0.54, 0.16)),
                ardoise_fonce,
            );
        }

        let angle_jambe = osc * 0.50;
        for (cote, signe) in [(-1.0_f32, -1.0_f32), (1.0_f32, 1.0_f32)] {
            let pivot_hanche = Mat4::from_translation(Vec3::new(cote * 0.13, -0.14, 0.0))
                * Mat4::from_rotation_x(signe * angle_jambe);
            draw_part(
                self,
                pivot_hanche
                    * Mat4::from_translation(Vec3::new(0.0, -0.11, 0.0))
                    * Mat4::from_scale(Vec3::new(0.18, 0.28, 0.18)),
                ardoise_fonce,
            );
            draw_part(
                self,
                pivot_hanche
                    * Mat4::from_translation(Vec3::new(0.0, -0.31, 0.04))
                    * Mat4::from_scale(Vec3::new(0.20, 0.12, 0.22)),
                ardoise_fonce,
            );
        }
    }

    // --- UI helpers ---
    /// Commence la mesure de la boîte englobante des éléments UI dessinés.
    pub fn ui_mesure_debut(&mut self) {
        self.mesure_en_cours = true;
        self.mesure_active = true;
        self.mesure_min = (f32::INFINITY, f32::INFINITY);
        self.mesure_max = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        self.mesure_plancher_haut = f32::NEG_INFINITY;
    }

    /// Fixe un plancher vertical pour la mesure : les éléments dessinés plus
    /// haut que `y` sont comptés comme commençant à `y`. Sert à ignorer un
    /// décalage de style (par exemple un encadré qui monte quand c'est son tour).
    pub fn ui_mesure_plancher_haut(&mut self, y: f32) {
        self.mesure_plancher_haut = y;
    }

    /// Met la mesure en pause (les éléments dessinés ne sont pas comptés).
    pub fn ui_mesure_pause(&mut self) {
        self.mesure_active = false;
    }

    /// Reprend la mesure après une pause.
    pub fn ui_mesure_reprendre(&mut self) {
        self.mesure_active = true;
    }

    /// Termine la mesure et retourne (min_x, min_y, max_x, max_y).
    pub fn ui_mesure_fin(&mut self) -> Option<(f32, f32, f32, f32)> {
        let resultat = if self.mesure_en_cours
            && self.mesure_max.0 >= self.mesure_min.0
            && self.mesure_max.1 >= self.mesure_min.1
        {
            Some((
                self.mesure_min.0,
                self.mesure_min.1,
                self.mesure_max.0,
                self.mesure_max.1,
            ))
        } else {
            None
        };
        self.mesure_en_cours = false;
        self.mesure_active = false;
        resultat
    }

    fn mesure_point(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        if !self.mesure_en_cours || !self.mesure_active {
            return;
        }
        let y0 = y0.max(self.mesure_plancher_haut);
        let y1 = y1.max(self.mesure_plancher_haut);
        if x0 < self.mesure_min.0 {
            self.mesure_min.0 = x0;
        }
        if y0 < self.mesure_min.1 {
            self.mesure_min.1 = y0;
        }
        if x1 > self.mesure_max.0 {
            self.mesure_max.0 = x1;
        }
        if y1 > self.mesure_max.1 {
            self.mesure_max.1 = y1;
        }
    }

    /// Active une zone de découpage (scissor) en pixels pour les éléments UI
    /// dessinés ensuite. Tout ce qui dépasse de ce rectangle est masqué.
    pub fn ui_clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.ui_clip_rect = Some((x, y, w, h));
    }

    /// Désactive la zone de découpage UI.
    pub fn ui_clip_retirer(&mut self) {
        self.ui_clip_rect = None;
    }

    /// Convertit le rectangle de découpage courant en scissor (pixels entiers).
    fn clip_courant(&self) -> Option<[u32; 4]> {
        self.ui_clip_rect.map(|(x, y, w, h)| {
            let sw = self.size.width as f32;
            let sh = self.size.height as f32;
            let x0 = x.max(0.0).min(sw).floor();
            let y0 = y.max(0.0).min(sh).floor();
            let x1 = (x + w).max(0.0).min(sw).ceil();
            let y1 = (y + h).max(0.0).min(sh).ceil();
            [
                x0 as u32,
                y0 as u32,
                (x1 - x0).max(0.0) as u32,
                (y1 - y0).max(0.0) as u32,
            ]
        })
    }

    fn clip_vide(&self, clip: Option<[u32; 4]>) -> bool {
        matches!(clip, Some([_, _, w, h]) if w == 0 || h == 0)
    }

    pub fn ui_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        let clip = self.clip_courant();
        if self.clip_vide(clip) {
            return;
        }
        self.mesure_point(x.min(x + w), y.min(y + h), x.max(x + w), y.max(y + h));
        let start = self.ui_vertices.len() as u32;
        let c = color;
        let verts = [
            UiVertex {
                pos: [x, y],
                color: c,
                uv: [0.0, 0.0],
            },
            UiVertex {
                pos: [x + w, y],
                color: c,
                uv: [1.0, 0.0],
            },
            UiVertex {
                pos: [x + w, y + h],
                color: c,
                uv: [1.0, 1.0],
            },
            UiVertex {
                pos: [x, y],
                color: c,
                uv: [0.0, 0.0],
            },
            UiVertex {
                pos: [x + w, y + h],
                color: c,
                uv: [1.0, 1.0],
            },
            UiVertex {
                pos: [x, y + h],
                color: c,
                uv: [0.0, 1.0],
            },
        ];
        self.ui_vertices.extend_from_slice(&verts);
        self.ui_draws.push((start, 6, 1, clip)); // white
    }

    /// Dessine un polygone rempli d'une couleur unie (triangles en éventail).
    pub fn ui_polygone(&mut self, points: &[(f32, f32)], color: [f32; 4]) {
        if points.len() < 3 {
            return;
        }
        let clip = self.clip_courant();
        if self.clip_vide(clip) {
            return;
        }
        for p in points {
            self.mesure_point(p.0, p.1, p.0, p.1);
        }
        let start = self.ui_vertices.len() as u32;
        let p0 = points[0];
        for i in 1..points.len() - 1 {
            for p in [p0, points[i], points[i + 1]] {
                self.ui_vertices.push(UiVertex {
                    pos: [p.0, p.1],
                    color,
                    uv: [0.5, 0.5],
                });
            }
        }
        let count = self.ui_vertices.len() as u32 - start;
        self.ui_draws.push((start, count, 1, clip)); // white
    }

    pub fn ui_text(&mut self, mut x: f32, mut y: f32, text: &str, size: f32, color: [f32; 4]) {
        if self.font.is_none() {
            return;
        }
        let clip = self.clip_courant();
        if self.clip_vide(clip) {
            return;
        }
        let start_x = x;
        let mut baseline = y + size;
        for ch in text.chars() {
            if ch == '\n' {
                x = start_x;
                y += size * 1.2;
                baseline = y + size;
                continue;
            }
            let g = self.get_glyph(ch, size);
            let gx = x + g.xmin as f32;
            let gy = baseline - g.ymin as f32 - g.height as f32;
            let gw = g.width as f32;
            let gh = g.height as f32;
            if gw > 0.0 && gh > 0.0 {
                self.mesure_point(gx, gy, gx + gw, gy + gh);
            }
            let u0 = g.uv_min[0];
            let v0 = g.uv_min[1];
            let u1 = g.uv_max[0];
            let v1 = g.uv_max[1];
            let start = self.ui_vertices.len() as u32;
            let c = color;
            let verts = [
                UiVertex {
                    pos: [gx, gy],
                    color: c,
                    uv: [u0, v0],
                },
                UiVertex {
                    pos: [gx + gw, gy],
                    color: c,
                    uv: [u1, v0],
                },
                UiVertex {
                    pos: [gx + gw, gy + gh],
                    color: c,
                    uv: [u1, v1],
                },
                UiVertex {
                    pos: [gx, gy],
                    color: c,
                    uv: [u0, v0],
                },
                UiVertex {
                    pos: [gx + gw, gy + gh],
                    color: c,
                    uv: [u1, v1],
                },
                UiVertex {
                    pos: [gx, gy + gh],
                    color: c,
                    uv: [u0, v1],
                },
            ];
            self.ui_vertices.extend_from_slice(&verts);
            self.ui_draws.push((start, 6, 0, clip)); // atlas
            x += g.advance;
        }
    }

    /// Largeur en pixels d'un texte rendu à cette taille.
    pub fn ui_text_largeur(&mut self, text: &str, size: f32) -> f32 {
        if self.font.is_none() {
            return 0.0;
        }
        let mut largeur = 0.0f32;
        for ch in text.chars() {
            if ch == '\n' {
                continue;
            }
            largeur += self.get_glyph(ch, size).advance;
        }
        largeur
    }

    /// Dessine un texte centré horizontalement autour de cx.
    pub fn ui_text_centre(&mut self, cx: f32, y: f32, text: &str, size: f32, color: [f32; 4]) {
        let w = self.ui_text_largeur(text, size);
        self.ui_text(cx - w / 2.0, y, text, size, color);
    }

    /// Décalage vertical à ajouter au y de `ui_text` pour centrer le texte
    /// dans une bande de hauteur h.
    pub fn ui_decalage_vertical(&self, size: f32, h: f32) -> f32 {
        match self
            .font
            .as_ref()
            .and_then(|f| f.horizontal_line_metrics(size))
        {
            Some(m) => h / 2.0 + (m.ascent + m.descent) / 2.0 - size,
            None => (h - size) / 2.0,
        }
    }

    fn get_glyph(&mut self, ch: char, size: f32) -> Glyph {
        let key = (ch, size.to_bits());
        if let Some(g) = self.glyphs.get(&key).copied() {
            return g;
        }
        let font = self
            .font
            .as_ref()
            .expect("police de caracteres non chargee");
        let (metrics, bitmap) = font.rasterize(ch, size);
        let gw = metrics.width as u32;
        let gh = metrics.height as u32;
        // pack
        if self.atlas_cursor_x + gw + 1 > ATLAS_SIZE {
            self.atlas_cursor_x = 1;
            self.atlas_cursor_y += self.atlas_row_height + 1;
            self.atlas_row_height = 0;
        }
        if self.atlas_cursor_y + gh + 1 > ATLAS_SIZE {
            // atlas full; return empty glyph
            let g = Glyph {
                uv_min: [0.0, 0.0],
                uv_max: [0.0, 0.0],
                width: 0,
                height: 0,
                advance: metrics.advance_width,
                xmin: 0,
                ymin: 0,
            };
            self.glyphs.insert(key, g);
            return g;
        }
        let x0 = self.atlas_cursor_x;
        let y0 = self.atlas_cursor_y;
        if gh > 0 && gw > 0 {
            for row in 0..gh {
                for col in 0..gw {
                    let v = bitmap[(row * gw + col) as usize];
                    self.atlas_data[((y0 + row) * ATLAS_SIZE + (x0 + col)) as usize] = v;
                }
            }
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.atlas_texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: x0, y: y0, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                &self.atlas_data[(y0 * ATLAS_SIZE + x0) as usize..],
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(ATLAS_SIZE),
                    rows_per_image: Some(gh),
                },
                wgpu::Extent3d {
                    width: gw,
                    height: gh,
                    depth_or_array_layers: 1,
                },
            );
        }
        self.atlas_cursor_x += gw + 1;
        if gh > self.atlas_row_height {
            self.atlas_row_height = gh;
        }

        let g = Glyph {
            uv_min: [x0 as f32 / ATLAS_SIZE as f32, y0 as f32 / ATLAS_SIZE as f32],
            uv_max: [
                (x0 + gw) as f32 / ATLAS_SIZE as f32,
                (y0 + gh) as f32 / ATLAS_SIZE as f32,
            ],
            width: metrics.width as i32,
            height: metrics.height as i32,
            advance: metrics.advance_width,
            xmin: metrics.xmin,
            ymin: metrics.ymin,
        };
        self.glyphs.insert(key, g);
        g
    }

    /// Rend une frame : grille + joueur + monstre + cubes extra + cases
    /// surbrillées (déplacement atteignable) + interface.
    pub fn rendre_frame(
        &mut self,
        cases: &[(i32, i32, TypeCase)],
        joueur: (f32, f32),
        monstre: Option<(f32, f32)>,
        extra: &[(f32, f32, [f32; 3])],
        surbrillances: [Surbrillance<'_>; 3],
        sorties: &[(i32, i32)],
    ) {
        let (surbrillance, couleur_surbrillance) = surbrillances[0];
        let (surbrillance2, couleur_surbrillance2) = surbrillances[1];
        let (survol, couleur_survol) = surbrillances[2];
        self.cube_uniform_cursor = 0;
        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => {
                self.ui_vertices.clear();
                self.ui_draws.clear();
                return;
            }
        };
        let texture_view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let vp = self.camera.view_proj();
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("enc") });

        // Clear
        {
            let _rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &texture_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.05,
                            g: 0.05,
                            b: 0.1,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        for (x, z, tc) in cases {
            let color = match tc {
                TypeCase::Herbe => [0.2, 0.6, 0.2],
                TypeCase::Mur => [0.4, 0.4, 0.4],
                TypeCase::Eau => [0.1, 0.3, 0.8],
                TypeCase::Menhir => [0.9, 0.8, 0.2],
            };
            self.dessiner_cube(
                &mut encoder,
                &texture_view,
                vp,
                Vec3::new(*x as f32, 0.0, *z as f32),
                Vec3::new(0.9, 0.2, 0.9),
                color,
            );
        }
        // Surbrillance des cases atteignables (combat) : tuile plate colorée.
        for (sx, sz) in surbrillance {
            self.dessiner_cube(
                &mut encoder,
                &texture_view,
                vp,
                Vec3::new(*sx as f32, 0.12, *sz as f32),
                Vec3::new(0.82, 0.06, 0.82),
                couleur_surbrillance,
            );
        }
        for (sx, sz) in surbrillance2 {
            self.dessiner_cube(
                &mut encoder,
                &texture_view,
                vp,
                Vec3::new(*sx as f32, 0.12, *sz as f32),
                Vec3::new(0.82, 0.06, 0.82),
                couleur_surbrillance2,
            );
        }
        // Case survolée par la souris (destination PM / cible de sort) : tuile
        // légèrement surélevée pour se distinguer des autres cases.
        for (sx, sz) in survol {
            self.dessiner_cube(
                &mut encoder,
                &texture_view,
                vp,
                Vec3::new(*sx as f32, 0.14, *sz as f32),
                Vec3::new(0.82, 0.06, 0.82),
                couleur_survol,
            );
        }
        // Sorties de carte : tuile plate cyan.
        for (sx, sz) in sorties {
            self.dessiner_cube(
                &mut encoder,
                &texture_view,
                vp,
                Vec3::new(*sx as f32, 0.12, *sz as f32),
                Vec3::new(0.82, 0.06, 0.82),
                [0.0, 0.8, 0.8],
            );
        }
        // Animation du modèle Dev : yaw depuis le déplacement, bob/balancier.
        let now = std::time::Instant::now();
        let dt = self
            .dev_dernier_temps
            .map(|t| (now - t).as_secs_f32())
            .unwrap_or(0.0)
            .min(0.1);
        self.dev_dernier_temps = Some(now);
        let (jx, jz) = (joueur.0, joueur.1);
        let mut intensite = self.dev_intensite;
        if let Some((px, pz)) = self.dev_derniere_pos {
            let dx = jx - px;
            let dz = jz - pz;
            let dist = (dx * dx + dz * dz).sqrt();
            if dist > 0.001 {
                self.dev_yaw = dx.atan2(dz);
                self.dev_phase += dist * 6.0;
                intensite = (intensite + dt * 8.0).min(1.0);
            } else {
                intensite = (intensite - dt * 6.0).max(0.0);
            }
        }
        self.dev_intensite = intensite;
        self.dev_derniere_pos = Some((jx, jz));
        // Après le déplacement : un sort interrompt la marche et recale le héros.
        if std::mem::take(&mut self.dev_a_tourner)
            && let Some((_, cx, cz)) = self.dev_dernier_sort
            && let Some(angle) = angle_vers((jx, jz), (cx, cz))
        {
            self.dev_yaw = angle;
        }
        self.dessiner_modele_dev_anime(
            &mut encoder,
            &texture_view,
            vp,
            Vec3::new(joueur.0, 0.5, joueur.1),
            self.dev_yaw,
            self.dev_phase,
            intensite,
        );
        if let Some((mx, mz)) = monstre {
            self.dessiner_cube(
                &mut encoder,
                &texture_view,
                vp,
                Vec3::new(mx, 0.5, mz),
                Vec3::new(0.6, 1.0, 0.6),
                [0.8, 0.2, 0.8],
            );
        }
        for (ex, ez, color) in extra {
            self.dessiner_cube(
                &mut encoder,
                &texture_view,
                vp,
                Vec3::new(*ex, 0.5, *ez),
                Vec3::new(0.6, 1.0, 0.6),
                *color,
            );
        }

        // UI pass
        let w = self.size.width as f32;
        let h = self.size.height as f32;
        let proj = Mat4::orthographic_rh(0.0, w, h, 0.0, -1.0, 1.0);
        self.queue.write_buffer(
            &self.ui_uniform_buffer,
            0,
            bytemuck::cast_slice(&[UiUniforms {
                proj: proj.to_cols_array_2d(),
            }]),
        );

        if !self.ui_vertices.is_empty() {
            let vbuf = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("ui-vb"),
                    contents: bytemuck::cast_slice(&self.ui_vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &texture_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(&self.ui_pipeline);
            rp.set_bind_group(0, &self.ui_uniform_bind_group, &[]);
            let mut current_bg: usize = 999;
            let full_scissor = [0u32, 0u32, self.size.width.max(1), self.size.height.max(1)];
            let mut current_clip: Option<[u32; 4]> = None;
            for (start, count, bg, clip) in self.ui_draws.clone() {
                if bg != current_bg {
                    current_bg = bg;
                    let bg_ref = if current_bg == 0 {
                        &self.ui_bind_group_atlas
                    } else {
                        &self.ui_bind_group_white
                    };
                    rp.set_bind_group(1, bg_ref, &[]);
                }
                if clip != current_clip {
                    current_clip = clip;
                    let c = clip.unwrap_or(full_scissor);
                    rp.set_scissor_rect(c[0], c[1], c[2].max(1), c[3].max(1));
                }
                // bind group 0 (uniform) set once
                rp.set_vertex_buffer(
                    0,
                    vbuf.slice((start as u64 * std::mem::size_of::<UiVertex>() as u64)..),
                );
                rp.draw(0..count, 0..1);
            }
            drop(rp);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        // reset UI
        self.ui_vertices.clear();
        self.ui_draws.clear();
    }
}

use crate::cell_life::{
    Life,
    enliven,
    points,
    run
};

use bevy::{
    prelude::*,
    input::mouse::{AccumulatedMouseScroll, MouseMotion},
    reflect::TypePath,
    render::mesh::{
        Indices, 
        PrimitiveTopology
    },
    render::render_resource::{
        AsBindGroup,
    },
    shader::ShaderRef,
    mesh::Mesh2d,
    sprite_render::{
        AlphaMode2d,
        Material2d, 
        Material2dPlugin, 
        MeshMaterial2d
    },
};

use std::time::Duration;

const GRID_CELL_SIZE: f32 = 32.0; 

pub fn run_app() {
    App::new()
        .init_resource::<SimulationState>()
        .init_resource::<GenerationTimer>()        
        .add_plugins((
            DefaultPlugins,
            Material2dPlugin::<CustomGridMaterial>::default(),
        ))
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, evaluate_hashlife_generation)
        .add_systems(Update, (
            sync_hashlife_cells_mesh, 
            control_camera, 
            toggle_pause
        ))
        .run();
}


#[derive(Resource, Default)]
pub struct SimulationState {
    pub life: Life,
    pub cells: Vec<(isize, isize)>,
}

#[derive(Resource)]
pub struct GenerationTimer(pub Timer);
impl Default for GenerationTimer {
    fn default() -> Self {
        Self(Timer::new(Duration::from_secs_f32(0.1), TimerMode::Repeating))
    }
}

#[derive(Component)]
pub struct CellsMeshMarker;

#[derive(Component)]
pub struct MainSimulationCamera;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CustomGridMaterial {
    #[uniform(0)]
    pub grid_scale: f32,
    #[uniform(0)]
    pub line_thickness: f32,
    #[uniform(0)]
    pub grid_color: LinearRgba,
}

impl Material2d for CustomGridMaterial {
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/infinite_grid_2d.wesl".into()
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CustomGridMaterial>>,
    mut color_materials: ResMut<Assets<ColorMaterial>>,
    mut state: ResMut<SimulationState>,
) {
    commands.spawn((Camera2d::default(), MainSimulationCamera));

    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(materials.add(CustomGridMaterial {
            grid_scale: GRID_CELL_SIZE,
            line_thickness: 0.2,
            grid_color: LinearRgba::BLACK,
        })),
        Transform::from_scale(Vec3::splat(100_000.0)),
        Visibility::default(),
    ));

    // 3. Spawn Unified Cell Render Canvas (Purely Component Driven)
    let empty_mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
    commands.spawn((
        CellsMeshMarker,
        Mesh2d(meshes.add(empty_mesh)),
        MeshMaterial2d(color_materials.add(ColorMaterial::from(Color::Srgba(Srgba::GREEN)))),
        Transform::default(),
        Visibility::default(),
    ));

    // let r_pi = [(0,0), (0,1), (0,2), (1,2), (2,2), (2,1), (2,0)];
    // let rpimento = [(1,0), (2,0), (0,1), (1,1), (1,2)];
    // let rabbits = [(0, 1),(0, 0),(1, 0),(2, 0),(1, -1),(4, 1),(5, 1),(6, 1),(5, 0),];
    let glider = [(1,0), (2,0), (3,0), (3,1), (2,2)];
    state.life = enliven(&glider);
    state.cells = points(&state.life);
}

fn evaluate_hashlife_generation(
    time: Res<Time<Virtual>>,
    mut timer: ResMut<GenerationTimer>,
    mut state: ResMut<SimulationState>,
) {
    if  time.is_paused() {
        return;
    }

    if timer.0.tick(time.delta()).just_finished() {
        state.life = run(0, &state.life);
        state.cells.clear();
        state.cells = points(&state.life);
        state.as_mut();
    }
}

fn sync_hashlife_cells_mesh(
    state: Res<SimulationState>,
    mesh_query: Query<&Mesh2d, With<CellsMeshMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !state.is_changed() {
        return;
    }

    mesh_query.single()
              .ok()
              .and_then(|mesh| meshes.get_mut(&mesh.0))
              .map_or_default(|mut mesh| {
                  let cell_count = state.cells.len();
                  
                  let mut positions: Vec<[f32; 3]> = Vec::with_capacity(cell_count * 4);
                  let mut indices: Vec<u32> = Vec::with_capacity(cell_count * 6);
                  
                  let half_size = (GRID_CELL_SIZE - 2.0) / 2.0;

                  state.cells
                       .iter()
                       .enumerate()
                       .for_each(|(i, &(x, y))| {
                            let cx = x as f32 * GRID_CELL_SIZE;
                            let cy = y as f32 * GRID_CELL_SIZE;
                            let cz = 1.0; 
                
                            positions.push([cx - half_size, cy - half_size, cz]); // Bottom-Left
                            positions.push([cx + half_size, cy - half_size, cz]); // Bottom-Right
                            positions.push([cx + half_size, cy + half_size, cz]); // Top-Right
                            positions.push([cx - half_size, cy + half_size, cz]); // Top-Left
                
                            let base = (i * 4) as u32;
                            indices.push(base);     
                            indices.push(base + 1);
                            indices.push(base + 2);
                            indices.push(base);     
                            indices.push(base + 2);
                            indices.push(base + 3);
                       }); 
          
                  mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
                  mesh.insert_indices(Indices::U32(indices));
              })
}

fn control_camera(
    accumulated_scroll: Res<AccumulatedMouseScroll>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut camera_query: Query<(&mut Transform, &mut Projection), With<MainSimulationCamera>>,
) {
    let Ok((mut transform, mut projection)) = camera_query.single_mut() else { return; };

    // Safely extract the inner OrthographicProjection variants from the enum wrapper
    if let Projection::Orthographic(ref mut ortho) = *projection {
        // Handle Zoom
        if accumulated_scroll.delta.y != 0.0 {
            let factor = if accumulated_scroll.delta.y > 0.0 { 0.85 } else { 1.15 };
            ortho.scale = (ortho.scale * factor).clamp(0.1, 10.0);
        }

        // Handle Pan via Middle Mouse Drag
        if mouse_buttons.pressed(MouseButton::Middle) {
            for event in mouse_motion.read() {
                transform.translation.x -= event.delta.x * ortho.scale;
                transform.translation.y += event.delta.y * ortho.scale;
            }
        }
    }
}

fn toggle_pause(
    keyboard_input: Res<ButtonInput<KeyCode>>, 
    mut time: ResMut<Time<Virtual>>
) {
    if keyboard_input.just_pressed(KeyCode::Space) {
        if time.is_paused() {
            time.unpause();
        } else {
            time.pause();
        }
    }
}
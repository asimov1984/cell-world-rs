use crate::cell_life::{
    Life,
    enliven,
    points,
    run
};

use bevy::{
    prelude::*,
    input::{
        mouse::{
            AccumulatedMouseScroll, 
            MouseMotion
        },
        common_conditions::input_just_pressed
    },
    reflect::TypePath,
    asset::AssetMut,
    shader::ShaderRef,
    mesh::Mesh2d,
    window::PrimaryWindow,
    render::mesh::{
        Indices, 
        PrimitiveTopology
    },
    render::render_resource::{
        AsBindGroup,
    },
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
        .add_plugins((
            DefaultPlugins,
            Material2dPlugin::<CustomGridMaterial>::default(),
        ))
        .init_resource::<WorldData>()
        .init_state::<GameState>()
        .init_resource::<GenerationTimer>()
        .add_systems(Startup, setup)
        .add_systems(
            FixedUpdate,
            evaluate_hashlife_generation.run_if(in_state(GameState::Simulation)),
        )
        .add_systems(
            Update, 
            (
                process_draw_cells.run_if(in_state(GameState::Edit)),
                sync_hashlife_cells_mesh,
                control_camera, 
                toggle_simulation.run_if(input_just_pressed(KeyCode::Space))
            )
        )
        .run();
}


#[derive(Resource, Default)]
pub struct WorldData {
    pub life: Life,
    pub cells: Vec<(isize, isize)>,
}

#[derive(States)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
enum GameState {
    #[default]
    Edit,
    Simulation,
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
    mut world: ResMut<WorldData>,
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

    // let r_pi = [(0,0), (0,1), (0,2), (1,2), (2,2), (2,1), (2,0)];
    // let rpimento = [(1,0), (2,0), (0,1), (1,1), (1,2)];
    // let rabbits = [(0, 1),(0, 0),(1, 0),(2, 0),(1, -1),(4, 1),(5, 1),(6, 1),(5, 0),];
    let glider = [(1,0), (2,0), (3,0), (3,1), (2,2)];
    world.life = enliven(&glider);
    world.cells = points(&world.life);

    let empty_mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
    let cells_mesh = Mesh2d(meshes.add(empty_mesh));

    meshes.get_mut(&cells_mesh.0)
          .map_or_default(|mesh| {
              cells_to_mesh(&world.cells, mesh);
          });

    // 3. Spawn Unified Cell Render Canvas (Purely Component Driven)
    commands.spawn((
        CellsMeshMarker,
        cells_mesh,
        MeshMaterial2d(color_materials.add(ColorMaterial::from(Color::Srgba(Srgba::GREEN)))),
        Transform::default(),
        Visibility::default(),
    ));
}

fn evaluate_hashlife_generation(
    time: Res<Time<Virtual>>,
    mut timer: ResMut<GenerationTimer>,
    mut world: ResMut<WorldData>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        world.life = run(0, &world.life);
        world.cells.clear();
        world.cells = points(&world.life);
        world.as_mut();
    }
}

fn sync_hashlife_cells_mesh(
    world: Res<WorldData>,
    mesh_query: Query<&Mesh2d, With<CellsMeshMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !world.is_changed() {
        return;
    }

    mesh_query.single()
              .ok()
              .and_then(|mesh| meshes.get_mut(&mesh.0))
              .map_or_default(|mesh| {
                  cells_to_mesh(&world.cells, mesh);
              });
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

fn toggle_simulation(
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    next_state.set(match state.get() {
        GameState::Edit => GameState::Simulation,
        GameState::Simulation => GameState::Edit,
    });
}

fn cells_to_mesh(cells: &Vec<(isize, isize)>,
                 mut mesh: AssetMut<'_, Mesh>)
{                  
    let cell_count = cells.len();
    
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(cell_count * 4);
    let mut indices: Vec<u32> = Vec::with_capacity(cell_count * 6);
    
    let half_size = (GRID_CELL_SIZE - 2.0) / 2.0;

    cells.iter()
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
}


fn process_draw_cells(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut world: ResMut<WorldData>,
    mut last_stroke_cell: Local<Option<(bool, (isize, isize))>>,
) {
    let Some(cell) = grid_cell_at_cursor(&windows, &camera_query) else { return; };

    let paint = mouse_buttons.pressed(MouseButton::Left)
        .then_some(true)
        .or_else(|| mouse_buttons.pressed(MouseButton::Right)
        .then_some(false));

    let Some(paint) = paint else {
        *last_stroke_cell = None;
        return;
    };

    let start = last_stroke_cell.map_or(cell, |(last_paint, previous_cell)| {
        if last_paint == paint {
            previous_cell
        } else {
            cell
        }
    });

    if draw_cells(&mut world.cells, paint, start, cell) {
        world.life = enliven(&world.cells);
    }
    *last_stroke_cell = Some((paint, cell));
}

fn grid_cell_at_cursor(
    windows: &Query<&Window, With<PrimaryWindow>>,
    camera_query: &Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
) -> Option<(isize, isize)> {
    let window = windows.single().ok()?;
    let cursor = window.cursor_position()?;
    let (camera, camera_transform) = camera_query.single().ok()?;
    let world_position = camera
        .viewport_to_world_2d(camera_transform, cursor)
        .ok()?;

    Some((
        (world_position.x / GRID_CELL_SIZE + 0.5).floor() as isize,
        (world_position.y / GRID_CELL_SIZE + 0.5).floor() as isize,
    ))
}

fn set_cell(
    cells: &mut Vec<(isize, isize)>,
    cell: (isize, isize),
    is_alive: bool,
) -> bool {
    let already_alive = cells.contains(&cell);
    if is_alive == already_alive {
        return false;
    }

    if is_alive {
        cells.push(cell);
    } else {
        cells.retain(|&existing| existing != cell);
    }
    true
}

fn draw_cells(
    cells: &mut Vec<(isize, isize)>,
    paint: bool,
    (mut x, mut y): (isize, isize),
    (end_x, end_y): (isize, isize)
) -> bool {

    let dx = (end_x - x).abs();
    let step_x = if x < end_x { 1 } else { -1 };
    let dy = -(end_y - y).abs();
    let step_y = if y < end_y { 1 } else { -1 };
    let mut error = dx + dy;

    let mut changed = false;

    loop {
        changed |= set_cell(cells, (x, y), paint);
        if x == end_x && y == end_y {
            break;
        }

        let doubled_error = 2 * error;
        if doubled_error >= dy {
            error += dy;
            x += step_x;
        }
        if doubled_error <= dx {
            error += dx;
            y += step_y;
        }
    }

    changed 
}


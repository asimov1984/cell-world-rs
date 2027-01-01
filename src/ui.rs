use crate::{
    cell_life::{
        Life,
        enliven,
        points,
        run
    }, 
    selector::{
        cancel_is_requested,
        cancel_selection,
        rotate_is_requested,
        rotate_selection,
        delete_is_requested,
        delete_selection,
        set_clipboard_cursor,
        copy_is_requested,
        process_copy,
        cut_is_requested,
        process_cut,
        paste_is_requested,
        process_paste
    }
};

use bevy::{
    prelude::*,
    input::mouse::{
        AccumulatedMouseScroll,
        MouseMotion
    },
    picking::hover::Hovered,
    reflect::TypePath,
    asset::AssetMut,
    shader::ShaderRef,
    mesh::Mesh2d,
    render::mesh::{
        Indices,
        PrimitiveTopology,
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
    ui::Pressed,
    ui_widgets::Button as UiButton,
    window::PrimaryWindow,
};

use crate::{drawer, selector};

use std::time::Duration;

pub(crate) const GRID_CELL_SIZE: f32 = 32.0;

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditMode {
    #[default]
    Drawing,
    Selection,
}

pub(crate) fn grid_cell_at_cursor(
    windows: &Query<&Window, With<PrimaryWindow>>,
    camera_query: &Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
) -> Option<(isize, isize)> {
    let window = windows.single().ok()?;
    let cursor = window.cursor_position()?;
    let (camera, camera_transform) = camera_query.single().ok()?;
    let world_position = camera.viewport_to_world_2d(camera_transform, cursor).ok()?;

    Some((
        (world_position.x / GRID_CELL_SIZE + 0.5).floor() as isize,
        (world_position.y / GRID_CELL_SIZE + 0.5).floor() as isize,
    ))
}

pub fn run_app() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            Material2dPlugin::<CustomGridMaterial>::default(),
        ))
        .init_resource::<WorldData>()
        .init_resource::<EditMode>()
        .init_resource::<selector::SelectionState>()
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
                (
                    handle_edit_keyboard,
                    (
                        cancel_selection.run_if(cancel_is_requested),
                        rotate_selection.run_if(rotate_is_requested),
                        delete_selection.run_if(delete_is_requested),
                        (
                            set_clipboard_cursor,
                            process_copy.run_if(copy_is_requested),
                            process_cut.run_if(cut_is_requested),
                            process_paste.run_if(paste_is_requested),
                            process_selection_edit
                                .run_if(not(copy_is_requested))
                                .run_if(not(cut_is_requested))
                                .run_if(not(paste_is_requested))
                        )
                            .chain()
                            .run_if(not(cancel_is_requested))
                            .run_if(not(rotate_is_requested))
                            .run_if(not(delete_is_requested))
                    )
                        .chain()
                        .run_if(not(pointer_over_play_pause))
                        .run_if(edit_mode_is_selection),
                    process_drawing_edit
                        .run_if(not(pointer_over_play_pause))
                        .run_if(edit_mode_is_drawing),
                    draw_selection_gizmos,
                )
                    .chain()
                    .run_if(in_state(GameState::Edit)),
                sync_hashlife_cells_mesh,
                control_camera,
                toggle_simulation.run_if(toggle_simulation_is_requested),
                update_play_pause_button,
            )
        )
        .run();
}

fn handle_edit_keyboard(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<EditMode>,
    mut selection: ResMut<selector::SelectionState>,
) {
    if keyboard.just_pressed(KeyCode::KeyS) {
        *mode = EditMode::Selection;
    } else if keyboard.just_pressed(KeyCode::KeyD) {
        *mode = EditMode::Drawing;
        selection.cancel();
    }
}

fn edit_mode_is_selection(mode: Res<EditMode>) -> bool {
    *mode == EditMode::Selection
}

fn edit_mode_is_drawing(mode: Res<EditMode>) -> bool {
    *mode == EditMode::Drawing
}

fn process_selection_edit(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut selection: ResMut<selector::SelectionState>,
    mut world: ResMut<WorldData>,
) {
    selector::process_selection(
        &windows,
        &camera_query,
        &mouse_buttons,
        &keyboard,
        &mut selection,
        &mut world,
    );
}

fn process_drawing_edit(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut selection: ResMut<selector::SelectionState>,
    mut world: ResMut<WorldData>,
    mut last_stroke_cell: Local<Option<(bool, (isize, isize))>>,
) {
    selection.cancel();
    drawer::process_draw_cells(
        &windows,
        &camera_query,
        &mouse_buttons,
        &mut world,
        &mut last_stroke_cell,
    );
}

fn draw_selection_gizmos(
    selection: Res<selector::SelectionState>,
    mut gizmos: Gizmos,
) {
    selector::draw_selection_gizmos(&selection, &mut gizmos);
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
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            top: Val::Px(12.0),
            width: Val::Px(96.0),
            height: Val::Px(40.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        UiButton,
        Hovered::default(),
        BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.9)),
        PlayPauseButton,
    ))
    .with_child((
        Text::new("Play"),
        TextFont::from_font_size(20.0),
        TextColor(Color::WHITE),
        PlayPauseLabel,
    ));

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

fn cells_to_mesh(cells: &[(isize, isize)], mut mesh: AssetMut<'_, Mesh>) {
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

            positions.push([cx - half_size, cy - half_size, cz]);
            positions.push([cx + half_size, cy - half_size, cz]);
            positions.push([cx + half_size, cy + half_size, cz]);
            positions.push([cx - half_size, cy + half_size, cz]);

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


fn toggle_simulation_is_requested(
    keyboard: Res<ButtonInput<KeyCode>>,
    pressed: Query<(), (Changed<Pressed>, With<PlayPauseButton>)>,
) -> bool {
    keyboard.just_pressed(KeyCode::Space)
        || pressed.single().is_ok()
}


fn toggle_simulation(
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut selection: ResMut<selector::SelectionState>,
) {
    selection.cancel();
    next_state.set(match state.get() {
        GameState::Edit => GameState::Simulation,
        GameState::Simulation => GameState::Edit,
    });
}

fn update_play_pause_button(
    state: Res<State<GameState>>,
    mut label: Query<&mut Text, With<PlayPauseLabel>>,
) {
    if !state.is_changed() {
        return;
    }

    let Ok(mut label) = label.single_mut() else {
        return;
    };
    **label = match state.get() {
        GameState::Edit => "Play".into(),
        GameState::Simulation => "Pause".into(),
    };
}

fn pointer_over_play_pause(
    hovered: Query<&Hovered, With<PlayPauseButton>>,
) -> bool {
    hovered.single().is_ok_and(Hovered::get)
}

#[derive(Component)]
struct PlayPauseButton;

#[derive(Component)]
struct PlayPauseLabel;

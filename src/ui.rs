use crate::cell_life;

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;
use std::time::Duration;
use bevy::window::WindowResolution;
use cell_life::{Life, run, enliven, points};
use std::collections::HashSet;

const GRID_WIDTH: usize = 128;
const GRID_HEIGHT: usize = 72;
const CELL_SIZE: f32 = 5.0;
const CELL_SPACING: f32 = 1.0;

const COLOR_ALIVE: Color = Color::srgb(0.1, 0.8, 0.4);
const COLOR_DEAD: Color = Color::srgb(0.15, 0.15, 0.15);
const COLOR_BG: Color = Color::srgb(0.05, 0.05, 0.05);


pub fn run_app() {
    App::new()
        .insert_resource(ClearColor(COLOR_BG))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Game of Life - Bevy 0.20.0".into(),
                resolution: WindowResolution::new(
                    ((GRID_WIDTH as f32 * (CELL_SIZE + CELL_SPACING)) + CELL_SPACING) as u32,
                    ((GRID_HEIGHT as f32 * (CELL_SIZE + CELL_SPACING)) + CELL_SPACING) as u32,
                ),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<LifeState>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            game_of_life_step.run_if(on_timer(Duration::from_millis(100))),
        )
        .run();
}


#[derive(Resource)]
struct LifeState {
    life: Life,
}

#[derive(Component)]
struct CellComponent {
    x: usize,
    y: usize,
}


impl Default for LifeState {
    fn default() -> Self {
        // let rabbits = [(0, 1),(0, 0),(1, 0),(2, 0),(1, -1),(4, 1),(5, 1),(6, 1),(5, 0),];
        // let glider = [(1,0), (2,0), (3,0), (3,1), (2,2)];
        let r_pi = [(0,0), (0,1), (0,2), (1,2), (2,2), (2,1), (2,0)];
        // let rpimento = [(1,0), (2,0), (0,1), (1,1), (1,2)];

        Self {
            life: enliven(&r_pi)
        }
    }
}

fn setup(mut commands: Commands, state: Res<LifeState>) {
    commands.spawn(Camera2d);

    let live_cells = points(&state.life)
        .into_iter()
        .collect::<HashSet<_>>();
    let half_width = (GRID_WIDTH / 2) as isize;
    let half_height = (GRID_HEIGHT / 2) as isize;

    let x_offset = -((GRID_WIDTH as f32 * (CELL_SIZE + CELL_SPACING)) / 2.0)
        + (CELL_SIZE as f32 / 2.0)
        + CELL_SPACING as f32;
    let y_offset = -((GRID_HEIGHT as f32 * (CELL_SIZE + CELL_SPACING)) / 2.0)
        + (CELL_SIZE as f32 / 2.0)
        + CELL_SPACING as f32;

    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            let pos_x = x_offset + x as f32 * (CELL_SIZE + CELL_SPACING);
            let pos_y = y_offset + y as f32 * (CELL_SIZE + CELL_SPACING);
            let point = (x as isize - half_width, y as isize - half_height);

            commands.spawn((
                Sprite {
                    color: if live_cells.contains(&point) {
                        COLOR_ALIVE
                    } else {
                        COLOR_DEAD
                    },
                    custom_size: Some(Vec2::new(CELL_SIZE as f32, CELL_SIZE as f32)),
                    ..default()
                },
                Transform::from_xyz(pos_x, pos_y, 0.0),
                CellComponent { x, y },
            ));
        }
    }
}

fn game_of_life_step(
    mut state: ResMut<LifeState>,
    mut query: Query<(&CellComponent, &mut Sprite)>,
) {
    state.life = run(0, &state.life);

    let points = points(&state.life);

    let live_cells = points.into_iter().collect::<HashSet<_>>();
    let half_width = (GRID_WIDTH / 2) as isize;
    let half_height = (GRID_HEIGHT / 2) as isize;

    for (cell, mut sprite) in query.iter_mut() {
        let point = (
            cell.x as isize - half_width,
            cell.y as isize - half_height,
        );
        sprite.color = if live_cells.contains(&point) {
            COLOR_ALIVE
        } else {
            COLOR_DEAD
        };
    }
}

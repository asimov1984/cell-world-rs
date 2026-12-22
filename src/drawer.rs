use crate::cell_life::enliven;
use crate::ui::{GRID_CELL_SIZE, MainSimulationCamera, WorldData};

use bevy::{
    prelude::*,
    window::PrimaryWindow,
};

pub(crate) fn process_draw_cells(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut world: ResMut<WorldData>,
    mut last_stroke_cell: Local<Option<(bool, (isize, isize))>>,
) {
    let paint = mouse_buttons
        .pressed(MouseButton::Left)
        .then_some(true)
        .or_else(|| mouse_buttons.pressed(MouseButton::Right).then_some(false));

    match paint {
        None => {
            last_stroke_cell.take();
        }
        Some(paint) => {
            if let Some(cell) = grid_cell_at_cursor(&windows, &camera_query) {
                let start =
                    last_stroke_cell.map_or(cell, |(last_paint, previous_cell)| {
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
        }
    }
}

fn grid_cell_at_cursor(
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

fn set_cell(cells: &mut Vec<(isize, isize)>, cell: (isize, isize), is_alive: bool) -> bool {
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
    (end_x, end_y): (isize, isize),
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

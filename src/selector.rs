use crate::ui::{GRID_CELL_SIZE, MainSimulationCamera};

use bevy::{
    math::Isometry2d,
    prelude::*,
    window::PrimaryWindow,
};

#[derive(Resource, Default)]
pub(crate) struct SelectionState {
    pub anchor: Option<(isize, isize)>,
    pub preview: Option<(isize, isize)>,
    pub selected: Vec<(isize, isize)>,
}

pub(crate) fn process_selection(
    windows: &Query<&Window, With<PrimaryWindow>>,
    camera_query: &Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mouse_buttons: &Res<ButtonInput<MouseButton>>,
    selection: &mut SelectionState,
) {
    let Some(cell) = crate::ui::grid_cell_at_cursor(windows, camera_query) else {
        return;
    };

    if mouse_buttons.just_pressed(MouseButton::Left) {
        selection.anchor = Some(cell);
        selection.preview = Some(cell);
        selection.selected = vec![cell];
    } else if mouse_buttons.pressed(MouseButton::Left) {
        if let Some(anchor) = selection.anchor {
            selection.preview = Some(cell);
            selection.selected = rectangle_cells(anchor, cell);
        }
    } else if mouse_buttons.just_released(MouseButton::Left) {
        if let (Some(anchor), Some(_)) = (selection.anchor, selection.preview) {
            selection.selected = rectangle_cells(anchor, cell);
        }
        selection.anchor = None;
        selection.preview = None;
    }
}

fn rectangle_cells(
    (start_x, start_y): (isize, isize),
    (end_x, end_y): (isize, isize),
) -> Vec<(isize, isize)> {
    let min_x = start_x.min(end_x);
    let max_x = start_x.max(end_x);
    let min_y = start_y.min(end_y);
    let max_y = start_y.max(end_y);

    let mut cells =
        Vec::with_capacity((max_x - min_x + 1) as usize * (max_y - min_y + 1) as usize);
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            cells.push((x, y));
        }
    }
    cells
}

pub(crate) fn draw_selection_gizmos(
    selection: &SelectionState,
    gizmos: &mut Gizmos,
) {
    for &(x, y) in &selection.selected {
        let center = Vec2::new(x as f32 * GRID_CELL_SIZE, y as f32 * GRID_CELL_SIZE);
        gizmos.rect_2d(
            Isometry2d::from_translation(center),
            Vec2::splat(GRID_CELL_SIZE - 2.0),
            Srgba::rgb(1.0, 0.85, 0.2).with_alpha(0.95),
        );
        gizmos.rect_2d(
            Isometry2d::from_translation(center),
            Vec2::splat(GRID_CELL_SIZE + 5.0),
            Srgba::rgb(1.0, 0.65, 0.1).with_alpha(0.28),
        );
    }

    if let (Some(anchor), Some(preview)) = (selection.anchor, selection.preview) {
        let min_x = anchor.0.min(preview.0);
        let max_x = anchor.0.max(preview.0);
        let min_y = anchor.1.min(preview.1);
        let max_y = anchor.1.max(preview.1);
        let center_x = (min_x + max_x) as f32 * 0.5 * GRID_CELL_SIZE;
        let center_y = (min_y + max_y) as f32 * 0.5 * GRID_CELL_SIZE;
        let size = Vec2::new(
            (max_x - min_x + 1) as f32 * GRID_CELL_SIZE,
            (max_y - min_y + 1) as f32 * GRID_CELL_SIZE,
        );
        gizmos.rect_2d(
            Isometry2d::from_translation(Vec2::new(center_x, center_y)),
            size,
            Srgba::rgb(0.2, 0.9, 1.0).with_alpha(0.9),
        );
    }
}

use crate::cell_life::enliven;
use crate::ui::{GRID_CELL_SIZE, MainSimulationCamera, WorldData};

use bevy::{math::Isometry2d, prelude::*, window::PrimaryWindow};

#[derive(Resource, Default)]
pub(crate) struct SelectionState {
    pub anchor: Option<(isize, isize)>,
    pub preview: Option<(isize, isize)>,
    pub selected: Vec<(isize, isize)>,
    selection_base: Vec<(isize, isize)>,
    stacking: bool,
    pub clipboard: Option<Clipboard>,
    pub clipboard_cursor: Option<(isize, isize)>,
}

impl SelectionState {
    pub(crate) fn cancel(&mut self) {
        self.anchor = None;
        self.preview = None;
        self.selected.clear();
        self.selection_base.clear();
        self.stacking = false;
        self.clipboard = None;
        self.clipboard_cursor = None;
    }
}

#[derive(Clone)]
pub(crate) struct Clipboard {
    pub cells: Vec<(isize, isize)>,
    pub cut: bool,
}


pub(crate) fn cancel_is_requested(
    keyboard: Res<ButtonInput<KeyCode>>
) -> bool {
    keyboard.just_pressed(KeyCode::Escape)
}


pub(crate) fn cancel_selection(
    mut selection: ResMut<SelectionState>
) {
    selection.clipboard = None;
    selection.clipboard_cursor = None;
}


pub(crate) fn rotate_is_requested(
    keyboard: Res<ButtonInput<KeyCode>>
) -> bool {
    keyboard.any_pressed([
        KeyCode::ControlLeft, 
        KeyCode::ControlRight
    ]) && keyboard.just_pressed(KeyCode::KeyR)
}


pub(crate) fn rotate_selection(
    mut selection: ResMut<SelectionState>
) {
    rotate_clipboard(&mut selection);
}

pub(crate) fn delete_is_requested(
    keyboard: Res<ButtonInput<KeyCode>>
) -> bool {
    keyboard.just_pressed(KeyCode::Delete)
}

pub(crate) fn delete_selection(
    mut selection: ResMut<SelectionState>, 
    mut world: ResMut<WorldData>
) {
    if selection.selected.is_empty() {
        return;
    }

    for cell in &selection.selected {
        world.cells.retain(|&world_cell| world_cell != *cell);
    }
    world.life = enliven(&world.cells);

    selection.anchor = None;
    selection.preview = None;
    selection.selected.clear();
}


pub(crate) fn set_clipboard_cursor(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mut selection: ResMut<SelectionState>, 
) {
    let Some(cell) = crate::ui::grid_cell_at_cursor(&windows, &camera_query) else {
        return;
    };

    selection.clipboard_cursor = selection.clipboard.as_ref().map(|_| cell);
}


pub(crate) fn copy_is_requested(
    keyboard: Res<ButtonInput<KeyCode>>
) -> bool {
    keyboard.any_pressed([
        KeyCode::ControlLeft, 
        KeyCode::ControlRight
    ]) && keyboard.just_pressed(KeyCode::KeyC)
}


pub(crate) fn process_copy(
    mut selection: ResMut<SelectionState>, 
    mut world: ResMut<WorldData>
) {
    copy_selection(&mut selection, &mut world, false);
}


pub(crate) fn cut_is_requested(
    keyboard: Res<ButtonInput<KeyCode>>
) -> bool {
    keyboard.any_pressed([
        KeyCode::ControlLeft, 
        KeyCode::ControlRight
    ]) && keyboard.just_pressed(KeyCode::KeyX)
}


pub(crate) fn process_cut(
    mut selection: ResMut<SelectionState>, 
    mut world: ResMut<WorldData>
) {
    copy_selection(&mut selection, &mut world, true);
}

pub(crate) fn paste_is_requested(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    selection: Res<SelectionState>,
) -> bool {
    let control_pressed = keyboard.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);

    selection.clipboard.is_some()
        && !control_pressed
        && mouse_buttons.just_pressed(MouseButton::Left)
}

pub(crate) fn process_paste(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mut selection: ResMut<SelectionState>,
    mut world: ResMut<WorldData>,
) {
    let Some(cell) = crate::ui::grid_cell_at_cursor(&windows, &camera_query) else {
        return;
    };

    paste_clipboard(&mut selection, &mut world, cell);
}

pub(crate) fn process_selection(
    windows: &Query<&Window, With<PrimaryWindow>>,
    camera_query: &Query<(&Camera, &GlobalTransform), With<MainSimulationCamera>>,
    mouse_buttons: &Res<ButtonInput<MouseButton>>,
    keyboard: &Res<ButtonInput<KeyCode>>,
    selection: &mut SelectionState,
    world: &mut WorldData,
) {
    let Some(cell) = crate::ui::grid_cell_at_cursor(&windows, &camera_query) else {
        return;
    };

    let control_pressed = keyboard.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);

    if mouse_buttons.just_pressed(MouseButton::Left) {
        selection.anchor = Some(cell);
        selection.preview = Some(cell);
        selection.stacking = control_pressed;
        if selection.stacking {
            selection.selection_base = selection.selected.clone();
            selection.selected = union_cells(
                selection.selection_base.clone(),
                living_cells_in_rectangle(world, cell, cell),
            );
        } else {
            selection.selection_base.clear();
            selection.selected = living_cells_in_rectangle(world, cell, cell);
        }
    } else if mouse_buttons.pressed(MouseButton::Left) {
        if let Some(anchor) = selection.anchor {
            selection.preview = Some(cell);
            if selection.stacking {
                selection.selected = union_cells(
                    selection.selection_base.clone(),
                    living_cells_in_rectangle(world, anchor, cell),
                );
            } else {
                selection.selected = living_cells_in_rectangle(world, anchor, cell);
            }
        }
    } else if mouse_buttons.just_released(MouseButton::Left) {
        if let (Some(anchor), Some(_)) = (selection.anchor, selection.preview) {
            if selection.stacking {
                selection.selected = union_cells(
                    selection.selection_base.clone(),
                    living_cells_in_rectangle(world, anchor, cell),
                );
            } else {
                selection.selected = living_cells_in_rectangle(world, anchor, cell);
            }
        }
        selection.anchor = None;
        selection.preview = None;
        selection.selection_base.clear();
        selection.stacking = false;
    }
}

fn union_cells(mut first: Vec<(isize, isize)>, second: Vec<(isize, isize)>) -> Vec<(isize, isize)> {
    first.extend(second);
    first.sort();
    first.dedup();
    first
}

fn living_cells_in_rectangle(
    world: &WorldData,
    (start_x, start_y): (isize, isize),
    (end_x, end_y): (isize, isize),
) -> Vec<(isize, isize)> {
    let min_x = start_x.min(end_x);
    let max_x = start_x.max(end_x);
    let min_y = start_y.min(end_y);
    let max_y = start_y.max(end_y);

    world
        .cells
        .iter()
        .copied()
        .filter(|&(x, y)| x >= min_x && x <= max_x && y >= min_y && y <= max_y)
        .collect()
}

fn copy_selection(selection: &mut SelectionState, world: &mut WorldData, cut: bool) {
    if selection.selected.is_empty() {
        return;
    }

    let mut absolute_cells: Vec<(isize, isize)> = selection
        .selected
        .iter()
        .filter(|cell| world.cells.contains(cell))
        .copied()
        .collect();
    absolute_cells.sort();
    absolute_cells.dedup();

    if absolute_cells.is_empty() {
        return;
    }

    let anchor = absolute_cells[0];
    let mut cells: Vec<(isize, isize)> = absolute_cells
        .iter()
        .map(|&(x, y)| (x - anchor.0, y - anchor.1))
        .collect();
    cells.sort();

    if cut {
        for &(x, y) in &absolute_cells {
            world.cells.retain(|&cell| cell != (x, y));
        }
        world.life = enliven(&world.cells);
    }

    selection.clipboard = Some(Clipboard { cells, cut });
}


fn rotate_clipboard(selection: &mut SelectionState) {
    let Some(clipboard) = selection.clipboard.as_mut() else {
        return;
    };

    // Rotate clockwise in grid coordinates (the y axis points up).
    clipboard.cells.iter_mut().for_each(|cell| {
        let (x, y) = *cell;
        *cell = (y, -x);
    });
    clipboard.cells.sort();
    clipboard.cells.dedup();
}

fn paste_clipboard(selection: &mut SelectionState, world: &mut WorldData, cursor: (isize, isize)) {
    let Some(clipboard) = selection.clipboard.as_ref() else {
        return;
    };

    let pasted: Vec<(isize, isize)> = clipboard
        .cells
        .iter()
        .map(|&(x, y)| (cursor.0 + x, cursor.1 + y))
        .collect();

    for cell in pasted {
        if !world.cells.contains(&cell) {
            world.cells.push(cell);
        }
    }
    world.life = enliven(&world.cells);

    if clipboard.cut {
        selection.clipboard = None;
        selection.clipboard_cursor = None;
    }
}

pub(crate) fn draw_selection_gizmos(selection: &SelectionState, gizmos: &mut Gizmos) {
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

    if let (Some(clipboard), Some((cursor_x, cursor_y))) =
        (&selection.clipboard, selection.clipboard_cursor)
    {
        for &(x, y) in &clipboard.cells {
            let center = Vec2::new(
                (cursor_x + x) as f32 * GRID_CELL_SIZE,
                (cursor_y + y) as f32 * GRID_CELL_SIZE,
            );
            gizmos.rect_2d(
                Isometry2d::from_translation(center),
                Vec2::splat(GRID_CELL_SIZE - 2.0),
                Srgba::rgb(0.3, 1.0, 0.5).with_alpha(0.8),
            );
        }
    }
}

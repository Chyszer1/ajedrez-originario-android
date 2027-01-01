use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::ui::{OverflowAxis, ScrollPosition, UiGlobalTransform};

pub struct TouchScrollPlugin;

impl Plugin for TouchScrollPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (handle_touch_scroll, handle_mouse_wheel_scroll));
    }
}

fn clamp_scroll_y(scroll: &mut ScrollPosition, computed: &ComputedNode, delta_y: f32) {
    let max_scroll =
        ((computed.content_size.y - computed.size.y).max(0.0)) * computed.inverse_scale_factor;
    scroll.y = (scroll.y + delta_y).clamp(0.0, max_scroll);
}

fn handle_touch_scroll(
    touches: Res<Touches>,
    windows: Query<&Window>,
    mut scrollables: Query<(
        &Node,
        &ComputedNode,
        &UiGlobalTransform,
        &mut ScrollPosition,
    )>,
) {
    let Some(touch) = touches.iter().next() else {
        return;
    };
    let delta = touch.delta();
    if delta.y.abs() < 0.25 {
        return;
    }

    let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
    let physical_pos = touch.position() * scale;

    // Arrastrar dedo hacia arriba (delta.y < 0) desplaza el contenido hacia abajo (scroll.y aumenta).
    let scroll_delta = -delta.y;

    let mut matched = false;
    for (node, computed, transform, mut scroll) in scrollables.iter_mut() {
        if node.overflow.y != OverflowAxis::Scroll {
            continue;
        }
        if computed.contains_point(*transform, physical_pos) {
            clamp_scroll_y(&mut scroll, computed, scroll_delta);
            matched = true;
        }
    }

    // Fallback: si no coincidió el punto exacto (p.ej. borde), scrollear el contenedor scrollable más grande visible.
    if !matched
        && let Some((_, computed, _, mut scroll)) = scrollables
            .iter_mut()
            .filter(|(n, c, _, _)| n.overflow.y == OverflowAxis::Scroll && c.size.y > 0.0)
            .max_by(|a, b| a.1.size.y.total_cmp(&b.1.size.y))
    {
        clamp_scroll_y(&mut scroll, computed, scroll_delta);
    }
}

fn handle_mouse_wheel_scroll(
    mut wheel_events: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    mut scrollables: Query<(
        &Node,
        &ComputedNode,
        &UiGlobalTransform,
        &mut ScrollPosition,
    )>,
) {
    let mut total_delta = 0.0;
    for ev in wheel_events.read() {
        total_delta += match ev.unit {
            MouseScrollUnit::Line => -ev.y * 36.0,
            MouseScrollUnit::Pixel => -ev.y,
        };
    }
    if total_delta.abs() < 0.1 {
        return;
    }

    let physical_cursor = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position().map(|p| p * w.scale_factor()));

    for (node, computed, transform, mut scroll) in scrollables.iter_mut() {
        if node.overflow.y != OverflowAxis::Scroll {
            continue;
        }
        let hit = physical_cursor.is_none_or(|pos| computed.contains_point(*transform, pos));
        if hit {
            clamp_scroll_y(&mut scroll, computed, total_delta);
        }
    }
}

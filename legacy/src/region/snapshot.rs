//! Round-trip the split tree emitted by workspace(). Reuse the live View
//! entities so restoring a layout cannot reset their editors or install code.
use super::{DockArea, DockPlacement};
use super::{DockAreaState, DockLayout, View};
use gpui::{App, Entity, Window, px};
use gpui_base::dock::{PanelInfo, PanelState};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutError {
    Version,
    UnsupportedDock,
    InvalidGroup,
    InvalidSize,
    ViewMismatch,
}

/// Hosts may serialize DockArea::dump with serde. View keys must be unique
/// and stable within this workspace. Validate all docks before changing any live layout.
pub fn restore_layout(
    saved: &DockAreaState,
    views: &[Entity<View>],
    area: &Entity<DockArea>,
    w: &mut Window,
    cx: &mut App,
) -> Result<(), LayoutError> {
    if saved.version != Some(1) {
        return Err(LayoutError::Version);
    }
    let mut available = HashMap::new();
    for view in views {
        if available
            .insert(view.read(cx).key(), view.clone())
            .is_some()
        {
            return Err(LayoutError::ViewMismatch);
        }
    }
    let layout = group(&saved.center, &mut available, 0)?;
    let mut docks = Vec::new();
    use DockPlacement::*;
    for (place, state) in [
        (Left, &saved.left_dock),
        (Right, &saved.right_dock),
        (Bottom, &saved.bottom_dock),
    ] {
        let Some(dock) = state else {
            docks.push((place, None));
            continue;
        };
        if dock.placement() != place
            || !dock.open()
                && area.read(cx).has_dock(place)
                && !area.read(cx).is_dock_collapsible(place)
        {
            return Err(LayoutError::UnsupportedDock);
        }
        if !f32::from(dock.size()).is_finite() || dock.size() <= px(0.) {
            return Err(LayoutError::InvalidSize);
        }
        let tree = group(dock.panel(), &mut available, 0)?;
        docks.push((place, Some((tree, dock.size(), dock.open()))))
    }
    if !available.is_empty() {
        return Err(LayoutError::ViewMismatch);
    }
    area.update(cx, |area, cx| {
        area.set_center(layout, w, cx);
        for (place, config) in docks {
            if let Some((tree, size, open)) = config {
                area.set_dock(place, tree, w, cx);
                area.set_dock_size(place, size, w, cx);
                if area.is_dock_open(place) != open {
                    area.toggle_dock(place, w, cx)
                }
            } else if area.has_dock(place) {
                area.remove_dock(place, w, cx)
            }
        }
    });
    Ok(())
}
fn group(
    node: &PanelState,
    available: &mut HashMap<&str, Entity<View>>,
    depth: usize,
) -> Result<DockLayout, LayoutError> {
    use LayoutError::*;
    if depth >= 64 || node.children.is_empty() {
        return Err(InvalidGroup);
    }
    match &node.info {
        PanelInfo::Stack { sizes, axis } => {
            if sizes.len() != node.children.len() {
                return Err(InvalidSize);
            }
            let mut layout = match axis {
                0 => DockLayout::h_split(),
                1 => DockLayout::v_split(),
                _ => return Err(InvalidGroup),
            };
            for (child, &size) in node.children.iter().zip(sizes) {
                if !f32::from(size).is_finite() || size < px(0.) {
                    return Err(InvalidSize);
                }
                layout = layout.child(
                    group(child, available, depth + 1)?,
                    (size > px(0.)).then_some(size),
                )
            }
            Ok(layout)
        }
        PanelInfo::Tabs { active_index } => {
            if *active_index >= node.children.len() {
                return Err(InvalidGroup);
            }
            let mut tabs = DockLayout::tabs();
            for child in &node.children {
                if !matches!(child.info, PanelInfo::Panel(_)) || !child.children.is_empty() {
                    return Err(InvalidGroup);
                }
                let view = available
                    .remove(child.panel_name.as_str())
                    .ok_or(ViewMismatch)?;
                tabs = tabs.panel(view)
            }
            Ok(tabs.active_index(*active_index))
        }
        PanelInfo::Panel(_) => Err(InvalidGroup),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_sizes_or_empty_tabs_never_build_a_dock() {
        let mut root = PanelState::new("split");
        root.children.push(PanelState::new("tabs"));
        root.info = PanelInfo::stack(vec![px(-1.)], gpui::Axis::Horizontal);
        let mut views = HashMap::new();
        assert!(matches!(
            group(&root, &mut views, 0),
            Err(LayoutError::InvalidSize)
        ));
        root.info = PanelInfo::stack(vec![px(50.)], gpui::Axis::Horizontal);
        assert!(matches!(
            group(&root, &mut views, 0),
            Err(LayoutError::InvalidGroup)
        ));
    }
}

//! Adapt the kit's compatibility rules to GPUI Base's tab and content targets.
use std::{any::Any, collections::HashMap, rc::Rc};

use gpui::{App, AppContext, Entity, WeakEntity, Window};
use gpui_base::dock::{DockArea, DockLayout, DragPanel, PanelId, TabGroupContext};

use super::{DropKind, Policy, Tabs, View};

/// A single view in a region. Use directly in a workspace or as a split child.
pub fn region(view: Entity<View>) -> DockLayout {
    DockLayout::tabs().panel(view)
}

/// Fixed, resizable regions. A single view fills its region. Grouping multiple
/// views gives them a tab strip for switching, with dragging disabled.
pub fn workspace(layout: DockLayout, window: &mut Window, cx: &mut App) -> Entity<DockArea> {
    workspace_with_policies::<()>(layout, [], window, cx)
}

/// Opt into tabs and movement per view. Unlisted views retain the defaults
/// and cannot participate in moves. The host owns the initial layout and sizes.
pub fn workspace_with_policies<K: Clone + PartialEq + 'static>(
    layout: DockLayout,
    views: impl IntoIterator<Item = (Entity<View>, Policy<K>)>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<DockArea> {
    let policies = views
        .into_iter()
        .map(|(view, policy)| (PanelId::from(view.entity_id()), policy))
        .collect();
    let dock = cx.new(|cx| {
        let skin = Skin {
            dock: cx.weak_entity(),
            rules: Rc::new(policies),
        };
        DockArea::new("workspace", Some(1), window, cx).with_renderer(Rc::new(skin))
    });
    dock.update(cx, |area, cx| area.set_center(layout, window, cx));
    dock
}

#[derive(Clone)]
pub struct Skin<K> {
    dock: WeakEntity<DockArea>,
    rules: Rc<HashMap<PanelId, Policy<K>>>,
}

impl<K: Clone + PartialEq + 'static> Skin<K> {
    // A mixed group always retains an accessible horizontal tab strip.
    pub fn tabs(&self, group: &TabGroupContext, cx: &App) -> Tabs {
        let mut modes = group.panels().iter().map(|panel| {
            self.rules
                .get(&panel.panel_id(cx))
                .map_or(Tabs::None, |rule| rule.tabs)
        });
        let mode = modes.next().unwrap_or_default();
        if (mode == Tabs::None && group.panels().len() > 1) || modes.any(|m| m != mode) {
            Tabs::Horizontal
        } else {
            mode
        }
    }

    // An enclosing dock also receives drag moves from nested workspaces.
    // Match DockArea::move_panel, which only moves its own registered panels.
    pub fn owns(&self, drag: &DragPanel, cx: &App) -> bool {
        self.dock
            .upgrade()
            .is_some_and(|dock| dock.read(cx).panel(drag.panel()).is_some())
    }

    pub fn movable(&self, id: PanelId) -> bool {
        self.rules.get(&id).is_some_and(|policy| policy.movable)
    }

    pub fn drop_filter(
        &self,
        target: Rc<TabGroupContext>,
        kind: DropKind,
    ) -> impl Fn(&dyn Any, &mut Window, &mut App) -> bool + Clone + use<K> {
        let skin = self.clone();
        move |payload, _, cx| {
            let Some(drag) = payload.downcast_ref::<DragPanel>() else {
                return true;
            };
            if !target.is_droppable() || !skin.owns(drag, cx) {
                return false;
            }
            let Some(source) = skin.rules.get(&drag.panel()) else {
                return false;
            };
            source.movable
                && target.panels().iter().all(|panel| {
                    skin.rules
                        .get(&panel.panel_id(cx))
                        .is_some_and(|p| source.can_dock(p, &[], kind))
                })
        }
    }
}

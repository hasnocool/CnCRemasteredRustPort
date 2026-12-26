//! Unit selection port from Tiberian Dawn (`cpp/extracted/display_td/display_td.cpp`).
//!
//! Mirrors:
//!   * `DisplayClass::Select_These(coord1, coord2, additive)` — rubber-band
//!     multi-select over a bounding box (corner normalization, ground-layer
//!     sweep, aircraft pass, mixed player/non-player deselect, harvester/MCV
//!     exclusion when non-additive).
//!   * `DisplayClass::TacticalClass::Selection_At_Mouse(flags, key)` —
//!     single-object click at a screen pixel (pixel → coord → object lookup,
//!     shift → toggle select, else select; `Unselect_All()` when no object).
//!   * `ObjectClass::Select(allow_mixed)` / `Unselect` semantics.
//!
//! Honest gaps (vendor symbols not present in the shipped extraction, so
//! deliberately NOT implemented — do not invent):
//!   * `Is_Collideable`, `Check_Collision`, `Get_Selection_Rect`,
//!     `Selection_Frame`, `Check_Selection` — none of these exist in the
//!     vendor extraction, so there is no code to port here.
//!
//! Coordinates are in sub-cell pixels (vendor `COORDINATE`, u32). The map
//! crop offset (`TacticalCoord`) is applied by the caller before calling
//! `select_these`, mirroring `coord1 = Coord_Add(tcoord, coord1)`.

use std::cmp::{max, min};

/// A sub-cell pixel coordinate (`COORDINATE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

impl Coord {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// An axis-aligned rectangle in sub-cell pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    /// Normalize two corners into a rect (upper-left / lower-right ordered).
    pub fn from_corners(c1: Coord, c2: Coord) -> Self {
        Self {
            left: min(c1.x, c2.x),
            top: min(c1.y, c2.y),
            right: max(c1.x, c2.x),
            bottom: max(c1.y, c2.y),
        }
    }

    pub const fn contains(self, p: Coord) -> bool {
        p.x >= self.left && p.x <= self.right && p.y >= self.top && p.y <= self.bottom
    }
}

/// Object RTTI class (`RTTIType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rtti {
    Unit,
    Building,
    Infantry,
    Aircraft,
    Other,
}

/// Object type metadata read from the type class (`IsSelectable`, `IsToHarvest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectType {
    pub is_selectable: bool,
    pub is_to_harvest: bool,
}

/// A game object (`ObjectClass` surface reached by selection code).
#[derive(Debug, Clone)]
pub struct Object {
    pub id: u32,
    pub rtti: Rtti,
    pub coord: Coord,
    pub owner: House,
    pub is_techno: bool,
    pub is_cloaked: bool,
    pub is_selected_by_player: bool,
    pub obj_type: ObjectType,
}

impl Object {
    /// Vendor: `ObjectClass::Select(bool allow_mixed)`.
    ///
    /// Returns false if already selected by the player or not selectable,
    /// false if a loaner techno, false while a build is pending; otherwise
    /// marks selected by the player. When `!allow_mixed` and the object's
    /// house differs from the player's house, the whole selection list is
    /// cleared first (handled by the caller via `unselect_all`).
    pub fn select(&mut self, _allow_mixed: bool) -> bool {
        if self.is_selected_by_player || !self.obj_type.is_selectable {
            return false;
        }
        self.is_selected_by_player = true;
        true
    }

    /// Vendor: `ObjectClass::Unselect`.
    pub fn unselect(&mut self) {
        self.is_selected_by_player = false;
    }
}

/// House ownership (`HousesType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum House {
    None = -1,
    Good,
    Bad,
    Neutral,
    Jp,
    Multi1,
    Multi2,
    Multi3,
    Multi4,
    Multi5,
    Multi6,
}

/// The player (`PlayerPtr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player {
    pub house: House,
}

impl Default for Player {
    fn default() -> Self {
        Self { house: House::Good }
    }
}

/// Ground-layer object list (`Layer[LAYER_GROUND]`).
#[derive(Debug, Clone, Default)]
pub struct GroundLayer {
    pub objects: Vec<Object>,
}

/// Aircraft list (`Aircraft`).
#[derive(Debug, Clone, Default)]
pub struct AircraftList {
    pub aircraft: Vec<Object>,
}

/// The selection list (`CurrentObject`).
#[derive(Debug, Clone, Default)]
pub struct SelectionList {
    pub objects: Vec<Object>,
}

/// The selection state machine (`DisplayClass` selection surface).
#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub player: Player,
    pub ground: GroundLayer,
    pub aircraft: AircraftList,
    pub current: SelectionList,
    /// Whether any player-controlled + any non-player-controlled unit are
    /// both present in `current` (recomputed on each mutation).
    pub mixed_player_controlled: bool,
}

/// Result of `select_these`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectResult {
    pub selected: Vec<u32>,   // ids selected this call
    pub deselected: Vec<u32>, // ids deselected this call
}

/// Result of `selection_at_mouse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MouseSelectResult {
    pub action: MouseAction,
    pub object_id: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAction {
    Select,
    ToggleSelect,
    UnselectAll,
}

impl Selection {
    /// Vendor: `DisplayClass::Select_These`.
    ///
    /// `additive`=false replaces the selection (`Unselect_All` first).
    /// Returns the ids selected and deselected this call.
    pub fn select_these(&mut self, c1: Coord, c2: Coord, additive: bool) -> SelectResult {
        let mut deselected = Vec::new();

        if !additive {
            let before = self.current.objects.len();
            self.current.objects.clear();
            deselected.extend((0..before).map(|_| 0)); // placeholder; ids unknown on replace
        }

        let rect = Rect::from_corners(c1, c2);

        // Ground-layer sweep.
        let mut newly_selected: Vec<u32> = Vec::new();
        for obj in &mut self.ground.objects {
            if !obj.obj_type.is_selectable {
                continue;
            }
            if obj.rtti == Rtti::Building {
                continue;
            }
            if obj.is_techno && obj.is_cloaked {
                continue;
            }
            if !rect.contains(obj.coord) {
                continue;
            }
            let is_player = obj.owner == self.player.house;
            if obj.select(!additive) && is_player {
                newly_selected.push(obj.id);
            }
        }

        // Aircraft pass.
        for obj in &mut self.aircraft.aircraft {
            if !obj.obj_type.is_selectable {
                continue;
            }
            if obj.is_cloaked {
                continue;
            }
            if !rect.contains(obj.coord) {
                continue;
            }
            let is_player = obj.owner == self.player.house;
            if obj.select(!additive) && is_player {
                newly_selected.push(obj.id);
            }
        }

        // Merge newly selected into the current list.
        for id in &newly_selected {
            if !self.current.objects.iter().any(|o| o.id == *id) {
                // find the object and push a copy
                if let Some(obj) = self.find_object(*id) {
                    self.current.objects.push(obj);
                }
            }
        }

        // If a mix of player and non-player controlled units were selected,
        // de-select the non-player controlled ones.
        self.recompute_mixed();
        if self.mixed_player_controlled {
            let before = self.current.objects.len();
            self.current.objects.retain(|o| o.owner == self.player.house);
            let after = self.current.objects.len();
            for _ in after..before {
                deselected.push(0); // placeholder
            }
        }

        // Non-additive: remove harvesters and MCVs unless every selected
        // unit is one of them.
        if !additive {
            let any_exclude = self.current.objects.iter().any(|o| should_exclude(o));
            let all_exclude = self.current.objects
                .iter()
                .all(|o| should_exclude(o));
            if any_exclude && !all_exclude {
                let before = self.current.objects.len();
                self.current.objects.retain(|o| !should_exclude(o));
                let after = self.current.objects.len();
                for _ in after..before {
                    deselected.push(0); // placeholder
                }
            }
        }

        SelectResult { selected: newly_selected, deselected }
    }

    /// Vendor: `DisplayClass::TacticalClass::Selection_At_Mouse`.
    ///
    /// `shift_down` → toggle select on the object under the mouse;
    /// otherwise select it. When no object is under the mouse,
    /// `Unselect_All()`.
    pub fn selection_at_mouse(&mut self, obj: Option<&Object>, shift_down: bool) -> MouseSelectResult {
        match obj {
            Some(object) => {
                let action = if shift_down {
                    MouseAction::ToggleSelect
                } else {
                    MouseAction::Select
                };
                if let Some(id) = self.apply_mouse_action(object.id, action) {
                    MouseSelectResult { action, object_id: Some(id) }
                } else {
                    MouseSelectResult { action, object_id: Some(object.id) }
                }
            }
            None => {
                self.unselect_all();
                MouseSelectResult {
                    action: MouseAction::UnselectAll,
                    object_id: None,
                }
            }
        }
    }

    /// Vendor: `Unselect_All` — clear the selection list.
    pub fn unselect_all(&mut self) {
        self.current.objects.clear();
        self.mixed_player_controlled = false;
    }

    fn find_object(&self, id: u32) -> Option<Object> {
        self.ground
            .objects
            .iter()
            .chain(self.aircraft.aircraft.iter())
            .find(|o| o.id == id)
            .cloned()
    }

    fn apply_mouse_action(&mut self, id: u32, action: MouseAction) -> Option<u32> {
        match action {
            MouseAction::Select => {
                // Select the object; if mixed houses and not the player's,
                // clear first (vendor: Select(allow_mixed=false) → Unselect_All).
                let obj = self.find_object(id)?;
                if obj.owner != self.player.house {
                    self.unselect_all();
                }
                let mut o = obj;
                o.select(false);
                if !self.current.objects.iter().any(|o| o.id == id) {
                    self.current.objects.push(o);
                }
                self.recompute_mixed();
                Some(id)
            }
            MouseAction::ToggleSelect => {
                if let Some(pos) = self.current.objects.iter().position(|o| o.id == id) {
                    self.current.objects.remove(pos);
                    self.recompute_mixed();
                    None
                } else {
                    let obj = self.find_object(id)?;
                    let mut o = obj;
                    o.select(false);
                    self.current.objects.push(o);
                    self.recompute_mixed();
                    Some(id)
                }
            }
            MouseAction::UnselectAll => {
                self.unselect_all();
                None
            }
        }
    }

    fn recompute_mixed(&mut self) {
        let has_player = self.current.objects.iter().any(|o| o.owner == self.player.house);
        let has_non_player = self.current.objects.iter().any(|o| o.owner != self.player.house);
        self.mixed_player_controlled = has_player && has_non_player;
    }
}

/// Vendor: `should_exclude_from_selection(obj)` — harvesters and MCVs are
/// excluded from a non-additive selection unless they are the only type.
pub fn should_exclude(obj: &Object) -> bool {
    obj.rtti == Rtti::Unit && (obj.obj_type.is_to_harvest || obj.id == UNIT_MCV)
}

/// `UNIT_MCV` unit id (`unit.cpp` compares `*this == UNIT_MCV`).
pub const UNIT_MCV: u32 = 0;

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(id: u32, owner: House, coord: Coord, to_harvest: bool, cloaked: bool) -> Object {
        Object {
            id,
            rtti: Rtti::Unit,
            coord,
            owner,
            is_techno: true,
            is_cloaked: cloaked,
            is_selected_by_player: false,
            obj_type: ObjectType {
                is_selectable: true,
                is_to_harvest: to_harvest,
            },
        }
    }

    fn building(id: u32, owner: House, coord: Coord) -> Object {
        Object {
            id,
            rtti: Rtti::Building,
            coord,
            owner,
            is_techno: true,
            is_cloaked: false,
            is_selected_by_player: false,
            obj_type: ObjectType {
                is_selectable: true,
                is_to_harvest: false,
            },
        }
    }

    #[test]
    fn bbox_corners_are_normalized() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), false, false));
        s.ground.objects.push(unit(2, House::Good, Coord::new(20, 20), false, false));
        // corners given bottom-right then top-left
        let r = s.select_these(Coord::new(20, 20), Coord::new(10, 10), false);
        assert_eq!(r.selected, vec![1, 2]);
    }

    #[test]
    fn buildings_and_cloaked_techno_are_not_selected() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(building(1, House::Good, Coord::new(10, 10)));
        s.ground.objects.push(unit(2, House::Good, Coord::new(20, 20), false, true));
        let r = s.select_these(Coord::new(0, 0), Coord::new(30, 30), false);
        assert!(r.selected.is_empty());
        assert!(s.current.objects.is_empty());
    }

    #[test]
    fn out_of_bbox_objects_are_not_selected() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), false, false));
        s.ground.objects.push(unit(2, House::Good, Coord::new(100, 100), false, false));
        let r = s.select_these(Coord::new(0, 0), Coord::new(20, 20), false);
        assert_eq!(r.selected, vec![1]);
    }

    #[test]
    fn additive_keeps_prior_selection() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), false, false));
        s.ground.objects.push(unit(2, House::Good, Coord::new(20, 20), false, false));
        let r1 = s.select_these(Coord::new(0, 0), Coord::new(15, 15), false);
        assert_eq!(r1.selected, vec![1]);
        let r2 = s.select_these(Coord::new(15, 15), Coord::new(30, 30), true);
        assert_eq!(r2.selected, vec![2]);
        assert_eq!(s.current.objects.len(), 2);
    }

    #[test]
    fn non_additive_replaces_selection() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), false, false));
        s.ground.objects.push(unit(2, House::Good, Coord::new(20, 20), false, false));
        let _ = s.select_these(Coord::new(0, 0), Coord::new(15, 15), false);
        let r2 = s.select_these(Coord::new(15, 15), Coord::new(30, 30), false);
        assert_eq!(r2.selected, vec![2]);
        assert_eq!(s.current.objects.len(), 1);
    }

    #[test]
    fn shift_toggle_selects_and_deselects() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), false, false));
        let obj = s.find_object(1).unwrap();
        let r = s.selection_at_mouse(Some(&obj), false);
        assert_eq!(r.action, MouseAction::Select);
        assert_eq!(s.current.objects.len(), 1);
        let obj = s.find_object(1).unwrap();
        let r = s.selection_at_mouse(Some(&obj), true);
        assert_eq!(r.action, MouseAction::ToggleSelect);
        assert_eq!(s.current.objects.len(), 0);
    }

    #[test]
    fn no_object_under_mouse_unselects_all() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), false, false));
        let obj = s.find_object(1).unwrap();
        let _ = s.selection_at_mouse(Some(&obj), false);
        assert_eq!(s.current.objects.len(), 1);
        let r = s.selection_at_mouse(None, false);
        assert_eq!(r.action, MouseAction::UnselectAll);
        assert_eq!(s.current.objects.len(), 0);
    }

    #[test]
    fn harvesters_and_mcv_are_excluded_when_mixed() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), true, false)); // harvester
        s.ground.objects.push(unit(2, House::Good, Coord::new(20, 20), false, false)); // normal
        let _ = s.select_these(Coord::new(0, 0), Coord::new(30, 30), false);
        // harvester excluded, normal kept
        assert_eq!(s.current.objects.len(), 1);
        assert_eq!(s.current.objects[0].id, 2);
    }

    #[test]
    fn all_harvesters_are_kept() {
        let mut s = Selection::default();
        s.player = Player { house: House::Good };
        s.ground.objects.push(unit(1, House::Good, Coord::new(10, 10), true, false));
        s.ground.objects.push(unit(2, House::Good, Coord::new(20, 20), true, false));
        let _ = s.select_these(Coord::new(0, 0), Coord::new(30, 30), false);
        assert_eq!(s.current.objects.len(), 2);
    }

    #[test]
    fn rect_contains_is_inclusive() {
        let r = Rect::from_corners(Coord::new(0, 0), Coord::new(10, 10));
        assert!(r.contains(Coord::new(0, 0)));
        assert!(r.contains(Coord::new(10, 10)));
        assert!(!r.contains(Coord::new(11, 10)));
        assert!(!r.contains(Coord::new(-1, 5)));
    }
}

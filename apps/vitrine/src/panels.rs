//! The docked layout (024): ribbon, scene panel (left), properties (right), status bar.
use serde::{Deserialize, Serialize};

pub const LAYOUT_KEY: &str = "layout.v1";
/// Before 024: [Scene, Look] window visibility.
const OLD_PANELS_KEY: &str = "panels.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    View,
    Display,
    #[default]
    Lighting,
}

/// Which parts of the layout are expanded, and the ribbon's tab; saved between launches.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub ribbon: bool,
    pub left: bool,
    pub right: bool,
    pub tab: Tab,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            ribbon: true,
            left: true,
            right: true,
            tab: Tab::default(),
        }
    }
}

impl Layout {
    /// The saved layout, or the old Scene/Look window visibility for the side panels.
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let Some(st) = storage else {
            return Self::default();
        };
        eframe::get_value(st, LAYOUT_KEY).unwrap_or_else(|| {
            let [left, right] = eframe::get_value(st, OLD_PANELS_KEY).unwrap_or([true; 2]);
            Self {
                left,
                right,
                ..Self::default()
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Mem(HashMap<String, String>);
    impl eframe::Storage for Mem {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn layout_round_trips_and_falls_back_to_the_old_panels() {
        assert_eq!(Layout::load(None), Layout::default());
        let mut st = Mem::default();
        eframe::set_value(&mut st, OLD_PANELS_KEY, &[false, true]);
        let old = Layout::load(Some(&st));
        assert_eq!((old.left, old.right, old.ribbon), (false, true, true));
        let saved = Layout {
            ribbon: false,
            left: true,
            right: false,
            tab: Tab::View,
        };
        eframe::set_value(&mut st, LAYOUT_KEY, &saved);
        assert_eq!(Layout::load(Some(&st)), saved);
    }
}

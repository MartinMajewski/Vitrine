//! What the menu bar and the ribbon ask the app to do; handled in one place (`App::apply`).
use crate::navigation::Mode;
use glam::Vec3;
use std::path::PathBuf;
use vitrine_render::{Display, Preset};

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Settings,
    Open,
    OpenRecent(PathBuf),
    ClearRecent,
    Save,
    SaveAs,
    Mode(Mode),
    FrameModel,
    HomeView,
    /// Look from this side (view cube direction).
    StandardView(Vec3),
    Display(Display),
    HideBackEdges,
    ToggleGrid,
    Lighting(Preset),
    ToggleShadows,
    ToggleAo,
    ToggleSky,
    ScenePanel,
    PropertiesPanel,
    /// Return the right Properties panel from Camera settings to the active ribbon tab (031).
    FocusTabProperties,
    /// Show or hide the Meshy library overlay (029).
    MeshyPanel,
    ToggleRibbon,
    Statistics,
    Shortcuts,
}

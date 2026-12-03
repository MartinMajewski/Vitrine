//! Runs format plug-ins (WASM components implementing `wit/format.wit`) in a sandbox:
//! no filesystem, network, environment or arguments; capped memory and run time.
//! The only file access is `read-related-file`: single files inside the opened file's folder.

use std::collections::HashSet;
use std::io::Read;
use std::path::{Component as PathPart, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use vitrine_scene as scene;
use wasmtime::component::{Component, Linker, ResourceTable};
use wasmtime::{Config, Engine, Store, StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

mod bindings {
    wasmtime::component::bindgen!({ path: "../../wit", world: "format-plugin" });
}
use bindings::vitrine::format::types as wit;
pub use wit::PluginInfo;

mod builtins {
    include!(concat!(env!("OUT_DIR"), "/builtins.rs"));
}

const MEMORY_LIMIT: usize = 2 << 30;
const EPOCH_TICK: Duration = Duration::from_millis(100);
/// 60 s at one tick per 100 ms.
const TIME_LIMIT_TICKS: u64 = 600;
const RELATED_FILE_LIMIT: u64 = 512 << 20;

struct State {
    wasi: WasiCtx,
    table: ResourceTable,
    limits: StoreLimits,
    /// Folder of the file being imported; None for export.
    base_dir: Option<PathBuf>,
    /// What `mesh-precision` answers (028).
    precision: Precision,
    /// What the plug-in reported with `report-warning` during this call.
    warnings: Vec<String>,
}

impl bindings::FormatPluginImports for State {
    fn read_related_file(&mut self, name: String) -> Option<Vec<u8>> {
        read_related(self.base_dir.as_deref()?, &name)
    }

    fn mesh_precision(&mut self) -> (f32, f32) {
        let p = self.precision.clamped();
        (p.max_deviation_mm, p.max_angle_deg)
    }

    /// Trust boundary: an untrusted plug-in may not flood the app with messages.
    fn report_warning(&mut self, message: String) {
        if self.warnings.len() < 20 {
            self.warnings.push(message.chars().take(200).collect());
        }
    }
}

/// How closely formats that triangulate exact geometry (STEP) follow it (028).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Precision {
    /// Largest distance between the mesh and the exact surface, in millimetres.
    pub max_deviation_mm: f32,
    /// Largest angle between neighbouring segments or surface normals, in degrees.
    pub max_angle_deg: f32,
}

impl Precision {
    pub const COARSE: Self = Self {
        max_deviation_mm: 0.1,
        max_angle_deg: 30.0,
    };
    pub const NORMAL: Self = Self {
        max_deviation_mm: 0.05,
        max_angle_deg: 15.0,
    };
    pub const FINE: Self = Self {
        max_deviation_mm: 0.01,
        max_angle_deg: 5.0,
    };

    /// Within 0.001–10 mm and 1–45°; NaN becomes Normal's value.
    pub fn clamped(self) -> Self {
        let clamp = |v: f32, lo: f32, hi: f32, default: f32| {
            if v.is_nan() { default } else { v.clamp(lo, hi) }
        };
        Self {
            max_deviation_mm: clamp(
                self.max_deviation_mm,
                0.001,
                10.0,
                Self::NORMAL.max_deviation_mm,
            ),
            max_angle_deg: clamp(self.max_angle_deg, 1.0, 45.0, Self::NORMAL.max_angle_deg),
        }
    }
}

impl Default for Precision {
    fn default() -> Self {
        Self::NORMAL
    }
}

impl wit::Host for State {}

/// Trust boundary: `name` comes from an untrusted plug-in (and an untrusted file).
/// Only plain relative names that stay inside `base` after resolving symlinks are served.
fn read_related(base: &Path, name: &str) -> Option<Vec<u8>> {
    let rel = Path::new(name);
    if name.is_empty()
        || !rel
            .components()
            .all(|c| matches!(c, PathPart::Normal(_) | PathPart::CurDir))
    {
        return None;
    }
    let base = base.canonicalize().ok()?;
    let path = base.join(rel).canonicalize().ok()?;
    if !path.starts_with(&base) || !path.is_file() {
        return None;
    }
    // shortcut: a symlink swapped in between canonicalize and open is followed; use openat with O_NOFOLLOW if plug-ins ever run on shared folders.
    let mut data = Vec::new();
    std::fs::File::open(&path)
        .ok()?
        .take(RELATED_FILE_LIMIT + 1)
        .read_to_end(&mut data)
        .ok()?;
    (data.len() as u64 <= RELATED_FILE_LIMIT).then_some(data)
}

impl WasiView for State {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

#[derive(Clone)]
pub struct Plugin {
    pub info: PluginInfo,
    /// Compiled into the app (false: imported by the user).
    pub builtin: bool,
    component: Component,
}

/// Cheap to clone; share it with loader threads.
#[derive(Clone)]
pub struct PluginHost {
    engine: Engine,
    linker: Arc<Linker<State>>,
    plugins: Arc<Vec<Plugin>>,
    /// Ids of plug-ins switched off in Settings.
    disabled: Arc<HashSet<String>>,
}

impl PluginHost {
    /// Compiles the built-in plug-ins.
    pub fn with_builtins() -> Result<Self, String> {
        let mut config = Config::new();
        config.epoch_interruption(true);
        let engine = Engine::new(&config).map_err(err)?;
        let ticker = engine.weak();
        std::thread::spawn(move || {
            while let Some(engine) = ticker.upgrade() {
                engine.increment_epoch();
                drop(engine);
                std::thread::sleep(EPOCH_TICK);
            }
        });
        let mut linker = Linker::new(&engine);
        wasmtime_wasi::p2::add_to_linker_sync(&mut linker).map_err(err)?;
        bindings::FormatPlugin::add_to_linker::<_, wasmtime::component::HasSelf<_>>(
            &mut linker,
            |s| s,
        )
        .map_err(err)?;
        let mut host = Self {
            engine,
            linker: Arc::new(linker),
            plugins: Arc::default(),
            disabled: Arc::default(),
        };
        let plugins = builtins::BUILTINS
            .iter()
            .map(|bytes| host.load(bytes))
            .collect::<Result<_, _>>()?;
        host.plugins = Arc::new(plugins);
        Ok(host)
    }

    fn load(&self, wasm: &[u8]) -> Result<Plugin, String> {
        let component = Component::new(&self.engine, wasm).map_err(err)?;
        let (mut store, plugin) = self.instantiate(&component, None, Precision::NORMAL)?;
        let info = plugin.call_info(&mut store).map_err(err)?;
        Ok(Plugin {
            info,
            builtin: true,
            component,
        })
    }

    fn instantiate(
        &self,
        component: &Component,
        base_dir: Option<&Path>,
        precision: Precision,
    ) -> Result<(Store<State>, bindings::FormatPlugin), String> {
        // Default WasiCtx: no preopened directories, no env, no args, no network.
        let state = State {
            wasi: WasiCtx::builder().build(),
            table: ResourceTable::new(),
            limits: StoreLimitsBuilder::new().memory_size(MEMORY_LIMIT).build(),
            base_dir: base_dir.map(Path::to_path_buf),
            precision,
            warnings: Vec::new(),
        };
        let mut store = Store::new(&self.engine, state);
        store.limiter(|s| &mut s.limits);
        store.set_epoch_deadline(TIME_LIMIT_TICKS);
        let plugin = bindings::FormatPlugin::instantiate(&mut store, component, &self.linker)
            .map_err(err)?;
        Ok((store, plugin))
    }

    pub fn plugins(&self) -> &[Plugin] {
        &self.plugins
    }

    /// Compiles a plug-in the user picked and adds it. Refuses one whose id is already installed.
    pub fn add(&mut self, wasm: &[u8]) -> Result<PluginInfo, String> {
        let mut plugin = self
            .load(wasm)
            .map_err(|e| format!("Not a Vitrine format plug-in: {e}"))?;
        if let Some(existing) = self.plugins.iter().find(|p| p.info.id == plugin.info.id) {
            return Err(format!(
                "{} ({}) is already installed",
                existing.info.name, existing.info.id
            ));
        }
        plugin.builtin = false;
        let info = plugin.info.clone();
        Arc::make_mut(&mut self.plugins).push(plugin);
        Ok(info)
    }

    /// Adds every `.wasm` in `dir`; returns the files that could not be added and why.
    pub fn load_dir(&mut self, dir: &Path) -> Vec<(PathBuf, String)> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "wasm"))
            .collect();
        paths.sort();
        paths
            .into_iter()
            .filter_map(|path| {
                let result = std::fs::read(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|bytes| self.add(&bytes));
                result.err().map(|e| (path, e))
            })
            .collect()
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        !self.disabled.contains(id)
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) {
        let disabled = Arc::make_mut(&mut self.disabled);
        if enabled {
            disabled.remove(id);
        } else {
            disabled.insert(id.to_owned());
        }
    }

    fn for_extension(&self, ext: &str, export: bool) -> Option<&Plugin> {
        let ext = ext.to_ascii_lowercase();
        self.plugins
            .iter()
            .filter(|p| self.is_enabled(&p.info.id))
            .find(|p| {
                (if export {
                    p.info.can_export
                } else {
                    p.info.can_import
                }) && p.info.extensions.contains(&ext)
            })
    }

    /// Why no plug-in opens `.ext`: one that claims it is turned off (030), or none claims it.
    fn no_importer(&self, ext: &str) -> String {
        let lower = ext.to_ascii_lowercase();
        self.plugins
            .iter()
            .find(|p| p.info.can_import && p.info.extensions.contains(&lower))
            .map_or_else(
                || format!("No plug-in opens .{ext} files"),
                |p| {
                    format!(
                        "The {} plug-in is turned off — turn it on in Settings › Plug-ins",
                        p.info.name
                    )
                },
            )
    }

    /// Imports a file's bytes with the plug-in that claims its extension. The result is validated.
    /// `base_dir` is the file's folder; the plug-in may read files inside it (MTL, textures, buffers).
    pub fn import(
        &self,
        bytes: &[u8],
        file_name: &str,
        base_dir: Option<&Path>,
    ) -> Result<scene::Scene, String> {
        self.import_with(bytes, file_name, base_dir, Precision::NORMAL)
            .map(|(scene, _)| scene)
    }

    /// As `import`, meshing exact geometry (STEP) to `precision`; also returns the plug-in's warnings.
    pub fn import_with(
        &self,
        bytes: &[u8],
        file_name: &str,
        base_dir: Option<&Path>,
        precision: Precision,
    ) -> Result<(scene::Scene, Vec<String>), String> {
        let ext = file_name
            .rsplit_once('.')
            .map(|(_, e)| e)
            .unwrap_or_default();
        let plugin = self
            .for_extension(ext, false)
            .ok_or_else(|| self.no_importer(ext))?;
        let (mut store, instance) = self.instantiate(&plugin.component, base_dir, precision)?;
        let scene = instance
            .call_import_scene(&mut store, bytes, file_name)
            .map_err(|e| failure(&plugin.info.name, &e))??;
        let scene = from_wit(scene)?;
        scene.validate()?;
        Ok((scene, std::mem::take(&mut store.data_mut().warnings)))
    }

    /// Exports with the plug-in that claims `file_name`'s extension. Related file names are checked.
    pub fn export(&self, scene: &scene::Scene, file_name: &str) -> Result<Exported, String> {
        let ext = file_name
            .rsplit_once('.')
            .map(|(_, e)| e)
            .unwrap_or_default();
        let plugin = self
            .for_extension(ext, true)
            .ok_or_else(|| format!("No plug-in saves .{ext} files"))?;
        let (mut store, instance) = self.instantiate(&plugin.component, None, Precision::NORMAL)?;
        let out = instance
            .call_export_scene(&mut store, &to_wit(scene), file_name)
            .map_err(|e| failure(&plugin.info.name, &e))??;
        // macOS file names are case-insensitive.
        let mut seen = HashSet::from([file_name.to_lowercase()]);
        for f in &out.related {
            if !safe_related_name(&f.name) || !seen.insert(f.name.to_lowercase()) {
                return Err(format!(
                    "{} plug-in may not write \"{}\"",
                    plugin.info.name, f.name
                ));
            }
        }
        Ok(Exported {
            data: out.data,
            related: out.related.into_iter().map(|f| (f.name, f.data)).collect(),
        })
    }
}

/// What an export writes: the chosen file, and plain-named files beside it (an OBJ's MTL and textures).
pub struct Exported {
    pub data: Vec<u8>,
    pub related: Vec<(String, Vec<u8>)>,
}

/// Trust boundary: a plug-in may only name a plain, visible file in the export's folder.
fn safe_related_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', ':', '\0'])
}

/// Says in plain words why a plug-in call stopped: its time limit, or a crash or lack of memory.
fn failure(plugin: &str, e: &wasmtime::Error) -> String {
    match e.downcast_ref::<wasmtime::Trap>() {
        Some(wasmtime::Trap::Interrupt) => format!(
            "{plugin} plug-in took longer than {} s and was stopped (the file may be too large)",
            TIME_LIMIT_TICKS * EPOCH_TICK.as_millis() as u64 / 1000
        ),
        Some(wasmtime::Trap::UnreachableCodeReached) => {
            format!("{plugin} plug-in stopped: it ran out of memory or hit a problem in the file")
        }
        _ => format!("{plugin} plug-in failed: {}", err(e)),
    }
}

fn err(e: impl std::fmt::Display) -> String {
    format!("{e:#}")
}

fn from_wit(s: wit::Scene) -> Result<scene::Scene, String> {
    let nodes = s
        .nodes
        .into_iter()
        .map(|n| {
            let m: [f32; 16] = n
                .transform
                .as_slice()
                .try_into()
                .map_err(|_| format!("node '{}': transform needs 16 numbers", n.name))?;
            Ok(scene::Node {
                name: n.name,
                transform: glam::Mat4::from_cols_array(&m),
                meshes: n.meshes,
                children: n.children,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(scene::Scene {
        name: s.name,
        unit_meters: s.unit_meters,
        roots: s.roots,
        nodes,
        meshes: s
            .meshes
            .into_iter()
            .map(|m| scene::Mesh {
                name: m.name,
                positions: m.positions,
                normals: m.normals,
                colors: m.colors,
                uvs: m.uvs,
                indices: m.indices,
                material: m.material,
            })
            .collect(),
        materials: s
            .materials
            .into_iter()
            .map(|m| scene::Material {
                name: m.name,
                base_color: m.base_color.into(),
                base_color_texture: m.base_color_texture,
                metallic: m.metallic,
                roughness: m.roughness,
                metallic_roughness_texture: m.metallic_roughness_texture,
                normal_texture: m.normal_texture,
                occlusion_texture: m.occlusion_texture,
                emissive: m.emissive.into(),
                emissive_texture: m.emissive_texture,
                alpha_mode: match m.alpha_mode {
                    wit::AlphaMode::Opaque => scene::AlphaMode::Opaque,
                    wit::AlphaMode::Mask => scene::AlphaMode::Mask,
                    wit::AlphaMode::Blend => scene::AlphaMode::Blend,
                },
                alpha_cutoff: m.alpha_cutoff,
                double_sided: m.double_sided,
            })
            .collect(),
        textures: s
            .textures
            .into_iter()
            .map(|t| scene::Texture {
                name: t.name,
                mime_type: t.mime_type,
                data: t.data,
            })
            .collect(),
    })
}

fn to_wit(s: &scene::Scene) -> wit::Scene {
    wit::Scene {
        name: s.name.clone(),
        unit_meters: s.unit_meters,
        roots: s.roots.clone(),
        nodes: s
            .nodes
            .iter()
            .map(|n| wit::Node {
                name: n.name.clone(),
                transform: n.transform.to_cols_array().to_vec(),
                meshes: n.meshes.clone(),
                children: n.children.clone(),
            })
            .collect(),
        meshes: s
            .meshes
            .iter()
            .map(|m| wit::Mesh {
                name: m.name.clone(),
                positions: m.positions.clone(),
                normals: m.normals.clone(),
                colors: m.colors.clone(),
                uvs: m.uvs.clone(),
                indices: m.indices.clone(),
                material: m.material,
            })
            .collect(),
        materials: s
            .materials
            .iter()
            .map(|m| wit::Material {
                name: m.name.clone(),
                base_color: m.base_color.into(),
                base_color_texture: m.base_color_texture,
                metallic: m.metallic,
                roughness: m.roughness,
                metallic_roughness_texture: m.metallic_roughness_texture,
                normal_texture: m.normal_texture,
                occlusion_texture: m.occlusion_texture,
                emissive: m.emissive.into(),
                emissive_texture: m.emissive_texture,
                alpha_mode: match m.alpha_mode {
                    scene::AlphaMode::Opaque => wit::AlphaMode::Opaque,
                    scene::AlphaMode::Mask => wit::AlphaMode::Mask,
                    scene::AlphaMode::Blend => wit::AlphaMode::Blend,
                },
                alpha_cutoff: m.alpha_cutoff,
                double_sided: m.double_sided,
            })
            .collect(),
        textures: s
            .textures
            .iter()
            .map(|t| wit::Texture {
                name: t.name.clone(),
                mime_type: t.mime_type.clone(),
                data: t.data.clone(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{PluginHost, builtins, read_related, safe_related_name};

    #[test]
    fn related_export_names_are_plain_files() {
        for ok in ["kart.mtl", "kart texture.png", "a.b.jpg"] {
            assert!(safe_related_name(ok), "{ok}");
        }
        for bad in [
            "",
            ".hidden",
            "..",
            "../x.png",
            "tex/a.png",
            "/etc/x",
            "a\\b",
            "a:b",
            "a\0b",
        ] {
            assert!(!safe_related_name(bad), "{bad}");
        }
    }

    #[test]
    fn disabled_plugins_are_not_used_and_duplicates_are_refused() {
        let mut host = PluginHost::with_builtins().unwrap();
        let cube = b"solid c\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid c\n";
        let scene = host.import(cube, "c.stl", None).unwrap();
        host.set_enabled("net.martinmajewski.vitrine.stl", false);
        assert_eq!(
            host.import(cube, "c.stl", None).unwrap_err(),
            "The STL plug-in is turned off — turn it on in Settings › Plug-ins"
        );
        assert_eq!(
            host.export(&scene, "c.stl").err().unwrap(),
            "No plug-in saves .stl files"
        );
        host.set_enabled("net.martinmajewski.vitrine.stl", true);
        assert!(host.import(cube, "c.stl", None).is_ok());

        let installed = host.plugins().len();
        for wasm in builtins::BUILTINS {
            assert!(host.add(wasm).unwrap_err().contains("already installed"));
        }
        assert!(
            host.add(b"\0asm garbage")
                .unwrap_err()
                .starts_with("Not a Vitrine format plug-in")
        );
        assert_eq!(host.plugins().len(), installed, "nothing was added");
    }

    #[test]
    fn related_files_stay_inside_the_folder() {
        let root = std::env::temp_dir().join(format!("vitrine-related-{}", std::process::id()));
        let base = root.join("model");
        std::fs::create_dir_all(base.join("tex")).unwrap();
        std::fs::write(base.join("tex/a.png"), b"png").unwrap();
        std::fs::write(root.join("secret.txt"), b"secret").unwrap();
        let _ = std::fs::remove_file(base.join("escape"));
        std::os::unix::fs::symlink(root.join("secret.txt"), base.join("escape")).unwrap();

        assert_eq!(
            read_related(&base, "tex/a.png").as_deref(),
            Some(&b"png"[..])
        );
        assert_eq!(
            read_related(&base, "./tex/a.png").as_deref(),
            Some(&b"png"[..])
        );
        for bad in [
            "../secret.txt",
            "tex/../../secret.txt",
            "/etc/hosts",
            "escape",
            "",
            "tex",
            "missing.png",
        ] {
            assert_eq!(read_related(&base, bad), None, "{bad}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}

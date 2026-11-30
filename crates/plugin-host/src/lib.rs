//! Runs format plug-ins (WASM components implementing `wit/format.wit`) in a sandbox:
//! no filesystem, network, environment or arguments; capped memory and run time.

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

struct State {
    wasi: WasiCtx,
    table: ResourceTable,
    limits: StoreLimits,
}

impl WasiView for State {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

pub struct Plugin {
    pub info: PluginInfo,
    component: Component,
}

/// Cheap to clone; share it with loader threads.
#[derive(Clone)]
pub struct PluginHost {
    engine: Engine,
    linker: Arc<Linker<State>>,
    plugins: Arc<Vec<Plugin>>,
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
        let mut host = Self {
            engine,
            linker: Arc::new(linker),
            plugins: Arc::default(),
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
        let (mut store, plugin) = self.instantiate(&component)?;
        let info = plugin.call_info(&mut store).map_err(err)?;
        Ok(Plugin { info, component })
    }

    fn instantiate(
        &self,
        component: &Component,
    ) -> Result<(Store<State>, bindings::FormatPlugin), String> {
        // Default WasiCtx: no preopened directories, no env, no args, no network.
        let state = State {
            wasi: WasiCtx::builder().build(),
            table: ResourceTable::new(),
            limits: StoreLimitsBuilder::new().memory_size(MEMORY_LIMIT).build(),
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

    fn for_extension(&self, ext: &str, export: bool) -> Option<&Plugin> {
        let ext = ext.to_ascii_lowercase();
        self.plugins.iter().find(|p| {
            (if export {
                p.info.can_export
            } else {
                p.info.can_import
            }) && p.info.extensions.contains(&ext)
        })
    }

    /// Imports a file's bytes with the plug-in that claims its extension. The result is validated.
    pub fn import(&self, bytes: &[u8], file_name: &str) -> Result<scene::Scene, String> {
        let ext = file_name
            .rsplit_once('.')
            .map(|(_, e)| e)
            .unwrap_or_default();
        let plugin = self
            .for_extension(ext, false)
            .ok_or_else(|| format!("No plug-in opens .{ext} files"))?;
        let (mut store, instance) = self.instantiate(&plugin.component)?;
        let scene = instance
            .call_import_scene(&mut store, bytes, file_name)
            .map_err(|e| format!("{} plug-in failed: {}", plugin.info.name, err(e)))??;
        let scene = from_wit(scene)?;
        scene.validate()?;
        Ok(scene)
    }

    pub fn export(&self, scene: &scene::Scene, extension: &str) -> Result<Vec<u8>, String> {
        let plugin = self
            .for_extension(extension, true)
            .ok_or_else(|| format!("No plug-in saves .{extension} files"))?;
        let (mut store, instance) = self.instantiate(&plugin.component)?;
        instance
            .call_export_scene(&mut store, &to_wit(scene), extension)
            .map_err(|e| format!("{} plug-in failed: {}", plugin.info.name, err(e)))?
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

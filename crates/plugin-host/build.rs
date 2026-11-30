//! Compiles the built-in format plug-ins (`plugins/`, its own workspace) for wasm32-wasip2
//! and generates `builtins.rs`, which embeds them.

use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let plugins = root.join("plugins");
    println!("cargo:rerun-if-changed={}", plugins.display());
    println!("cargo:rerun-if-changed={}", root.join("wit").display());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target_dir = out.join("plugins-target");

    let mut cmd = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.current_dir(&plugins)
        .args([
            "build",
            "--release",
            "--target",
            "wasm32-wasip2",
            "--target-dir",
        ])
        .arg(&target_dir);
    // The outer build's settings are for the host, not for wasm.
    for (key, _) in env::vars() {
        if key.starts_with("CARGO_") && key != "CARGO_HOME"
            || matches!(
                key.as_str(),
                "RUSTFLAGS"
                    | "RUSTC_WRAPPER"
                    | "RUSTC_WORKSPACE_WRAPPER"
                    | "CLIPPY_ARGS"
                    | "CLIPPY_CONF_DIR"
            )
        {
            cmd.env_remove(key);
        }
    }
    let status = cmd.status().expect("run cargo for plug-ins");
    assert!(
        status.success(),
        "building plugins/ for wasm32-wasip2 failed (rustup target add wasm32-wasip2)"
    );

    let release = target_dir.join("wasm32-wasip2/release");
    let mut entries: Vec<_> = fs::read_dir(&release)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "wasm"))
        .collect();
    entries.sort();
    let items: String = entries
        .iter()
        .map(|p| format!("    include_bytes!({:?}),\n", p.display().to_string()))
        .collect();
    fs::write(
        out.join("builtins.rs"),
        format!("pub const BUILTINS: &[&[u8]] = &[\n{items}];\n"),
    )
    .unwrap();
}

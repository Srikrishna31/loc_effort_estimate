//! Compiles `frontend/elm/src/Main.elm` into the checked-in
//! `templates/shared/app.js`, same packaging role as the other
//! `templates/shared/*.js` files (see ELM_FRONTEND_IMPLEMENTATION_PLAN.md
//! Phase 0).
//!
//! Only runs for `cargo build --features dashboard` -- app.js is
//! dashboard-only, so a plain `cargo build` stays free of any Elm
//! requirement. Once the `dashboard` feature IS enabled, the pinned `elm`
//! compiler is a hard requirement: this panics (failing the build) if it
//! can't be found, rather than silently reusing a stale committed app.js.
//!
//! Only reruns when `frontend/elm/elm.json` or a `.elm` source file
//! changes, not on every build.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if env::var_os("CARGO_FEATURE_DASHBOARD").is_none() {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let elm_dir = manifest_dir.join("frontend/elm");
    let elm_json = elm_dir.join("elm.json");
    let elm_src_dir = elm_dir.join("src");
    let out_app_js = manifest_dir.join("templates/shared/app.js");

    println!("cargo:rerun-if-changed={}", elm_json.display());
    for file in elm_files(&elm_src_dir) {
        println!("cargo:rerun-if-changed={}", file.display());
    }

    let elm_bin = find_elm(&manifest_dir).unwrap_or_else(|| {
        panic!(
            "elm compiler not found, but the `dashboard` feature requires it to build \
             templates/shared/app.js from frontend/elm/src/.\n\
             Run `scripts/install-elm-toolchain.sh`, then either add its bin dir to PATH \
             or rely on the `.elm-toolchain/bin/elm` fallback this build script checks first.\n\
             See ELM_FRONTEND_IMPLEMENTATION_PLAN.md Phase 0."
        )
    });

    println!(
        "cargo:warning=Compiling frontend/elm/src/Main.elm -> templates/shared/app.js via {}",
        elm_bin.display()
    );

    let status = Command::new(&elm_bin)
        .current_dir(&elm_dir)
        .arg("make")
        .arg("src/Main.elm")
        .arg("--optimize")
        .arg(format!("--output={}", out_app_js.display()))
        .status()
        .unwrap_or_else(|e| panic!("failed to run {}: {e}", elm_bin.display()));

    if !status.success() {
        panic!(
            "`elm make` failed ({status}) compiling frontend/elm/src/Main.elm -- \
             see the elm compiler output above."
        );
    }
}

/// Prefers the pinned `.elm-toolchain/bin/elm` (installed by
/// `scripts/install-elm-toolchain.sh`) over a system/PATH `elm`, matching
/// the reproducibility rationale in ELM_FRONTEND_PLAN.md: don't assume
/// whatever `elm` happens to be on a machine's PATH is the right version.
fn find_elm(manifest_dir: &Path) -> Option<PathBuf> {
    let pinned = manifest_dir.join(".elm-toolchain/bin/elm");
    if pinned.is_file() {
        return Some(pinned);
    }
    which_on_path("elm")
}

fn which_on_path(bin: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    env::split_paths(&path_var).find_map(|dir| {
        let candidate = dir.join(bin);
        candidate.is_file().then_some(candidate)
    })
}

fn elm_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(elm_files(&path));
        } else if path.extension().is_some_and(|e| e == "elm") {
            out.push(path);
        }
    }
    out
}

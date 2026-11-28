//! Compiles `frontend/elm/src/Main.elm` into the checked-in
//! `templates/shared/app.js`, same packaging role as the other
//! `templates/shared/*.js` files (see ELM_FRONTEND_IMPLEMENTATION_PLAN.md
//! Phase 0). Phase 6 added a second, independent bundle:
//! `frontend/elm/src/DashboardMain.elm` -> `templates/shared/dashboard_app.js`,
//! the dashboard board page's own separate Elm program (`DashboardMain.elm`'s
//! own module doc comment) -- same compiler, same `elm.json`/source tree,
//! just a different entry module and output file, so both go through the
//! same `compile_elm` call below. The modern report UI (MODERN_HTML_UI_PLAN.md)
//! adds a third: `frontend/elm/src/ReportApp.elm` ->
//! `templates/shared/report_app.js`, the default `--html-ui modern` program.
//!
//! Only compiles Elm for `cargo build --features dashboard`. A plain
//! `cargo build` uses the committed report bundles and stays free of any Elm
//! requirement. Once the `dashboard` feature IS enabled, the pinned `elm`
//! compiler is a hard requirement: this panics (failing the build) if it
//! can't be found, rather than silently reusing stale committed output.
//!
//! Only reruns when `frontend/elm/elm.json` or a `.elm` source file
//! changes, not on every build -- all three bundles share the same source
//! tree, so one `rerun-if-changed` sweep covers both; there's no way for
//! only one entry module's own dependency closure to have changed without
//! "some `.elm` file under `frontend/elm/src/` changed" also being true.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=migrations");

    if env::var_os("CARGO_FEATURE_DASHBOARD").is_none() {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let elm_dir = manifest_dir.join("frontend/elm");
    let elm_json = elm_dir.join("elm.json");
    let elm_src_dir = elm_dir.join("src");

    println!("cargo:rerun-if-changed={}", elm_json.display());
    for file in elm_files(&elm_src_dir) {
        println!("cargo:rerun-if-changed={}", file.display());
    }

    let elm_bin = find_elm(&manifest_dir).unwrap_or_else(|| {
        panic!(
            "elm compiler not found, but the `dashboard` feature requires it to build \
             templates/shared/app.js, templates/shared/report_app.js and \
             templates/shared/dashboard_app.js from \
             frontend/elm/src/.\n\
             Run `scripts/install-elm-toolchain.sh`, then either add its bin dir to PATH \
             or rely on the `.elm-toolchain/bin/elm` fallback this build script checks first.\n\
             See ELM_FRONTEND_IMPLEMENTATION_PLAN.md Phase 0."
        )
    });

    compile_elm(
        &elm_bin,
        &elm_dir,
        "src/Main.elm",
        &manifest_dir.join("templates/shared/app.js"),
    );
    compile_elm(
        &elm_bin,
        &elm_dir,
        "src/ReportApp.elm",
        &manifest_dir.join("templates/shared/report_app.js"),
    );
    compile_elm(
        &elm_bin,
        &elm_dir,
        "src/DashboardMain.elm",
        &manifest_dir.join("templates/shared/dashboard_app.js"),
    );
}

/// Runs `elm make <entry> --optimize --output=<out>` from `elm_dir`,
/// panicking (failing the build) on a non-zero exit -- shared by all of
/// this build script's bundles (see module doc comment) rather than
/// duplicated per-entry-module.
fn compile_elm(elm_bin: &Path, elm_dir: &Path, entry: &str, out: &Path) {
    println!(
        "cargo:warning=Compiling frontend/elm/{entry} -> {} via {}",
        out.display(),
        elm_bin.display()
    );

    let status = Command::new(elm_bin)
        .current_dir(elm_dir)
        .arg("make")
        .arg(entry)
        .arg("--optimize")
        .arg(format!("--output={}", out.display()))
        .status()
        .unwrap_or_else(|e| panic!("failed to run {}: {e}", elm_bin.display()));

    if !status.success() {
        panic!("`elm make` failed ({status}) compiling frontend/elm/{entry} -- see the elm compiler output above.");
    }
}

/// Prefers the pinned `.elm-toolchain/bin/elm` (installed by
/// `scripts/install-elm-toolchain.sh`) over a system/PATH `elm`, matching
/// the reproducibility rationale in ELM_FRONTEND_PLAN.md: don't assume
/// whatever `elm` happens to be on a machine's PATH is the right version.
fn find_elm(manifest_dir: &Path) -> Option<PathBuf> {
    let executable = format!("elm{}", env::consts::EXE_SUFFIX);
    let pinned = manifest_dir.join(".elm-toolchain/bin").join(&executable);
    if pinned.is_file() {
        return Some(pinned);
    }
    which_on_path(&executable)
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

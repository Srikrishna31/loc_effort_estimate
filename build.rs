//! Compile the standalone report bundles into Cargo's `OUT_DIR` on every
//! build that runs this script. With the `dashboard` feature, also compile
//! the dashboard bundle. Rust embeds the generated JavaScript in the binary.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=migrations");

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let elm_dir = manifest_dir.join("frontend/elm");
    println!("cargo:rerun-if-changed=frontend/elm/elm.json");
    println!("cargo:rerun-if-changed=frontend/elm/src");
    println!("cargo:rerun-if-env-changed=PATH");
    println!("cargo:rerun-if-env-changed=ELM_HOME");

    let elm_bin = find_elm(&manifest_dir).unwrap_or_else(|| {
        panic!(
            "Elm 0.19.1 is required to build the embedded HTML reports, but `elm` was not found.\n\
             Run `bash scripts/install-elm-toolchain.sh` on Linux/macOS, or install \
             Elm 0.19.1 for Windows and add it to PATH. See the README's Elm frontend section."
        )
    });

    compile_elm(&elm_bin, &elm_dir, "src/Main.elm", &out_dir.join("app.js"));
    compile_elm(
        &elm_bin,
        &elm_dir,
        "src/ReportApp.elm",
        &out_dir.join("report_app.js"),
    );
    if env::var_os("CARGO_FEATURE_DASHBOARD").is_some() {
        compile_elm(
            &elm_bin,
            &elm_dir,
            "src/DashboardMain.elm",
            &out_dir.join("dashboard_app.js"),
        );
    }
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
        panic!(
            "`elm make` failed ({status}) compiling frontend/elm/{entry} -- see the elm compiler output above."
        );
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

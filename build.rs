//! Generate the icon catalog from the synchronized local assets.

use std::{collections::BTreeMap, env, fmt::Write, fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("assets/hugeicons");

    println!("cargo:icons-dir={}", dir.display());

    for path in [
        "build.rs",
        "assets/index.txt",
        "assets/index-aliases.txt",
        "assets/hugeicons",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }

    let files: BTreeMap<&str, &str> = include_str!("assets/index.txt")
        .lines()
        .map(|line| {
            let (id, path) = line.split_once('=').expect("Run scripts/sync.py");

            (path, id)
        })
        .collect();

    let aliases: Vec<_> = include_str!("assets/index-aliases.txt")
        .lines()
        .map(|line| line.split_once('=').expect("Run scripts/sync.py"))
        .collect();

    assert!(!files.is_empty(), "The icon catalog must not be empty");

    let mut out = String::new();

    // Generate the icon name enum.
    out.push_str(
        r#"/// A typed icon identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(any(feature = "gpui", feature = "gpui-fast"), derive(gpui::IntoElement))]
pub enum IconName {
"#,
    );

    for (path, id) in &files {
        writeln!(out, "    /// `{path}`").unwrap();
        writeln!(out, "    {id},").unwrap();
    }

    out.push_str("}\n\n");

    // Generate the complete catalog.
    out.push_str(
        r#"impl IconName {
    /// Every icon once, sorted by its asset path.
    pub const ALL: &'static [Self] = &[
"#,
    );

    for id in files.values() {
        writeln!(out, "        Self::{id},").unwrap();
    }

    out.push_str("    ];\n\n");

    // Generate the asset path mapping.
    out.push_str(
        r#"    /// Return the SVG asset path.
    pub fn path(self) -> &'static str {
        match self {
"#,
    );

    for (path, id) in &files {
        writeln!(out, "            Self::{id} => {path:?},").unwrap();
    }

    out.push_str("        }\n    }\n}\n\n");

    // Generate alternative icon names.
    if !aliases.is_empty() {
        out.push_str(
            "#[allow(non_upper_case_globals)]\n\
             impl IconName {\n",
        );

        for (alias, target) in &aliases {
            writeln!(out, "    /// An alternative name for `{target}`.").unwrap();

            writeln!(out, "    pub const {alias}: Self = Self::{target};").unwrap();
        }

        out.push_str("}\n\n");
    }

    // Generate individually embedded SVG assets.
    if env::var_os("CARGO_FEATURE_BUNDLED").is_some() {
        out.push_str(
            r#"/// Embedded SVG assets containing their paths and bytes.
#[doc(hidden)]
#[allow(non_upper_case_globals)]
pub mod embedded {
"#,
        );

        for (path, id) in &files {
            let src = format!("/assets/{path}");

            writeln!(
                out,
                r#"    pub const {id}: (&str, &[u8]) = ({path:?}, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), {src:?})));"#
            )
                .unwrap();
        }

        for (alias, target) in &aliases {
            writeln!(out, "    pub const {alias}: (&str, &[u8]) = {target};").unwrap();
        }

        out.push_str("}\n\n");
    }

    // Generate associated constants for the GPUI Kit adapter.
    // These constants are expanded only when the full adapter is requested.
    out.push_str(
        r#"#[doc(hidden)]
#[macro_export]
macro_rules! __hugeicon_constants {
    () => {
"#,
    );

    for id in files
        .values()
        .copied()
        .chain(aliases.iter().map(|(alias, _)| *alias))
    {
        writeln!(
            out,
            "        pub const {id}: Self = Self($crate::IconName::{id});"
        )
        .unwrap();
    }

    out.push_str("    };\n}\n");

    // Avoid rewriting unchanged generated source files.
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icons.rs");

    if fs::read(&dest).ok().as_deref() != Some(out.as_bytes()) {
        fs::write(dest, out).expect("Failed to write generated icons");
    }
}

//! Emit Rust code from the catalog prepared by scripts/sync.py.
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

    let mut out = String::from(
        "/// A typed icon identifier. Each variant maps to its original SVG path.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n#[cfg_attr(any(feature = \"gpui\", feature = \"gpui-fast\"), derive(gpui::IntoElement))]\npub enum IconName {\n",
    );
    for (path, id) in &files {
        writeln!(out, "    /// `{path}`\n    {id},").unwrap();
    }
    out.push_str("}\n\nimpl IconName {\n    /// Every icon once, sorted by its asset path.\n    pub const ALL: &'static [Self] = &[\n");
    for id in files.values() {
        writeln!(out, "        Self::{id},").unwrap();
    }
    out.push_str("    ];\n\n    /// Return the asset key used by GPUI, including the hugeicons/ prefix.\n    pub fn path(self) -> &'static str {\n        match self {\n");
    for (path, id) in &files {
        writeln!(out, "            Self::{id} => {path:?},").unwrap();
    }
    out.push_str("        }\n    }\n}\n");
    if !aliases.is_empty() {
        out.push_str("#[allow(non_upper_case_globals)]\nimpl IconName {\n");
        for (alias, target) in &aliases {
            writeln!(out, "    /// An alternative name for `{target}`.\n    pub const {alias}: Self = Self::{target};").unwrap();
        }
        out.push_str("}\n");
    }

    if env::var_os("CARGO_FEATURE_BUNDLED").is_some() {
        out.push_str("\n/// Static (asset path, SVG bytes) pairs for individual icons.\n#[doc(hidden)]\n#[allow(non_upper_case_globals)]\npub mod embedded {\n");
        for (path, id) in &files {
            let src = format!("/assets/{path}");
            writeln!(out,r#"    pub const {id}: (&str, &[u8]) = ({path:?}, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), {src:?})));"#).unwrap();
        }
        for (alias, target) in &aliases {
            writeln!(out, "    pub const {alias}: (&str, &[u8]) = {target};").unwrap();
        }
        out.push_str("}\n\n");
    }
    out.push_str("#[doc(hidden)]\n#[macro_export]\nmacro_rules! __component_icon_names {\n    ($callback:ident) => { $callback! {\n");
    for (path, id) in &files {
        writeln!(out, "        {id} => {path:?},").unwrap();
    }
    out.push_str("    } };\n}\n");
    let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icons.rs");
    if fs::read(&dest).ok().as_deref() != Some(out.as_bytes()) {
        fs::write(dest, out).unwrap();
    }
}

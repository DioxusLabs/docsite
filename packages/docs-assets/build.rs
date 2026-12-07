use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();

    for path in entries {
        if path.is_dir() {
            collect_files(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

fn main() {
    let assets_dir = Path::new("assets");
    let mut files = Vec::new();
    if assets_dir.exists() {
        collect_files(assets_dir, &mut files);
    }

    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut code = String::new();

    for file in files {
        let rel = file.strip_prefix(assets_dir).unwrap();
        let rel_slash = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let dest = format!("/assets/{rel_slash}");
        let ident = mdbook_shared::asset_path_to_ident(&dest);

        if let Some(existing) = seen.insert(ident.clone(), dest.clone()) {
            panic!("asset identifier collision for `{ident}`: `{existing}` and `{dest}`");
        }

        if dest.ends_with(".png") || dest.ends_with(".jpg") || dest.ends_with(".jpeg") {
            let _ = writeln!(
                code,
                "pub const {ident}: Asset = asset!({dest:?}, ImageAssetOptions::new().with_webp());"
            );
        } else {
            let _ = writeln!(code, "pub const {ident}: Asset = asset!({dest:?});");
        }
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out_dir.join("assets_gen.rs"), code).unwrap();
}

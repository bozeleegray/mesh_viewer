//! Lists every file in src/models/ in the registry (`MODELS`): the file name is the model's key, so adding a model
//! edits no shared file and parallel branches do not conflict.
use std::{env, fs, path::Path};

fn main() {
    // Claude cloud sessions build no models (CLAUDE.md): the tests that build them all are ignored there
    println!("cargo:rerun-if-env-changed=CLAUDE_CODE_REMOTE");
    println!("cargo:rustc-check-cfg=cfg(cloud)");
    if env::var("CLAUDE_CODE_REMOTE").is_ok_and(|v| v == "true") {
        println!("cargo:rustc-cfg=cloud");
    }
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/models");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut keys: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| Some(e.unwrap().file_name().to_str()?.strip_suffix(".rs")?.to_string()))
        .collect();
    keys.sort();
    let mut out = String::new();
    for k in &keys {
        out += &format!("#[path = {:?}]\npub mod {k};\n", dir.join(format!("{k}.rs")));
    }
    out += "/// Every model: (key, builder), sorted by key.\npub const MODELS: &[(&str, crate::Builder)] = &[\n";
    for k in &keys {
        out += &format!("    ({k:?}, {k}::build),\n");
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("models.rs"), out + "];\n").unwrap();
}

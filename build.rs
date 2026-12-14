use std::{collections::HashSet, env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    let mut constants = String::new();
    for (name, count) in [("bayer2", 4), ("bayer4", 16), ("psx", 16)] {
        let json = read_manifest(&format!("dither/{name}.json"));
        let entries: Vec<i8> = array(&json)
            .split(',')
            .map(|entry| entry.trim().parse().expect("signed dither rank"))
            .collect();
        assert_eq!(entries.len(), count, "size of {name} rank matrix");
        constants.push_str(&format!(
            "const {}: [i8; {count}] = {entries:?};\n",
            name.to_uppercase()
        ));
    }
    fs::write(out.join("dither_matrices.rs"), constants).expect("write dither tables");
    fs::write(out.join("material_ids.rs"), material_constants()).expect("write PCGE material IDs");
}

fn read_manifest(path: &str) -> String {
    println!("cargo:rerun-if-changed={path}");
    fs::read_to_string(path).unwrap_or_else(|error| panic!("read {path}: {error}"))
}

fn array(json: &str) -> &str {
    json.trim()
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .expect("manifest must be an array")
}

fn material_constants() -> String {
    let path = "material-ids.json";
    let json = read_manifest(path);
    // This manifest contains only an ordered array of ASCII identifiers.
    let mut names = HashSet::new();
    let mut source = String::new();
    for (id, entry) in array(&json).split(',').enumerate() {
        let name = entry
            .trim()
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .expect("material name must be a quoted identifier");
        assert!(
            !name.is_empty() && name.bytes().all(|c| c.is_ascii_lowercase()),
            "invalid material name {name}"
        );
        assert!(names.insert(name), "duplicate material name {name}");
        let _ = u8::try_from(id).expect("material ID must fit in one byte");
        source.push_str(&format!("pub const {}: u8 = {id};\n", name.to_uppercase()));
    }
    source.push_str(&format!("pub const COUNT: usize = {};\n", names.len()));
    source
}

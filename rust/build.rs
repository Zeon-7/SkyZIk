include!("series.rs");
fn main() {
    use std::{fs, path::PathBuf};
    let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("artwork");
    println!("cargo:rerun-if-changed=series.rs");
    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rerun-if-changed={}",
        if dir.exists() { "artwork" } else { "." }
    );
    let mut code =
        String::from("fn asset(id:u32,wide:bool)->Option<&'static [u8]>{match (id,wide){");
    for (id, _) in SERIES {
        for (kind, wide) in [("poster", false), ("backdrop", true)] {
            let path = dir.join(format!("{id}-{kind}.jpg"));
            if path.is_file() {
                code.push_str(&format!("({id},{wide})=>Some(include_bytes!({path:?})), "));
            }
        }
    }
    code.push_str("_=>None}}");
    fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("assets.rs"),
        code,
    )
    .unwrap();
}

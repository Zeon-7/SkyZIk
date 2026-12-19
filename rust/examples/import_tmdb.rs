// Host-only importer. Authentication never enters the app or curl's arguments.
include!("../series.rs");
use serde_json::Value;
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn get(url: &str, token: Option<&str>) -> Result<Vec<u8>> {
    let mut child = Command::new("curl")
        .args([
            "-q",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "25",
            "--max-filesize",
            "5000000",
            "--config",
            "-",
            url,
        ])
        .env_remove("TMDB_READ_TOKEN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = child.stdin.take().unwrap();
    if let Some(t) = token {
        writeln!(input, "header = \"Authorization: Bearer {t}\"")?;
    }
    drop(input);
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err("TMDB request failed".into());
    }
    Ok(out.stdout)
}
fn select<'a>(json: &'a Value, kind: &str) -> Option<&'a str> {
    json[kind]
        .as_array()?
        .iter()
        .filter_map(|item| {
            let file = item["file_path"].as_str()?;
            let name = file.strip_prefix('/')?.strip_suffix(".jpg")?;
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                return None;
            }
            let preferred = if kind == "backdrops" {
                item["iso_639_1"].is_null()
            } else {
                item["iso_639_1"] == "en"
            };
            Some((preferred, file))
        })
        .max_by_key(|v| v.0)
        .map(|v| v.1)
}
fn main() -> Result<()> {
    let token = std::env::var("TMDB_READ_TOKEN")
        .map_err(|_| "Set TMDB_READ_TOKEN locally before importing")?;
    if token.is_empty()
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err("Invalid TMDB read token format".into());
    }
    fs::create_dir_all("artwork")?;
    for &(id, tv) in SERIES {
        let json: Value = serde_json::from_slice(&get(
            &format!(
                "https://api.themoviedb.org/3/tv/{tv}/images?include_image_language=en,null,ja"
            ),
            Some(&token),
        )?)?;
        if json["id"] != tv {
            return Err("Unexpected TV series ID".into());
        }
        for (kind, size) in [("poster", "w342"), ("backdrop", "w780")] {
            let Some(path) = select(&json, &format!("{kind}s")) else {
                eprintln!("No {kind} for {tv}");
                continue;
            };
            let data = get(&format!("https://image.tmdb.org/t/p/{size}{path}"), None)?;
            image::load_from_memory_with_format(&data, image::ImageFormat::Jpeg)?;
            fs::write(format!("artwork/{id}-{kind}.jpg"), data)?;
            println!("Saved {kind} for TV {tv}");
        }
    }
    Ok(())
}
#[test]
fn language_and_path_selection() {
    let v = serde_json::json!({"posters":[{"file_path":"/en.jpg","iso_639_1":"en"},{"file_path":"/other.jpg","iso_639_1":"ja"},{"file_path":"/../bad.jpg","iso_639_1":"en"}],"backdrops":[{"file_path":"/clear.jpg","iso_639_1":null},{"file_path":"/caption.jpg","iso_639_1":"en"}]});
    assert_eq!(select(&v, "posters"), Some("/en.jpg"));
    assert_eq!(select(&v, "backdrops"), Some("/clear.jpg"));
    assert_eq!(select(&v, "missing"), None);
}

mod summary;
pub use summary::*;

pub mod query;
pub use query::*;

pub mod errors;
pub use errors::*;

/// Convert a crate-relative asset path (e.g. `"/assets/06_docs/dog_app_styled.png"`)
/// into a deterministic Rust constant identifier (e.g. `"ASSET_06_DOCS_DOG_APP_STYLED_PNG"`).
pub fn asset_path_to_ident(path: &str) -> String {
    let trimmed = path.trim_start_matches('/');
    let trimmed = trimmed.strip_prefix("assets/").unwrap_or(trimmed);
    let mut ident = String::with_capacity(trimmed.len() + 6);
    ident.push_str("ASSET_");
    let mut prev_underscore = true;
    for ch in trimmed.chars() {
        if ch.is_ascii_alphanumeric() {
            ident.push(ch.to_ascii_uppercase());
            prev_underscore = false;
        } else if !prev_underscore {
            ident.push('_');
            prev_underscore = true;
        }
    }
    if ident.ends_with('_') {
        ident.pop();
    }
    ident
}

#[cfg(test)]
mod tests {
    use super::asset_path_to_ident;

    #[test]
    fn converts_asset_paths_to_idents() {
        assert_eq!(
            asset_path_to_ident("/assets/06_docs/dog_app_styled.png"),
            "ASSET_06_DOCS_DOG_APP_STYLED_PNG"
        );
        assert_eq!(
            asset_path_to_ident("/assets/static/streaming-enabled-hackernews"),
            "ASSET_STATIC_STREAMING_ENABLED_HACKERNEWS"
        );
        assert_eq!(
            asset_path_to_ident("/assets/07/bevy-scad_(online-video-cutter.com).mp4"),
            "ASSET_07_BEVY_SCAD_ONLINE_VIDEO_CUTTER_COM_MP4"
        );
        assert_eq!(
            asset_path_to_ident("/assets/07/untitled_(1).avif"),
            "ASSET_07_UNTITLED_1_AVIF"
        );
    }
}

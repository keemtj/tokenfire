use std::fs;
use std::path::Path;

#[test]
fn font_assets_match_design() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for asset in ["font.json", "scene.json"] {
        assert_eq!(
            fs::read(root.join("assets").join(asset)).unwrap(),
            fs::read(root.join("../../design/sprites").join(asset)).unwrap(),
            "{asset}",
        );
    }
}

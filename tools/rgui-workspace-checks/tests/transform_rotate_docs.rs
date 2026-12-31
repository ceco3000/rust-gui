const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_16_documents_rotate_affine_exact_clip_and_render_contract() {
    assert!(LANGUAGE.contains("rotate(<angle>deg)"));
    assert!(LANGUAGE.contains("1.16"));
    assert!(GEOMETRY.contains("Affine2D"));
    assert!(GEOMETRY.contains("ConvexPolygon"));
    assert!(GEOMETRY.contains("local_to_final"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(VERIFICATION.contains("## 29. 2026-12-31"));
}

const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_17_documents_skew_api_syntax_affine_and_verification() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT, VERIFICATION] {
        assert!(document.contains("1.17"));
    }
    assert!(LANGUAGE.contains("skew(<angle>deg)"));
    assert!(LANGUAGE.contains("skew(<angle>deg, <angle>deg)"));
    assert!(LANGUAGE.contains("skewX") && LANGUAGE.contains("skewY"));
    assert!(LANGUAGE.contains("clip-path"));
    assert!(GEOMETRY.contains("skew_degrees"));
    assert!(GEOMETRY.contains("skew_x_degrees"));
    assert!(GEOMETRY.contains("T(origin) ∘ Skew"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(ARCHITECTURE.contains("Transform::Skew"));
    assert!(BLUEPRINT.contains("Transform::Skew"));
    assert!(VERIFICATION.contains("## 30. 2027-01-01"));
    assert!(!LANGUAGE.contains("skew 尚未实现"));
}

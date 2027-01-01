const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_19_documents_matrix_api_syntax_and_formula() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.19"));
        assert!(document.contains("Transform::Matrix"));
        assert!(document.contains("TransformFunction::Matrix"));
        assert!(document.contains("matrix(a, b, c, d, tx, ty)"));
        assert!(document.contains("matrix3d"));
    }

    assert!(GEOMETRY.contains("x' = a*x + c*y + tx"));
    assert!(GEOMETRY.contains("y' = b*x + d*y + ty"));
    assert!(GEOMETRY.contains("T(origin) ∘ M ∘ T(-origin)"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(GEOMETRY.contains("f32::MAX / 4.0"));
    assert!(LANGUAGE.contains("显式单位/零矩阵"));
    assert!(ARCHITECTURE.contains("无运行期 CSS 解析器"));
    assert!(!GEOMETRY.contains("`matrix`/`matrix3d`"));
    assert!(!LANGUAGE.contains("`matrix` 尚未实现"));
    assert!(BLUEPRINT.contains("| 1.18 | 2027-01-01 |"));
    assert!(BLUEPRINT.contains("`matrix`/`matrix3d`"));
}

#[test]
fn version_1_19_documents_normalization_metadata_singular_and_library_evaluation() {
    assert!(LANGUAGE.contains("成熟库评估与自研边界"));
    assert!(LANGUAGE.contains("1.19 矩阵夹具"));
    assert!(LANGUAGE.contains("负零归 `+0.0`"));
    assert!(GEOMETRY.contains("成熟库评估与自研边界"));
    assert!(GEOMETRY.contains("夹具迁移与剩余非目标"));
    assert!(GEOMETRY.contains("共 22 个 fail 夹具"));
    assert!(GEOMETRY.contains("变换数值归一化"));
    assert!(GEOMETRY.contains("显式单位矩阵与零矩阵"));
    assert!(GEOMETRY.contains("奇异"));
    assert!(ARCHITECTURE.contains("显式单位/零"));
    assert!(ARCHITECTURE.contains("无 GPU 专用矩阵分支"));
    assert!(BLUEPRINT.contains("显式单位/零矩阵有效身份"));
    assert!(BLUEPRINT.contains("奇异/溢出不可见不可命中"));
}

#[test]
fn version_1_19_verification_is_recorded_and_previous_baseline_is_preserved() {
    assert!(VERIFICATION.contains("## 31. 2027-01-01"));
    assert!(VERIFICATION.contains("transform 列表"));
    assert!(VERIFICATION.contains("## 32. 2027-01-01"));
    assert!(VERIFICATION.contains("1.19"));
    assert!(VERIFICATION.contains("matrix"));
}

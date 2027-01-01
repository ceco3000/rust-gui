const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_20_documents_skew_axis_syntax_mapping_and_equivalence() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.20"));
        assert!(document.contains("skewX"));
        assert!(document.contains("skewY"));
        assert!(document.contains("Transform::Skew"));
        assert!(document.contains("TransformFunction::Skew"));
        assert!(document.contains("f32::MAX / 4.0"));
    }
    assert!(LANGUAGE.contains("skewX(<angle>deg)"));
    assert!(LANGUAGE.contains("skewY(<angle>deg)"));
    assert!(LANGUAGE.contains("skewX(a) == skew(a) == skew(a, 0)"));
    assert!(LANGUAGE.contains("skewY(b) == skew(0, b)"));
    assert!(LANGUAGE.contains("显式 skewX(0deg)/skewY(0deg)"));
    assert!(GEOMETRY.contains("Affine2D::skew_degrees"));
    assert!(GEOMETRY.contains("T(origin) ∘ M ∘ T(-origin)"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(GEOMETRY.contains("F1 ∘ ... ∘ Fn"));
    assert!(ARCHITECTURE.contains("无运行期 CSS 解析器"));
    assert!(ARCHITECTURE.contains("无 GPU 专用 skewX/skewY 分支"));
    assert!(BLUEPRINT.contains("| 1.20 | 2027-01-01 |"));
    assert!(BLUEPRINT.contains("显式零有效 transform 身份"));
    assert!(BLUEPRINT.contains("奇异/溢出不可见不可命中"));
}

#[test]
fn version_1_20_documents_library_evaluation_migration_and_non_goals() {
    for document in [LANGUAGE, GEOMETRY] {
        assert!(document.contains("成熟库评估与自研边界"));
        assert!(document.contains("cssparser"));
        assert!(document.contains("lightningcss"));
        assert!(document.contains("euclid"));
        assert!(document.contains("kurbo"));
        assert!(document.contains("不引入"));
    }
    assert!(LANGUAGE.contains("1.20 单轴切变夹具"));
    assert!(GEOMETRY.contains("夹具迁移与剩余非目标"));
    assert!(GEOMETRY.contains("显式 skewX(0deg)/skewY(0deg)"));
    assert!(LANGUAGE.contains("matrix3d"));
    assert!(LANGUAGE.contains("rad/turn/grad/%"));
    assert!(LANGUAGE.contains("calc()"));
    assert!(LANGUAGE.contains("clip-path"));
    assert!(LANGUAGE.contains("无 unsafe"));
    assert!(!LANGUAGE.contains("仅支持小写 translate/scale/rotate/skew/matrix"));
    assert!(!LANGUAGE.contains("不支持 skewX/skewY"));
    assert!(!GEOMETRY.contains("skewX/skewY 未实现"));
}

#[test]
fn version_1_20_verification_is_recorded_and_previous_guards_remain() {
    assert!(VERIFICATION.contains("## 33. 2027-01-01"));
    assert!(VERIFICATION.contains("1.20"));
    assert!(VERIFICATION.contains("skewX"));
    assert!(VERIFICATION.contains("skewY"));
    assert!(VERIFICATION.contains("成熟库评估"));
    assert!(VERIFICATION.contains("GpuUnavailable"));
}

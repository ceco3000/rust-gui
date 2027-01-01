const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_21_documents_axis_syntax_mapping_and_equivalence() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.21"));
        assert!(document.contains("translateX"));
        assert!(document.contains("translateY"));
        assert!(document.contains("scaleX"));
        assert!(document.contains("scaleY"));
        assert!(document.contains("Transform::Translate"));
        assert!(document.contains("Transform::Scale"));
        assert!(document.contains("TransformFunction::Translate"));
        assert!(document.contains("TransformFunction::Scale"));
    }
    assert!(LANGUAGE.contains("translateX(a) == translate(a) == translate(a, 0)"));
    assert!(LANGUAGE.contains("translateY(b) == translate(0, b)"));
    assert!(LANGUAGE.contains("scaleX(a) == scale(a, 1)"));
    assert!(LANGUAGE.contains("scaleY(b) == scale(1, b)"));
    assert!(LANGUAGE.contains("单参数 scale(a)"));
    assert!(LANGUAGE.contains("显式 translateX(0px)"));
    assert!(GEOMETRY.contains("F1 ∘ ... ∘ Fn"));
    assert!(GEOMETRY.contains("T(origin) ∘ M ∘ T(-origin)"));
    assert!(GEOMETRY.contains("parent ∘ own"));
    assert!(GEOMETRY.contains("f32::MAX / 4.0"));
    assert!(GEOMETRY.contains("±1_000_000.0"));
    assert!(ARCHITECTURE.contains("无运行期 CSS 解析器"));
    assert!(ARCHITECTURE.contains("无 GPU 专用 translateX/translateY/scaleX/scaleY 分支"));
    assert!(BLUEPRINT.contains("| 1.21 | 2027-01-01 |"));
    assert!(VERIFICATION.contains("## 34. 2027-01-01"));
    assert!(VERIFICATION.contains("1.21"));
}

#[test]
fn version_1_21_documents_library_evaluation_fixture_stance_and_non_goals() {
    for document in [LANGUAGE, GEOMETRY] {
        assert!(document.contains("成熟库评估与自研边界"));
        for candidate in ["cssparser", "lightningcss", "euclid", "kurbo"] {
            assert!(document.contains(candidate), "missing {candidate}");
        }
        assert!(document.contains("不引入"));
    }
    assert!(LANGUAGE.contains("夹具复查"));
    assert!(LANGUAGE.contains("第 9 项"));
    assert!(LANGUAGE.contains("matrix3d"));
    assert!(LANGUAGE.contains("calc()"));
    assert!(LANGUAGE.contains("clip-path"));
    assert!(LANGUAGE.contains("无 unsafe"));
    assert!(!LANGUAGE.contains("不支持 translateX/translateY/scaleX/scaleY"));
    assert!(!GEOMETRY.contains("translateX/translateY/scaleX/scaleY 未实现"));
}

#[test]
fn version_1_21_verification_records_axis_functions_and_previous_guards_remain() {
    assert!(VERIFICATION.contains("translateX"));
    assert!(VERIFICATION.contains("translateY"));
    assert!(VERIFICATION.contains("scaleX"));
    assert!(VERIFICATION.contains("scaleY"));
    assert!(VERIFICATION.contains("成熟库评估"));
    assert!(VERIFICATION.contains("GpuUnavailable"));
}

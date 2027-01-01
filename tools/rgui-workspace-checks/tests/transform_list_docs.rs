const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_18_documents_transform_list_api_semantics_and_verification() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT, VERIFICATION] {
        assert!(document.contains("1.18"));
    }

    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("MAX_TRANSFORM_FUNCTIONS = 8"));
        assert!(document.contains("TransformFunction"));
        assert!(document.contains("TransformList"));
        assert!(document.contains("TransformListError"));
        assert!(document.contains("Transform::List"));
        assert!(document.contains("ASCII 空白"));
        assert!(document.contains("acc.after"));
        assert!(document.contains("T(origin)"));
        assert!(document.contains("parent ∘ own"));
        assert!(document.contains("奇异"));
    }

    assert!(LANGUAGE.contains("1 至 8 个"));
    assert!(LANGUAGE.contains("translate"));
    assert!(LANGUAGE.contains("scale"));
    assert!(LANGUAGE.contains("rotate"));
    assert!(LANGUAGE.contains("skew"));
    assert!(LANGUAGE.contains("单函数保留旧 `Transform` 变体"));
    assert!(LANGUAGE.contains("多函数生成 `Transform::List`"));
    assert!(LANGUAGE.contains("不折叠、不去重、不删除显式零或单位项"));
    assert!(LANGUAGE.contains("成熟库评估与自研边界"));
    assert!(LANGUAGE.contains("夹具"));
    assert!(LANGUAGE.contains("`skewX`/`skewY`"));
    assert!(!LANGUAGE.contains("`skewX`/`skewY`、多函数"));
    assert!(!LANGUAGE.contains("静态单函数形式"));

    assert!(GEOMETRY.contains("F1 ∘ ... ∘ Fn"));
    assert!(GEOMETRY.contains("精确凸"));
    assert!(GEOMETRY.contains("clip_polygon"));
    assert!(GEOMETRY.contains("逆仿射"));
    assert!(GEOMETRY.contains("局部 SDF"));
    assert!(GEOMETRY.contains("CPU"));
    assert!(GEOMETRY.contains("GPU"));
    assert!(GEOMETRY.contains("UNIFORM_SIZE = 112"));
    assert!(GEOMETRY.contains("成熟库评估与自研边界"));
    assert!(GEOMETRY.contains("`style_transform_list`"));
    assert!(GEOMETRY.contains("`style_transform_rotate_multi_function`"));
    assert!(GEOMETRY.contains("`style_transform_skew_multi_function`"));
    assert!(GEOMETRY.contains("1.18 已覆盖单节点 1–8 项受限静态列表"));
    assert!(!GEOMETRY.contains("`matrix`/`matrix3d`"));
    assert!(GEOMETRY.contains("matrix3d"));
    assert!(GEOMETRY.contains("1.19"));
    assert!(GEOMETRY.contains("matrix(a, b, c, d, tx, ty)"));
    assert!(GEOMETRY.contains("`clip-path`"));
    assert!(!GEOMETRY.contains("完整 CSS transform（`skewX`/`skewY`/多函数/"));

    assert!(ARCHITECTURE.contains("无运行期 CSS 解析器"));
    assert!(ARCHITECTURE.contains("无 GPU 专用列表分支"));
    assert!(BLUEPRINT.contains("| 1.18 | 2027-01-01 |"));
    assert!(BLUEPRINT.contains("仍未实现"));
    assert!(VERIFICATION.contains("## 31. 2027-01-01"));
    assert!(VERIFICATION.contains("transform 列表"));
}

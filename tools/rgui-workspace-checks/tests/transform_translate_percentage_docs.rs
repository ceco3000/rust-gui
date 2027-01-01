const LANGUAGE: &str = include_str!("../../../docs/language-subset.md");
const GEOMETRY: &str = include_str!("../../../docs/layout-geometry.md");
const ARCHITECTURE: &str = include_str!("../../../docs/architecture.md");
const BLUEPRINT: &str = include_str!("../../../docs/framework-blueprint.md");
const VERIFICATION: &str = include_str!("../../../docs/verification.md");

#[test]
fn version_1_22_documents_translate_percentage_syntax_model_and_geometry() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.22"));
        assert!(document.contains("translate(10%, 20%)"));
        assert!(document.contains("translateX(-50%)"));
        assert!(document.contains("Length::Percent"));
        assert!(document.contains("最终本地 border_box"));
        assert!(document.contains("f64"));
        assert!(document.contains("T(origin) ∘ M ∘ T(-origin)"));
        assert!(document.contains("F1 ∘ F2"));
        assert!(document.contains("parent ∘ own"));
    }

    assert!(LANGUAGE.contains("translateX(x)"));
    assert!(LANGUAGE.contains("translateY(y)"));
    assert!(LANGUAGE.contains("Length::Px(0.0)"));
    assert!(LANGUAGE.contains("显式零"));
    assert!(LANGUAGE.contains("matrix3d"));
    assert!(LANGUAGE.contains("calc()"));
    assert!(LANGUAGE.contains("clip-path"));

    assert!(GEOMETRY.contains("local_border_box"));
    assert!(GEOMETRY.contains("transform_list"));
    assert!(GEOMETRY.contains("translate: Point"));
    assert!(GEOMETRY.contains("精确凸"));
    assert!(GEOMETRY.contains("逆仿射"));
    assert!(GEOMETRY.contains("局部 SDF"));
    assert!(GEOMETRY.contains("CPU"));
    assert!(GEOMETRY.contains("GPU"));

    assert!(ARCHITECTURE.contains("无运行期 CSS/几何解析器"));
    assert!(ARCHITECTURE.contains("无 GPU 专用百分比平移分支"));
    assert!(BLUEPRINT.contains("| 1.22 | 2027-01-01 |"));
    assert!(VERIFICATION.contains("## 35. 2027-01-01"));
    assert!(VERIFICATION.contains("1.22"));
}

#[test]
fn version_1_22_documents_library_evaluation_and_retires_old_top_status() {
    for document in [LANGUAGE, GEOMETRY] {
        assert!(document.contains("成熟库评估与自研边界"));
        for candidate in ["cssparser", "lightningcss", "euclid", "kurbo"] {
            assert!(document.contains(candidate), "missing {candidate}");
        }
        assert!(document.contains("不引入"));
    }

    assert!(!LANGUAGE.contains("版本状态：2027-01-01，版本 `1.21` 在 `1.20`"));
    assert!(!GEOMETRY.contains("> 版本状态：2027-01-01，版本 `1.21` 在 `1.20`"));
    assert!(!LANGUAGE.contains("版本状态：2027-01-01，版本 `1.22` 在 `1.21`"));
    assert!(!GEOMETRY.contains("> 版本状态：2027-01-01，版本 `1.22` 在 `1.21`"));
    assert!(!LANGUAGE.contains("版本状态：2027-01-02，版本 `1.23` 在 `1.22`"));
    assert!(!GEOMETRY.contains("> 版本状态：2027-01-02，版本 `1.23` 在 `1.22`"));
    assert!(!LANGUAGE.contains("版本状态：2027-01-02，版本 `1.24` 在 `1.23`"));
    assert!(!GEOMETRY.contains("> 版本状态：2027-01-02，版本 `1.24` 在 `1.23`"));
    assert!(LANGUAGE.contains("版本状态：2027-01-02，版本 `1.25` 在 `1.24`"));
    assert!(GEOMETRY.contains("> 版本状态：2027-01-02，版本 `1.25` 在 `1.24`"));
}

#[test]
fn version_1_23_documents_transform_origin_percentage_syntax_model_and_geometry() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("1.23"));
        assert!(document.contains("transform-origin: -12.5% +4px;"));
        assert!(document.contains("TransformOrigin"));
        assert!(document.contains("normalize_signed_length"));
        assert!(document.contains("最终本地 border_box"));
        assert!(document.contains("f64"));
        assert!(document.contains("T(origin) ∘ M ∘ T(-origin)"));
        assert!(document.contains("F1 ∘ F2"));
        assert!(document.contains("parent ∘ own"));
        assert!(document.contains("无 GPU 专用原点分支"));
    }

    for document in [LANGUAGE, GEOMETRY, BLUEPRINT] {
        assert!(document.contains("TransformOrigin { x: Length, y: Length }"));
        assert!(document.contains("Style.transform_origin"));
        assert!(document.contains("Option<TransformOrigin>"));
    }

    for document in [LANGUAGE, GEOMETRY, BLUEPRINT] {
        assert!(document.contains("成熟库评估"));
        for candidate in ["cssparser", "lightningcss", "euclid", "kurbo"] {
            assert!(document.contains(candidate), "missing {candidate}");
        }
        assert!(document.contains("不引入"));
    }

    assert!(ARCHITECTURE.contains("UNIFORM_SIZE = 112"));
    assert!(BLUEPRINT.contains("| 1.23 | 2027-01-02 |"));
    assert!(VERIFICATION.contains("## 36. 2027-01-02"));
}

#[test]
fn version_1_24_documents_transform_scale_percentage_syntax_model_and_geometry() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT, VERIFICATION] {
        assert!(document.contains("1.24"));
        assert!(document.contains("scale(50%)"));
        assert!(document.contains("f64"));
        assert!(document.contains("f32"));
        assert!(document.contains("Transform::Scale"));
        assert!(document.contains("TransformFunction::Scale"));
        assert!(document.contains("编译期折算"));
        assert!(document.contains("公开模型不变"));
        assert!(document.contains("不保留源码词法身份"));
        assert!(document.contains("归一"));
    }

    for document in [LANGUAGE, GEOMETRY, BLUEPRINT, VERIFICATION] {
        assert!(document.contains("成熟库评估"));
        for candidate in ["cssparser", "lightningcss", "euclid", "kurbo"] {
            assert!(document.contains(candidate), "missing {candidate}");
        }
        assert!(document.contains("不引入"));
    }

    assert!(LANGUAGE.contains("scaleX(-25%)"));
    assert!(LANGUAGE.contains("scaleY(-100%)"));
    assert!(GEOMETRY.contains("夹具迁移"));
    assert!(GEOMETRY.contains("剩余非目标"));
    assert!(ARCHITECTURE.contains("无 GPU 专用缩放百分比分支"));
    assert!(ARCHITECTURE.contains("UNIFORM_SIZE = 112"));
    assert!(BLUEPRINT.contains("| 1.24 | 2027-01-02 |"));
    assert!(VERIFICATION.contains("## 37. 2027-01-02"));
}

#[test]
fn version_1_25_documents_transform_angle_units_syntax_model_and_geometry() {
    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT, VERIFICATION] {
        assert!(document.contains("1.25"));
        for unit in ["deg", "rad", "grad", "turn"] {
            assert!(document.contains(unit), "missing {unit}");
        }
        assert!(document.contains("严格语法"));
        assert!(document.contains("拒绝矩阵"));
        assert!(document.contains("f64 → f32"));
        assert!(document.contains("有限性"));
        assert!(document.contains("负零"));
        assert!(document.contains("公开模型不变"));
        assert!(document.contains("不保留源码词法身份"));
        assert!(document.contains("Angle"));
        assert!(document.contains("AngleUnit"));
        assert!(document.contains("rotate"));
        assert!(document.contains("归一"));
        assert!(document.contains("skew"));
        assert!(document.contains("非周期"));
        assert!(document.contains("未指定轴"));
        assert!(document.contains("+0.0"));
        assert!(document.contains("单轴等价"));
        assert!(document.contains("无运行期"));
        assert!(document.contains("新依赖"));
        assert!(document.contains("unsafe"));
    }

    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT, VERIFICATION] {
        assert!(document.contains("成熟库评估"));
        for candidate in ["cssparser", "lightningcss", "euclid", "kurbo"] {
            assert!(document.contains(candidate), "missing {candidate}");
        }
        assert!(document.contains("不引入"));
    }

    for document in [LANGUAGE, GEOMETRY, ARCHITECTURE, BLUEPRINT] {
        assert!(document.contains("夹具迁移"));
        assert!(document.contains("剩余非目标"));
    }

    assert!(GEOMETRY.contains("UNIFORM_SIZE = 112"));
    assert!(BLUEPRINT.contains("| 1.25 | 2027-01-02 |"));
    assert!(VERIFICATION.contains("## 38. 2027-01-02"));
}

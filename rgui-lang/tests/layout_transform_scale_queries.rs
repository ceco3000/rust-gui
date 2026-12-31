use rgui_graphics_core::{Color, ConvexPolygon, DrawCommand, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn visible_center(node: &LayoutNode) -> Point {
    assert!(node.visible, "visible_center requires a visible node");
    let local = Point::new(
        node.local_border_box.x + node.local_border_box.width * 0.5,
        node.local_border_box.y + node.local_border_box.height * 0.5,
    );
    let final_center = node
        .local_to_final
        .map_point(local)
        .expect("finite visible affine must map local center");
    assert!(
        node.clip_polygon.contains(final_center),
        "mapped local center must be inside exact clip polygon"
    );
    final_center
}

fn assert_public_geometry_is_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.translate.x,
            node.translate.y,
            node.scale.x,
            node.scale.y,
            node.transform_origin.x,
            node.transform_origin.y,
            node.border_box.x,
            node.border_box.y,
            node.border_box.width,
            node.border_box.height,
            node.content_box.x,
            node.content_box.y,
            node.content_box.width,
            node.content_box.height,
            node.clip_rect.x,
            node.clip_rect.y,
            node.clip_rect.width,
            node.clip_rect.height,
        ] {
            assert!(value.is_finite(), "non-finite geometry in {node:?}");
            assert!(
                !(value == 0.0 && value.is_sign_negative()),
                "negative zero in {node:?}"
            );
        }
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
            assert!(rect.x + rect.width >= rect.x);
            assert!(rect.y + rect.height >= rect.y);
            assert!((rect.x + rect.width).is_finite());
            assert!((rect.y + rect.height).is_finite());
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

#[test]
fn scaled_display_commands_and_hits_consume_final_geometry_and_stacking_order() {
    let sheet = style! { "
        .root { width: 240px; height: 140px; align-items: flex-start; background-color: #000000; }
        .back { width: 60px; height: 40px; flex-shrink: 0; z-index: 1; background-color: #ff0000; transform: scale(2); }
        .front { position: relative; left: -60px; top: 10px; width: 60px; height: 40px; flex-shrink: 0; z-index: 2; background-color: #0000ff; transform: scale(2); }
        .zero { width: 60px; height: 40px; flex-shrink: 0; background-color: #00ff00; transform: scale(0); }
        .mirror { position: absolute; left: 120px; top: 20px; width: 40px; height: 20px; z-index: 3; background-color: #ffff00; transform-origin: 0px 0px; transform: scale(-1); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="back" class="back" />
            <Panel id="front" class="front" />
            <Panel id="zero" class="zero" />
            <Panel id="mirror" class="mirror" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 140));
    let back = node_by_id(&tree, "back");
    let front = node_by_id(&tree, "front");
    let zero = node_by_id(&tree, "zero");
    let mirror = node_by_id(&tree, "mirror");
    let root_id = tree.root();

    assert_eq!(tree.node(back.id), Some(back));
    assert_eq!(tree.parent(back.id), Some(root_id));
    assert!(tree.children(root_id).unwrap().contains(&back.id));
    assert_eq!(back.parent, Some(root_id));
    assert_eq!(back.source_path, tree.node(back.id).unwrap().source_path);

    let list = tree.display_list();
    let back_fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
            _ => None,
        })
        .expect("scaled node must emit fill in local space");
    assert_eq!(back_fill.rect, back.local_border_box);
    assert_eq!(back_fill.affine, back.local_to_final);
    let back_clip = back_fill
        .clip
        .as_ref()
        .expect("scaled fill must keep exact clip");
    assert_eq!(back_clip.rect, back.clip_rect);
    assert_eq!(back_clip.polygon, back.clip_polygon);
    let mapped_back = ConvexPolygon::new(vec![
        Point::new(back.local_border_box.x, back.local_border_box.y),
        Point::new(back.local_border_box.right(), back.local_border_box.y),
        Point::new(
            back.local_border_box.right(),
            back.local_border_box.bottom(),
        ),
        Point::new(back.local_border_box.x, back.local_border_box.bottom()),
    ])
    .transformed(back.local_to_final);
    assert_eq!(mapped_back.bounds(), back.border_box);
    let back_index = list
        .commands
        .iter()
        .position(
            |command| matches!(command, DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0)),
        )
        .unwrap();
    let front_index = list
        .commands
        .iter()
        .position(
            |command| matches!(command, DrawCommand::FillRect(fill) if fill.color == Color::rgb(0, 0, 255)),
        )
        .unwrap();
    assert!(back.stacking_order < front.stacking_order);
    assert!(back_index < front_index);
    let overlap = visible_center(front);
    assert!(back.border_box.contains(overlap));
    assert_eq!(tree.hit_test(overlap), Some(front.id));

    assert_eq!(mirror.border_box.x, 80.0);
    assert_eq!(tree.hit_test(visible_center(mirror)), Some(mirror.id));
    assert_ne!(tree.hit_test(Point::new(130.0, 30.0)), Some(mirror.id));

    assert!(!zero.visible);
    let zero_local = Point::new(
        zero.local_border_box.x + zero.local_border_box.width * 0.5,
        zero.local_border_box.y + zero.local_border_box.height * 0.5,
    );
    let zero_final = zero
        .local_to_final
        .map_point(zero_local)
        .expect("zero-scaled affine still maps finite local points");
    assert!(list.commands.iter().all(|command| match command {
        DrawCommand::FillRect(fill) => {
            !(fill.rect == zero.local_border_box && fill.affine == zero.local_to_final)
        }
        DrawCommand::StrokeRect(stroke) => {
            !(stroke.rect == zero.local_border_box && stroke.affine == zero.local_to_final)
        }
    }));
    assert_ne!(tree.hit_test(zero_final), Some(zero.id));
    assert_public_geometry_is_safe(&tree);
}

#[test]
fn negative_scale_displays_and_hits_reflected_region_only() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; background-color: #101010; }
        .mirror { position: absolute; left: 120px; top: 20px; width: 40px; height: 20px; background-color: #ff0000; transform-origin: 0px 0px; transform: scale(-1); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="mirror" class="mirror" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let mirror = node_by_id(&tree, "mirror");
    assert_eq!(
        mirror.border_box,
        rgui_graphics_core::Rect::new(80.0, 0.0, 40.0, 20.0)
    );
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
            _ => None,
        })
        .expect("negative scale must emit reflected fill");
    assert_eq!(fill.rect, mirror.local_border_box);
    assert_eq!(fill.affine, mirror.local_to_final);
    assert_eq!(tree.hit_test(Point::new(100.0, 10.0)), Some(mirror.id));
    assert_ne!(tree.hit_test(Point::new(140.0, 30.0)), Some(mirror.id));
}

#[test]
fn empty_clip_and_zero_target_emit_no_commands_and_hit_nothing() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; overflow: hidden; }
        .child { width: 40px; height: 20px; background-color: #ff0000; transform: scale(2); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="child" class="child" />
        </Row>
    };
    let zero_target = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    assert!(zero_target.display_list().commands.is_empty());
    assert!(zero_target.nodes().iter().all(|node| !node.visible));
    for point in [
        Point::new(0.0, 0.0),
        Point::new(1.0, 1.0),
        Point::new(-1.0, -1.0),
    ] {
        assert_eq!(zero_target.hit_test(point), None);
    }

    let zero_clip_sheet = style! { "
        .root { width: 0px; height: 0px; overflow: clip; }
        .child { width: 40px; height: 20px; background-color: #ff0000; transform: scale(2); }
    " };
    let zero_clip = compute_layout(&view_node, &zero_clip_sheet, RenderTarget::new(200, 120));
    assert!(zero_clip.display_list().commands.is_empty());
    assert!(zero_clip.nodes().iter().all(|node| !node.visible));
    for point in [Point::new(0.0, 0.0), Point::new(20.0, 20.0)] {
        assert_eq!(zero_clip.hit_test(point), None);
    }
}

#[test]
fn ancestor_zero_scale_hides_descendants_and_preserves_structure() {
    let base_sheet = style! { "
        .root { width: 200px; height: 120px; }
        .parent { width: 80px; height: 50px; }
        .child { width: 30px; height: 20px; background-color: #00ff00; }
    " };
    let scaled_sheet = style! { "
        .root { width: 200px; height: 120px; }
        .parent { width: 80px; height: 50px; transform: scale(0); }
        .child { width: 30px; height: 20px; background-color: #00ff00; transform: scale(2); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="parent" class="parent">
                <Panel id="child" class="child" />
            </Panel>
        </Row>
    };
    let base = compute_layout(&view_node, &base_sheet, RenderTarget::new(200, 120));
    let scaled = compute_layout(&view_node, &scaled_sheet, RenderTarget::new(200, 120));
    assert_eq!(base.nodes().len(), scaled.nodes().len());
    assert_eq!(base.root(), scaled.root());
    for (left, right) in base.nodes().iter().zip(scaled.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.parent, right.parent);
        assert_eq!(left.children, right.children);
        assert_eq!(left.source_path, right.source_path);
        assert_eq!(left.source_id, right.source_id);
    }
    let base_parent = node_by_id(&base, "parent");
    let scaled_parent = node_by_id(&scaled, "parent");
    assert_eq!(base.parent(scaled_parent.id), Some(scaled.root()));
    assert_eq!(
        scaled.node(base_parent.id).map(|node| node.id),
        Some(scaled_parent.id)
    );
    assert!(scaled
        .children(scaled.root())
        .unwrap()
        .contains(&scaled_parent.id));

    let scaled_child = node_by_id(&scaled, "child");
    assert!(!scaled_parent.visible);
    assert!(!scaled_child.visible);
    assert!(scaled.display_list().commands.is_empty());
    assert_eq!(scaled.hit_test(Point::new(5.0, 5.0)), Some(scaled.root()));
    assert_ne!(scaled.hit_test(Point::new(5.0, 5.0)), Some(scaled_child.id));
    assert_public_geometry_is_safe(&scaled);
}

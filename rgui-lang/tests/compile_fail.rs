#[test]
fn invalid_view_and_style_inputs_fail_at_compile_time() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/pass/*.rs");
    tests.compile_fail("tests/ui/fail/*.rs");
}

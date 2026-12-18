//! Programs that `rustala!` must reject at compile time. The expected
//! messages are in `compile_fail/*.stderr`; regenerate them with
//! `TRYBUILD=overwrite cargo test --test compile_errors` and review the diff.

#[test]
fn compile_errors() {
    trybuild::TestCases::new().compile_fail("tests/compile_fail/*.rs");
}

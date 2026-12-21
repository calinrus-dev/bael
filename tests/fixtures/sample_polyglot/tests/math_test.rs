#[test]
fn clamp_bounds_hold() {
    assert_eq!(1.5_f32.clamp(0.0, 1.0), 1.0);
}

pub fn integrate_step(pos: f32, vel: f32, dt: f32) -> f32 {
    pos + vel * dt
}

fn main() {
    let next = integrate_step(1.0, 2.5, 0.016);
    println!("next={next:.4}");
}

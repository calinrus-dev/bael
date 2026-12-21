pub struct Integrator {
    pub drag: f32,
}

impl Integrator {
    pub fn advance(&self, pos: f32, vel: f32, dt: f32) -> f32 {
        // TODO: add adaptive sub-stepping for high-velocity bodies
        let damped = vel * (1.0 - self.drag * dt);
        pos + damped * dt
    }
}

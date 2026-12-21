"""3D vector math helpers in Mojo 1.3."""

comptime EPSILON: Float32 = 1e-6

@fieldwise_init
struct Vec3(Copyable, Movable):
    var x: Float32
    var y: Float32
    var z: Float32

    fn length_sq(self) -> Float32:
        return self.x * self.x + self.y * self.y + self.z * self.z

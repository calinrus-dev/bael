"""Kernel integration step importing sibling Vec3 module."""
from .vec import Vec3

struct KernelState:
    var damping: Float32

    fn apply_damping(self, v: Vec3) -> Vec3:
        var s = 1.0 - self.damping
        return Vec3(v.x * s, v.y * s, v.z * s)

fn dot_product(a: Vec3, b: Vec3) -> Float32:
    var px = a.x * b.x
    var py = a.y * b.y
    var pz = a.z * b.z
    return px + py + pz

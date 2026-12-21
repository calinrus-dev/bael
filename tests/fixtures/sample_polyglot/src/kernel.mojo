struct Vec3:
    var x: Float32
    var y: Float32
    var z: Float32

fn dot_product(a: Vec3, b: Vec3) -> Float32:
    return a.x * b.x + a.y * b.y + a.z * b.z

struct SurfaceInput {
    float3 normal;
    float roughness;
};

float3 safeNormalize(float3 v) {
    float lenSq = dot(v, v);
    return lenSq > 1e-6 ? v * rsqrt(lenSq) : float3(0.0, 1.0, 0.0);
}

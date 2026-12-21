struct SurfaceInput {
    float3 normal;
    float roughness;
};

[shader("fragment")]
float4 pbrMain(SurfaceInput input) : SV_Target {
    float ndotl = max(dot(normalize(input.normal), float3(0.0, 1.0, 0.0)), 0.0);
    return float4(ndotl, ndotl, ndotl, 1.0);
}

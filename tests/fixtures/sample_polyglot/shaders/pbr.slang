#include "common.slang"

[shader("fragment")]
float4 pbrMain(SurfaceInput input) : SV_Target {
    float3 n = safeNormalize(input.normal);
    float ndotl = max(dot(n, float3(0.0, 1.0, 0.0)), 0.0);
    return float4(ndotl, ndotl, ndotl, 1.0);
}

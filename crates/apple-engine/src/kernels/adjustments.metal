#include <CoreImage/CoreImage.h>
extern "C" { namespace coreimage {
    float encode(float x) { x=clamp(x,0.0f,1.0f); return x<=0.0031308f ? 12.92f*x : 1.055f*pow(x,1.0f/2.4f)-0.055f; }
    float decode(float x) { x=clamp(x,0.0f,1.0f); return x<=0.04045f ? x/12.92f : pow((x+0.055f)/1.055f,2.4f); }
    [[stitchable]] float4 matched(sample_t s,
        float4 r0,float4 r1,float4 r2,float4 g0,float4 g1,float4 g2,float4 b0,float4 b1,float4 b2) {
        float3 v=float3(encode(s.r),encode(s.g),encode(s.b));
        float4 t0=float4(1.0f,v.r,v.g,v.b);
        float4 t1=float4(v.r*v.r,v.g*v.g,v.b*v.b,v.r*v.g);
        float4 t2=float4(v.r*v.b,v.g*v.b,0.0f,0.0f);
        float3 out=clamp(float3(dot(r0,t0)+dot(r1,t1)+dot(r2,t2),
            dot(g0,t0)+dot(g1,t1)+dot(g2,t2),dot(b0,t0)+dot(b1,t1)+dot(b2,t2)),0.0f,1.0f);
        return float4(decode(out.r),decode(out.g),decode(out.b),s.a);
    }
}}

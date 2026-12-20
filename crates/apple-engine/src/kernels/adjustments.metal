#include <CoreImage/CoreImage.h>
// The adjustment stack's kernels (NE7 projection L1), compiled once at run time by Core Image.
// Between `to_encoded` and the final render every image holds sRGB-encoded values clamped to
// 0…1 (L21); the formulas are the ones documented in `tonal.rs` and must stay in step with it.
//
// Each section headed by a `kernel:` comment is compiled on its own, between the shared helpers
// above the first section and the closing line (`kernels::sources`): Core Image runs the first
// function of a multi-function string for every kernel it returns (seen on macOS build 25F84),
// so one string must hold one stitchable function.
extern "C" { namespace coreimage {
    float encode(float x) { x=clamp(x,0.0f,1.0f); return x<=0.0031308f ? 12.92f*x : 1.055f*pow(x,1.0f/2.4f)-0.055f; }
    float decode(float x) { x=clamp(x,0.0f,1.0f); return x<=0.04045f ? x/12.92f : pow((x+0.055f)/1.055f,2.4f); }
    float luma(float3 c) { return 0.2126f*c.r+0.7152f*c.g+0.0722f*c.b; }
    // Rust's `rem_euclid` for a positive divisor.
    float rem(float a, float b) { float r=fmod(a,b); return r<0.0f ? r+b : r; }

    // Contrast, brightness, highlights, shadows (t), then the levels (l = black in, white in,
    // floor, ceiling), per channel.
    float tone_one(float x, float4 t, float4 l) {
        x=clamp((x-0.5f)*(1.0f+t.x)+0.5f+0.25f*t.y+t.z*x*x*(1.0f-x)*0.4f+t.w*(1.0f-x)*(1.0f-x)*x*0.4f,0.0f,1.0f);
        return clamp(l.z+clamp((x-l.x)/max(l.y-l.x,0.01f),0.0f,1.0f)*(l.w-l.z),0.0f,1.0f);
    }

    // `params::curve_at`: up to five points, x ascending; a = (x0,x1,x2,x3), b = (x4,y0,y1,y2),
    // c = (y3,y4,count,0); count 0 is the identity.
    float curve(float x, float4 a, float4 b, float4 c) {
        int n=int(c.z);
        if (n==0) { return x; }
        float xs[5]={a.x,a.y,a.z,a.w,b.x};
        float ys[5]={b.y,b.z,b.w,c.x,c.y};
        x=clamp(x,0.0f,1.0f);
        if (x<=xs[0]) { return ys[0]; }
        for (int i=0; i+1<n; i++) {
            if (x<=xs[i+1]) { float t=(x-xs[i])/(xs[i+1]-xs[i]); return ys[i]*(1.0f-t)+ys[i+1]*t; }
        }
        return ys[n-1];
    }

    float3 to_hsl(float3 c) {
        float mx=max(max(c.r,c.g),c.b);
        float mn=min(min(c.r,c.g),c.b);
        float d=mx-mn;
        float l=(mx+mn)/2.0f;
        if (d<1e-7f) { return float3(0.0f,0.0f,l); }
        float sat=d/max(1.0f-abs(2.0f*l-1.0f),1e-7f);
        float h;
        if (mx==c.r) { h=rem((c.g-c.b)/d,6.0f); }
        else if (mx==c.g) { h=(c.b-c.r)/d+2.0f; }
        else { h=(c.r-c.g)/d+4.0f; }
        return float3(h*60.0f,sat,l);
    }
    float3 from_hsl(float h, float s, float l) {
        h=rem(h,360.0f)/60.0f;
        float c=(1.0f-abs(2.0f*l-1.0f))*s;
        float x=c*(1.0f-abs(rem(h,2.0f)-1.0f));
        float m=l-c/2.0f;
        int k=int(h);
        float3 v=k==0 ? float3(c,x,0.0f) : k==1 ? float3(x,c,0.0f) : k==2 ? float3(0.0f,c,x)
            : k==3 ? float3(0.0f,x,c) : k==4 ? float3(x,0.0f,c) : float3(c,0.0f,x);
        return clamp(v+m,0.0f,1.0f);
    }

    // kernel: to_encoded
    // Linear light (the working space) → clamped sRGB-encoded values. `branch` is not read: it
    // keeps the two sides of a masked render distinct graphs (`tonal::apply_stack`).
    [[stitchable]] float4 to_encoded(sample_t s, float branch) {
        return float4(encode(s.r),encode(s.g),encode(s.b),s.a);
    }

    // kernel: local_gain
    // A local layer's exposure (2^EV) and white-balance shift, in linear light.
    [[stitchable]] float4 local_gain(sample_t s, float4 gain) {
        return float4(encode(decode(s.r)*gain.x),encode(decode(s.g)*gain.y),encode(decode(s.b)*gain.z),s.a);
    }

    // kernel: tone_levels
    [[stitchable]] float4 tone_levels(sample_t s, float4 t, float4 l) {
        return float4(tone_one(s.r,t,l),tone_one(s.g,t,l),tone_one(s.b,t,l),s.a);
    }

    // kernel: curves
    // One curve per channel (the same curve thrice for the baseline and the RGB curve).
    [[stitchable]] float4 curves(sample_t s, float4 ra, float4 rb, float4 rc,
        float4 ga, float4 gb, float4 gc, float4 ba, float4 bb, float4 bc) {
        return float4(curve(s.r,ra,rb,rc),curve(s.g,ga,gb,gc),curve(s.b,ba,bb,bc),s.a);
    }

    // kernel: luma_curve
    // The luma curve scales the three channels by after / before.
    [[stitchable]] float4 luma_curve(sample_t s, float4 a, float4 b, float4 c) {
        float before=luma(s.rgb);
        float after=curve(before,a,b,c);
        float3 v=before>1e-7f ? clamp(s.rgb*after/before,0.0f,1.0f) : float3(after);
        return float4(v,s.a);
    }

    // kernel: balance
    // Three-way colour balance: zone weights from luma, each zone's [r,g,b] / 100 · 0.25.
    [[stitchable]] float4 balance(sample_t s, float4 shadows, float4 midtones, float4 highlights) {
        float y=luma(s.rgb);
        float3 w=float3(max(1.0f-2.0f*y,0.0f),max(1.0f-abs(2.0f*y-1.0f),0.0f),max(2.0f*y-1.0f,0.0f));
        float3 v=s.rgb+0.25f*(w.x*shadows.rgb+w.y*midtones.rgb+w.z*highlights.rgb);
        return float4(clamp(v,0.0f,1.0f),s.a);
    }

    // kernel: editor
    // One colour-editor range r = (hue, shift°, saturation, lightness), weighted by
    // `params::hue_range_weight` (60° each side, linear).
    [[stitchable]] float4 editor(sample_t s, float4 r) {
        float3 hsl=to_hsl(s.rgb);
        float w=clamp(1.0f-abs(rem(hsl.x-r.x+540.0f,360.0f)-180.0f)/60.0f,0.0f,1.0f);
        if (w>0.0f && hsl.y>0.0f) {
            return float4(from_hsl(hsl.x+r.y*w,clamp(hsl.y*(1.0f+r.z*w),0.0f,1.0f),
                clamp(hsl.z+0.25f*r.w*w,0.0f,1.0f)),s.a);
        }
        return s;
    }

    // kernel: saturation
    [[stitchable]] float4 saturation(sample_t s, float amount) {
        float y=luma(s.rgb);
        return float4(clamp(y+(s.rgb-y)*(1.0f+amount),0.0f,1.0f),s.a);
    }

    // kernel: blend
    // Subject through the mask, Background through its complement.
    [[stitchable]] float4 blend(sample_t subject, sample_t background, sample_t mask) {
        float w=mask.r;
        return float4(clamp(subject.rgb*w+background.rgb*(1.0f-w),0.0f,1.0f),background.a);
    }

    // kernel: luma_of
    // Sharpening: the luma image, a box sum over translated copies (transparent outside the
    // frame, so alpha counts the share of taps inside it), and the thresholded unsharp step.
    // Core Image also evaluates a colour kernel outside its extent: the luma keeps the input's
    // alpha (1 in the frame, 0 outside), so a tap outside the frame adds nothing.
    [[stitchable]] float4 luma_of(sample_t s) {
        float y=luma(s.rgb);
        return float4(y,y,y,1.0f)*s.a;
    }

    // kernel: box
    [[stitchable]] float4 box(sample_t a0, sample_t a1, sample_t a2, sample_t a3, sample_t a4,
        sample_t a5, sample_t a6, sample_t a7, sample_t a8, sample_t a9, sample_t a10,
        float4 w0, float4 w1, float4 w2) {
        return a0*w0.x+a1*w0.y+a2*w0.z+a3*w0.w+a4*w1.x+a5*w1.y+a6*w1.z+a7*w1.w
            +a8*w2.x+a9*w2.y+a10*w2.z;
    }

    // kernel: sharpen
    [[stitchable]] float4 sharpen(sample_t s, sample_t mean, float amount, float threshold) {
        float y=luma(s.rgb);
        float diff=mean.a>0.0f ? y-mean.r/mean.a : 0.0f;
        if (abs(diff)>threshold) { return float4(clamp(s.rgb+amount*diff,0.0f,1.0f),s.a); }
        return s;
    }

    // kernel: matched
    // MC-ND17 §3: ten terms per channel on the encoded values, clamped 0…1.
    [[stitchable]] float4 matched(sample_t s,
        float4 r0,float4 r1,float4 r2,float4 g0,float4 g1,float4 g2,float4 b0,float4 b1,float4 b2) {
        float3 v=clamp(s.rgb,0.0f,1.0f);
        float4 t0=float4(1.0f,v.r,v.g,v.b);
        float4 t1=float4(v.r*v.r,v.g*v.g,v.b*v.b,v.r*v.g);
        float4 t2=float4(v.r*v.b,v.g*v.b,0.0f,0.0f);
        float3 out=clamp(float3(dot(r0,t0)+dot(r1,t1)+dot(r2,t2),
            dot(g0,t0)+dot(g1,t1)+dot(g2,t2),dot(b0,t0)+dot(b1,t1)+dot(b2,t2)),0.0f,1.0f);
        return float4(out,s.a);
    }

// end of kernels
}}

#version 330 core
precision highp float;
uniform sampler2D uSky;
uniform vec3 uSun, uSunCol, uGround, uCam;
uniform int uStyle; // 0 Klar, 1 Plakat, 2 Beton, 3 Glas
uniform float uSkyGain, uTime, uKind, uFlash;

// The painting covers half the horizon, so it goes round twice. Its last strip fades over
// the first one, which leaves neither a seam nor mirrored clouds.
vec3 skyRow(float az, float y, float lod) {
    const float W = 0.2;
    float t = fract(az) * (0.99 - W);
    vec3 c = textureLod(uSky, vec2(0.005 + t, y), lod).rgb;
    if (t < W) c = mix(textureLod(uSky, vec2(0.995 - W + t, y), lod).rgb, c, smoothstep(0.0, W, t));
    return c;
}
vec3 skyTex(vec3 d, float lod) {
    float az = atan(d.x, d.z) / 3.14159265 + 1.37;
    float el = asin(clamp(d.y, -1.0, 1.0)) / 1.5707963;
    float v = pow(clamp(el, 0.0, 1.0), 0.82);
    vec3 c = skyRow(az, 1.0 - v * 0.96 - 0.012, lod);
    vec3 zen = textureLod(uSky, vec2(0.5, 0.08), 7.0).rgb;
    c = mix(c, zen, smoothstep(0.62, 0.92, el));
    float l = dot(c, vec3(0.3, 0.6, 0.1));
    c *= uSkyGain * (1.0 + 1.5 * l * l);
    c += vec3(0.55, 0.8, 0.85) * uFlash * (0.3 + l);
    vec3 hor = skyRow(az, 0.96, 6.0) * uSkyGain;
    return mix(c, mix(hor, uGround * 0.5, 0.45), smoothstep(0.0, -0.12, d.y));
}
float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
float vnoise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2(1, 0)), f.x), mix(hash21(i + vec2(0, 1)), hash21(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
    float a = 0.5, s = 0.0;
    for (int i = 0; i < 5; i++) {
        s += a * vnoise(p);
        p = mat2(1.6, 1.2, -1.2, 1.6) * p + 7.1;
        a *= 0.5;
    }
    return s;
}

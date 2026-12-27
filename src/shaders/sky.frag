in vec2 vUV;
out vec4 oCol;
uniform mat4 uInvVP;
void main() {
    vec4 q = uInvVP * vec4(vUV * 2.0 - 1.0, 1.0, 1.0);
    vec3 d = normalize(q.xyz / q.w - uCam);
    vec3 c = skyTex(d, uStyle == 0 ? 2.6 : (uStyle == 1 ? 3.4 : 0.0));
    if (uStyle == 1) { // Farbstufen wie im Druck
        float l = dot(c, vec3(0.3, 0.59, 0.11)) + 1e-4;
        float q = pow(l, 0.5) * 7.0;
        float st = floor(q) + smoothstep(0.42, 0.58, fract(q));
        c *= pow(st / 7.0, 2.0) / l;
    }
    float s = max(dot(d, uSun), 0.0);
    float disc = smoothstep(0.99955, 0.9998, s);
    vec3 sc = uSunCol / max(max(uSunCol.r, uSunCol.g), uSunCol.b);
    float amt = uKind == 5.0 ? 0.12 : (uKind == 4.0 ? 0.6 : 1.0);
    c += sc * amt * (disc * 16.0 + pow(s, 900.0) * 2.0 + pow(s, 60.0) * 0.28 + pow(s, 8.0) * 0.10) * smoothstep(-0.03, 0.02, d.y);
    if (uKind == 4.0 && d.y > 0.0) {
        vec2 g = vec2(atan(d.x, d.z), d.y) * 160.0;
        vec2 f = fract(g) - 0.5;
        float h = hash21(floor(g));
        c += vec3(0.8, 0.9, 1.0) * step(0.965, h) * exp(-dot(f, f) * 70.0) * (0.6 + 0.4 * sin(uTime * 3.0 + h * 900.0)) * 1.6 * smoothstep(0.05, 0.35, d.y);
    }
    oCol = vec4(c, 0.0);
}

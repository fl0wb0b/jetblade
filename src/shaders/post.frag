#version 330 core
precision highp float;
in vec2 vUV;
out vec4 oCol;
uniform sampler2D uTex, uBloom;
uniform vec2 uPx;
uniform int uPass, uStyle;
uniform vec3 uFlow; // Tempo, Boost, Windschatten je Ansicht
uniform float uExposure, uTime, uFade, uWarn;

vec3 aces(vec3 x) { return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0); }

// Strahlen mit festen Winkeln. Nur die weiche Hülle wandert, kein
// Zufallswechsel zwischen Bildern. Alle Koordinaten sind viewportlokal.
vec3 airflow(vec3 c, vec2 d) {
    float x = abs(d.x);
    if (x <= 0.275 || (uFlow.x + uFlow.z) <= 0.001) return c;
    float edge = smoothstep(0.275, 0.485, x) * (1.0 - 0.68 * smoothstep(0.29, 0.44, abs(d.y)));
    float slope = d.y / x;
    float ray = slope * 13.0;
    float seed = fract(floor(ray) * 0.618034 + sign(d.x) * 0.23);
    float center = 0.28 + 0.44 * seed;
    float width = clamp(uPx.y * 17.0 / x, 0.035, 0.19);
    float line = 1.0 - smoothstep(0.0, width, abs(fract(ray) - center));
    float cycle = fract(uTime * (1.35 + seed * 0.85) + seed * 8.0);
    float band = 1.0 - smoothstep(0.015, 0.105 + uFlow.y * 0.025, abs(x - (0.13 + cycle * 0.55)));
    float streak = line * band * uFlow.x;
    // Zwei türkisfarbene Strömungsbänder seitlich unter dem Horizont.
    float wave = slope + 0.26 + 0.13 * x + 0.035 * sin(13.0 * x - 5.0 * uTime);
    float wake = 1.0 - smoothstep(0.0, width * 0.32, abs(abs(wave) - 0.075));
    wake *= uFlow.z * (0.76 + 0.24 * sin(29.0 * x - 9.0 * uTime));
    vec3 tint = mix(vec3(0.64, 0.88, 1.0), vec3(1.0, 0.85, 0.55), min(uFlow.y, 1.0));
    c = mix(c, tint, edge * (0.30 * streak + 0.035 * uFlow.y));
    return mix(c, vec3(0.10, 0.98, 0.84), edge * wake * 0.48);
}

void main() {
    if (uPass == 0) { // hell + verkleinern
        vec3 c = vec3(0.0);
        for (int x = 0; x < 2; x++) for (int y = 0; y < 2; y++) {
            vec3 t = min(texture(uTex, vUV + (vec2(x, y) * 2.0 - 1.0) * uPx).rgb, vec3(24.0));
            c += t / (1.0 + max(t.r, max(t.g, t.b))) ;
        }
        c *= 0.25;
        c = c / max(1.0 - max(c.r, max(c.g, c.b)), 0.04);
        float l = max(c.r, max(c.g, c.b));
        oCol = vec4(c * smoothstep(0.85, 2.4, l), 1.0);
    } else if (uPass == 1) { // verkleinern
        vec3 c = texture(uTex, vUV).rgb * 0.2;
        for (int x = 0; x < 2; x++) for (int y = 0; y < 2; y++) c += texture(uTex, vUV + (vec2(x, y) * 2.0 - 1.0) * uPx).rgb * 0.2;
        oCol = vec4(c, 1.0);
    } else if (uPass == 2) { // vergrößern (additiv)
        vec3 c = texture(uTex, vUV).rgb * 0.25;
        for (int x = -1; x <= 1; x += 2) {
            c += texture(uTex, vUV + vec2(x, 0) * uPx).rgb * 0.125 + texture(uTex, vUV + vec2(0, x) * uPx).rgb * 0.125;
            c += texture(uTex, vUV + vec2(x, x) * uPx).rgb * 0.0625 + texture(uTex, vUV + vec2(x, -x) * uPx).rgb * 0.0625;
        }
        oCol = vec4(c * 0.92, 1.0);
    } else {
        vec2 d = vUV - vec2(0.5, 0.52);
        float r = dot(d, d);
        float b = min(uFlow.x, 1.4) * smoothstep(0.055, 0.44, r) * 0.058;
        float j = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
        vec3 c = vec3(0.0);
        float ca = 0.0012 * r * 4.0 + b * 0.05;
        const int N = 9;
        for (int i = 0; i < N; i++) {
            float k = (float(i) + j) / float(N);
            vec2 u = vUV - d * b * k;
            c.r += texture(uTex, u - d * ca).r;
            c.g += texture(uTex, u).g;
            c.b += texture(uTex, u + d * ca).b;
        }
        c = min(c / float(N), vec3(40.0));
        c += texture(uBloom, vUV).rgb * (uStyle == 3 ? 0.16 : (uStyle == 0 ? 0.08 : 0.055));
        if (uStyle == 1) { // Tuschelinie aus Tiefensprüngen
            vec2 w = uPx * 1.5;
            float z = texture(uTex, vUV).a;
            float a1 = texture(uTex, vUV + vec2(w.x, 0)).a, a2 = texture(uTex, vUV - vec2(w.x, 0)).a;
            float b1 = texture(uTex, vUV + vec2(0, w.y)).a, b2 = texture(uTex, vUV - vec2(0, w.y)).a;
            float m = max(z, max(max(a1, a2), max(b1, b2))) + 1e-5;
            float e = max(abs(a1 + a2 - 2.0 * z), abs(b1 + b2 - 2.0 * z)) / m;
            c = mix(c, vec3(0.012, 0.014, 0.022), smoothstep(0.03, 0.09, e) * smoothstep(0.0004, 0.0016, m) * 0.92);
        }
        c *= uExposure * (uStyle == 3 ? 1.0 : (uStyle == 2 ? 0.80 : 0.74));
        c *= 1.0 - (uStyle == 3 ? 0.55 : 0.28) * smoothstep(0.12, 0.62, r);
        c = aces(c);
        float g = dot(c, vec3(0.3, 0.59, 0.11));
        c = mix(vec3(g), c, uStyle == 3 ? 1.10 : (uStyle == 0 ? 1.32 : (uStyle == 1 ? 1.25 : 0.92)));
        c = airflow(c, d);
        c = mix(c, vec3(0.85, 0.08, 0.03), uWarn * smoothstep(0.10, 0.5, r) * 0.55);
        c = pow(max(c, vec3(0.0)), vec3(1.0 / 2.2));
        c += (j - 0.5) / 160.0;
        oCol = vec4(c * uFade, 1.0);
    }
}

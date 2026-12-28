#version 330 core
precision highp float;
in vec2 vUV;
out vec4 oCol;
uniform sampler2D uTex, uBloom;
uniform vec2 uPx;
uniform int uPass, uStyle;
uniform vec3 uFlow; // Tempo, Boost, Windschatten je Ansicht
uniform float uExposure, uTime, uFade, uWarn;
uniform vec2 uProj, uSunAt; // halbe Bildmaße bei Tiefe 1, Sonne in Bildkoordinaten
uniform vec3 uRay;
uniform int uSteps;

// Tiefe steckt als Kehrwert im Alphakanal, 0 = Himmel
vec3 place(vec2 uv) { return vec3((uv * 2.0 - 1.0) * uProj, 1.0) / max(texture(uTex, uv).a, 1e-5); }
float grain(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }

float occlusion() {
    if (texture(uTex, vUV).a < 2e-4) return 1.0;
    vec3 p = place(vUV);
    // kleinere Nachbardifferenz nehmen, sonst entstehen an Kanten falsche Flächen
    vec3 r = place(vUV + vec2(uPx.x, 0.0)) - p, l = p - place(vUV - vec2(uPx.x, 0.0));
    vec3 u = place(vUV + vec2(0.0, uPx.y)) - p, d = p - place(vUV - vec2(0.0, uPx.y));
    vec3 n = cross(abs(u.z) < abs(d.z) ? u : d, abs(r.z) < abs(l.z) ? r : l);
    n /= max(length(n), 1e-6);
    if (dot(n, p) > 0.0) n = -n;
    // Reichweite wächst mit der Entfernung, damit auch ferne Bauten Halt bekommen
    float reach = 1.3 + p.z * 0.02;
    vec2 spread = min(vec2(reach / p.z) / (2.0 * uProj), vec2(0.10));
    float turn = grain(gl_FragCoord.xy) * 6.2831853, sum = 0.0;
    for (int i = 0; i < uSteps; i++) {
        float q = (float(i) + 0.5) / float(uSteps), a = turn + float(i) * 2.3999632;
        vec3 v = place(vUV + vec2(cos(a), sin(a)) * sqrt(q) * spread) - p;
        float len = length(v) + 1e-4;
        sum += max(dot(v, n) / len - 0.12, 0.0) * (1.0 - smoothstep(0.6, 1.6, len / reach));
    }
    float ao = 1.0 - clamp(sum / float(uSteps) * 2.1, 0.0, 0.85);
    return mix(ao, 1.0, smoothstep(500.0, 1500.0, p.z));
}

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
    c = mix(c, tint, edge * (0.50 * streak + 0.05 * uFlow.y));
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
    } else if (uPass == 4) {
        oCol = vec4(occlusion(), 1.0 / max(texture(uTex, vUV).a, 1e-4), 0.0, 1.0);
    } else if (uPass == 5) { // tiefentreu weichzeichnen und auf das Bild multiplizieren
        vec4 here = texture(uTex, vUV);
        float z = 1.0 / max(here.a, 1e-4), sum = 0.0, all = 0.0;
        for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) {
            vec2 s = texture(uBloom, vUV + vec2(x, y) * uPx * 2.0).rg;
            float w = exp(-abs(s.g - z) * 14.0 / z) + 1e-4;
            sum += s.r * w; all += w;
        }
        // Leuchtendes bleibt hell, im Plakat trägt die Linie schon die Tiefe
        float ao = mix(sum / all, 1.0, smoothstep(0.9, 2.2, max(here.r, max(here.g, here.b))));
        oCol = vec4(vec3(uStyle == 1 ? mix(1.0, ao, 0.55) : ao), 1.0);
    } else if (uPass == 6) {
        vec2 go = (uSunAt - vUV) / 28.0;
        go *= min(1.0, 0.75 / max(length(go) * 28.0, 1e-4));
        vec2 at = vUV + go * grain(gl_FragCoord.xy);
        float sum = 0.0, keep = 1.0;
        for (int i = 0; i < 28; i++, at += go) {
            vec2 in01 = step(vec2(0.0), at) * step(at, vec2(1.0));
            vec4 t = textureLod(uTex, at, 0.0);
            float near = 1.0 - smoothstep(0.0, 0.42, length((at - uSunAt) * vec2(uProj.x / uProj.y, 1.0)));
            sum += (t.a < 1e-6 ? 1.0 : 0.0) * near * in01.x * in01.y * keep;
            keep *= 0.955;
        }
        float fall = 1.0 - smoothstep(0.1, 1.1, length((vUV - uSunAt) * vec2(uProj.x / uProj.y, 1.0)));
        oCol = vec4(uRay * sum / 28.0 * fall * 0.55, 1.0);
    } else {
        vec2 d = vUV - vec2(0.5, 0.52);
        float r = dot(d, d);
        float b = min(uFlow.x, 1.4) * smoothstep(0.055, 0.44, r) * 0.072;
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
        c += texture(uBloom, vUV).rgb * (uStyle == 3 ? 0.19 : (uStyle == 0 ? 0.115 : 0.075));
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

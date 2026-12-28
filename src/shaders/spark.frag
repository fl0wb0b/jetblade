#version 330 core
precision highp float;
in vec2 vUV;
in vec4 vC;
flat in ivec2 vK; // Form, Muster
out vec4 o;
uniform float uTime;

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) { return noise(p) * 0.55 + noise(p * 2.1 + 3.7) * 0.3 + noise(p * 4.3 + 9.2) * 0.15; }

void main() {
    vec2 p = vUV;
    float d = dot(p, p), seed = float(vK.y) * 13.7;
    vec3 c = vC.rgb;
    float a = 0.0, cover = 0.0;
    if (vK.x == 0) { // weicher Schein
        a = max(exp(-d * 3.6) - 0.027, 0.0);
    } else if (vK.x == 1) { // Flamme von der Düse (y -1) bis zur Spitze (y 1)
        // Kantenglättung wertet auch knapp außerhalb aus, deshalb begrenzen
        float t = clamp(p.y * 0.5 + 0.5, 0.0, 1.0);
        float n = fbm(vec2(p.x * 1.6 + seed, t * 3.2 - uTime * 9.0));
        float wide = mix(0.62, 0.16, t) * (0.75 + 0.5 * n);
        float x = abs(p.x + (n - 0.5) * 0.5 * t);
        a = (1.0 - smoothstep(wide * 0.15, wide, x)) * pow(1.0 - t, 1.25) * smoothstep(0.0, 0.05, t) * (0.65 + 0.7 * n);
        c = mix(c, c * 0.5 + vec3(max(c.r, max(c.g, c.b))) * 0.7, a * a);
    } else if (vK.x == 2) { // Druckwelle
        float r = sqrt(d);
        float n = 0.75 + 0.5 * noise(vec2(atan(p.y, p.x) * 5.0, r * 3.0));
        a = (exp(-(r - 0.86) * (r - 0.86) * 490.0) + 0.07 * smoothstep(0.35, 0.86, r) * (1.0 - smoothstep(0.86, 0.9, r))) * n;
    } else if (vK.x == 3) { // Rauch
        float n = fbm(p * 1.7 + seed + uTime * 0.25);
        cover = (1.0 - smoothstep(0.25, 1.0, sqrt(d) + (n - 0.5) * 0.9)) * vC.a;
        o = vec4(c * (0.55 + 0.9 * n) * cover, cover);
        return;
    } else if (vK.x == 4) { // Linsenstrich
        a = exp(-abs(p.y) * 34.0) * exp(-abs(p.x) * 3.2) + exp(-d * 26.0);
        a *= 1.0 - smoothstep(0.75, 1.0, max(abs(p.x), abs(p.y)));
    } else { // Düsenfeuer von hinten gesehen: Zungen, die nach außen laufen
        float r = sqrt(d), w = atan(p.y, p.x);
        float n = noise(vec2(w * 2.5 + seed, r * 3.0 - uTime * 11.0)) * 0.6 + noise(vec2(w * 6.0, r * 5.0 - uTime * 17.0)) * 0.4;
        a = exp(-r * 3.4) * (0.55 + 0.9 * n) * (1.0 - smoothstep(0.7, 1.0, r + (n - 0.5) * 0.3));
        c += vec3(max(c.r, max(c.g, c.b))) * exp(-d * 22.0) * 0.8;
    }
    o = vec4(c * a * vC.a, 0.0);
}

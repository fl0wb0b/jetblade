in vec3 vW, vN, vL, vLN, vC;
in vec2 vUV;
flat in float vM;
out vec4 oCol;
uniform sampler2D uRock, uHull, uFacade, uDeck;
uniform sampler2DShadow uShadow, uFarShadow;
uniform mat4 uShadowM, uFarM;
uniform int uFar, uVeil;
uniform float uShell;
uniform vec3 uEdgeL, uEdgeR; // Angriffsrand links und rechts
uniform vec3 uAccA, uAccB;
uniform float uFog, uLamps, uGlowGain, uHurt;
uniform vec4 uGlowP[8];
uniform vec3 uGlowC[8];

// Schatten der stehenden Welt weit um die Ansicht, grober aufgelöst
float farShadow(vec3 n) {
    if (uFar == 0) return 1.0;
    vec3 p = (uFarM * vec4(vW + n * 1.1 + uSun * 0.8, 1.0)).xyz * 0.5 + 0.5;
    vec2 e = abs(p.xy - 0.5);
    float edge = max(e.x, e.y);
    if (edge > 0.5 || p.z > 1.0) return 1.0;
    float s = 0.0;
    for (int x = -1; x <= 1; x++)
        for (int y = -1; y <= 1; y++) s += texture(uFarShadow, vec3(p.xy + vec2(x, y) * 0.8 / 2048.0, p.z - 0.0003));
    return mix(s / 9.0, 1.0, smoothstep(0.4, 0.5, edge));
}
float shadow(vec3 n) {
    vec4 q = uShadowM * vec4(vW + n * 0.12, 1.0);
    vec3 p = q.xyz * 0.5 + 0.5;
    vec2 e = abs(p.xy - 0.5);
    float edge = max(e.x, e.y);
    if (edge > 0.5 || p.z > 1.0) return farShadow(n);
    float s = 0.0;
    for (int x = -1; x <= 1; x++)
        for (int y = -1; y <= 1; y++) s += texture(uShadow, vec3(p.xy + vec2(x, y) / 2048.0, p.z - 0.0007));
    return edge < 0.4 ? s / 9.0 : mix(s / 9.0, farShadow(n), smoothstep(0.4, 0.5, edge));
}
vec3 tri(sampler2D t, vec3 p, vec3 n, float s) {
    vec3 w = pow(abs(n), vec3(4.0));
    w /= w.x + w.y + w.z;
    return texture(t, p.zy * s).rgb * w.x + texture(t, p.xz * s).rgb * w.y + texture(t, p.xy * s).rgb * w.z;
}
// Gesteinsschichten: breite Bänke, darin dünne Lagen, leicht verworfen
float strata(vec3 p) {
    float y = p.y + 5.0 * vnoise(p.xz * 0.018) + 0.8 * vnoise(p.xz * 0.15);
    float bank = vnoise(vec2(y * 0.085, 3.7)), thin = vnoise(vec2(y * 0.75, 9.1));
    return mix(0.62, 1.22, smoothstep(0.25, 0.75, bank)) * (0.86 + 0.28 * thin);
}
float band(float x, float c, float w) { float f = fwidth(x) + 1e-4; return 1.0 - smoothstep(w, w + f, abs(x - c)); }

void main() {
    int m = int(vM + 0.5);
    vec3 n = normalize(vN), v = normalize(uCam - vW);
    float dist = length(uCam - vW);
    // Gleiter direkt vor der Kamera werden gerastert durchsichtig, damit die Bahn sichtbar bleibt
    if (uVeil == 1 && smoothstep(3.0, 7.0, dist) < fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))))) discard;
    if (m != 6 && m != 10 && dot(n, v) < 0.0 && m != 4) n = -n;
    // Angriffsrand: je Seite, zur Mitte hin auslaufend
    vec3 edge = uEdgeR * smoothstep(0.1, 1.3, vL.x) + uEdgeL * smoothstep(0.1, 1.3, -vL.x);
    float grazing = 1.0 - max(dot(n, v), 0.0);
    if (uShell > 0.0) {
        // außen am hellsten, damit ein klarer Saum um die Kontur steht
        float veil = pow(grazing, 2.4) / (0.5 + 0.5 * uShell);
        float flow = 0.8 + 0.3 * sin(vL.z * 3.0 + uTime * 26.0);
        // Deckt halb und leuchtet: So bleibt die Farbe auch vor hellem Sand satt
        float a = clamp(veil * flow * 0.6, 0.0, 1.0) * clamp(max(edge.r, max(edge.g, edge.b)) * 0.4, 0.0, 1.0);
        oCol = vec4(edge * a * 0.42, a * 0.55);
        return;
    }
    vec3 alb = max(vC, vec3(0.0)), emi = vec3(0.0);
    float rough = 0.5, metal = 0.0, coat = 0.0, sss = 0.0;

    if (m == 0) {
        vec3 t = tri(uHull, vL, vLN, 0.42);
        if (uStyle == 0) t = mix(vec3(0.74), tri(uHull, vL, vLN, 0.2), 0.55);
        if (uStyle == 1) t = tri(uHull, vL, vLN, 0.22);
        alb *= mix(vec3(1.0), t * 1.35, 0.8);
        rough = uStyle == 2 ? 0.55 : 0.42; coat = uStyle == 2 ? 0.35 : 1.0;
    } else if (m == 1) {
        alb *= tri(uHull, vW * 0.5, n, 0.22) * 1.3;
        rough = 0.38; metal = 0.75;
        if (uStyle != 3) { metal = 0.0; rough = 0.7; alb *= uStyle == 0 ? 1.9 : 1.4; }
    } else if (m == 2) {
        rough = 0.05; coat = 1.6;
    } else if (m == 3) {
        // negative Farbe = Akzentfarbe der Strecke
        vec3 c = vC.x < 0.0 ? uAccA * (-vC.x) * 2.6 : vC;
        emi = c * uGlowGain;
        alb = vec3(0.02);
    } else if (m == 4) {
        vec3 t = tri(uRock, vW, n, 0.022), t2 = tri(uRock, vW, n, 0.11);
        if (uStyle < 2) t2 = vec3(0.5);
        alb *= t * (0.5 + t2) * 2.1;
        rough = 0.85;
        if (uKind == 2.0) {
            float inside = pow(max(dot(n, v), 0.0), 1.5), vein = smoothstep(0.55, 0.75, vnoise(vec2(vW.y * 0.09, vW.x * 0.12 + vW.z * 0.1)));
            rough = 0.16; coat = uStyle == 3 ? 1.0 : 0.6; sss = 0.22;
            alb = mix(vec3(0.40, 0.68, 0.82), alb * vec3(0.22, 0.52, 0.85), 0.3 + 0.6 * inside) * (1.0 - 0.35 * vein);
            alb = mix(alb, vec3(0.80, 0.90, 1.0), smoothstep(0.45, 0.9, n.y));
            emi = vec3(0.10, 0.42, 0.52) * pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.35;
        }
        else if (uKind == 0.0) alb = mix(alb, vec3(0.42, 0.46, 0.2), smoothstep(0.6, 0.9, n.y) * 0.75);
        else if (uKind == 3.0) alb *= strata(vW);
    } else if (m == 5) {
        vec2 q = abs(n.x) > abs(n.z) ? vec2(vW.z, vW.y) : vec2(vW.x, vW.y);
        vec3 t = abs(n.y) > 0.5 ? vec3(0.06) : texture(uFacade, vec2(q.x, -q.y) / 46.0).rgb;
        float lit = uStyle == 3 ? smoothstep(0.35, 0.7, dot(t, vec3(0.333))) : smoothstep(0.10, 0.26, t.r - t.b);
        float id = hash21(floor(vec2(q.x, q.y) / 46.0) + floor(vC.xy * 91.0));
        vec3 wall = uStyle == 3 ? alb * (0.55 + 3.0 * t) : (uStyle == 1 ? alb * (0.35 + 3.2 * t) : mix(alb, vec3(dot(alb, vec3(0.333))), uStyle == 2 ? 0.45 : 0.0) * (0.12 + 1.5 * t));
        alb = mix(wall, vec3(0.05, 0.07, 0.08), lit);
        emi = lit * vec3(1.0, 0.68, 0.36) * uLamps * (0.35 + 0.9 * id);
        rough = mix(0.6, 0.12, lit); coat = 0.5 * lit + 0.15;
        alb *= mix(0.6, 1.0, smoothstep(-6.0, 55.0, vW.y));
    } else if (m == 6) {
        float s = smoothstep(0.55, 0.86, n.y);
        vec3 r = tri(uRock, vW, n, 0.012) * (0.5 + (uStyle < 2 ? vec3(0.45) : tri(uRock, vW, n, 0.07)));
        float f = fbm(vW.xz * 0.012);
        rough = 0.9;
        if (uKind == 2.0) { alb = mix(r * vec3(0.75, 0.9, 1.15), vec3(0.86, 0.92, 1.0) * (0.85 + 0.2 * f), s); rough = mix(0.7, 0.45, s); }
        else if (uKind == 3.0) {
            float ripple = sin(vW.x * 0.35 + vW.z * 0.2 + f * 22.0) * 0.06;
            alb = mix(r * vC * 2.6 * strata(vW), vec3(0.80, 0.45, 0.23) * (0.8 + 0.4 * f + ripple), s);
        } else if (uKind == 1.0 || uKind == 6.0) {
            vec3 sand = vec3(0.86, 0.74, 0.54), green = vec3(0.16, 0.38, 0.17) * (0.6 + f);
            alb = mix(r, mix(sand, green, smoothstep(5.0, 16.0, vW.y + f * 8.0)), s);
        } else {
            alb = vec3(0.07, 0.08, 0.09) * (0.6 + r * 1.2);
            rough = 0.45;
            vec2 g = fract(vW.xz / 34.0) - 0.5;
            float on = step(0.72, hash21(floor(vW.xz / 34.0)));
            emi = vec3(1.0, 0.6, 0.25) * on * exp(-dot(g, g) * 900.0) * 6.0 * step(1.0, vW.y);
        }
    } else if (m == 7 || m == 12) {
        float hw = vC.x, cl = vC.y, x = vUV.x, s = vUV.y;
        if (cl > 0.93) {
            // Röhre: Fensterfelder
            float wx = abs(fract(x / (hw * 0.25) + 0.5) - 0.5), ws = abs(fract(s / 24.0) - 0.5);
            if (abs(x) > hw * 0.36 && wx > 0.07 && ws < 0.40) discard;
        }
        if (m == 12) { alb = vec3(0.15, 0.18, 0.19) * tri(uHull, vW, n, 0.1) * 1.4; rough = 0.45; metal = 0.6;
            float rib = band(fract(s / 24.0), 0.5, 0.05); emi = uAccB * rib * 0.35 * uGlowGain * step(abs(cl), 0.3); }
        else {
            vec3 t = texture(uDeck, vec2(x / 15.0, s / 15.0)).rgb;
            float fine = texture(uDeck, vec2(x / 4.0, s / 34.0)).g;
            alb = t * 1.7 + vec3(0.012, 0.016, 0.018);
            if (uKind == 3.0) alb += vec3(0.035, 0.018, 0.008);
            rough = 0.13 + 0.5 * fine;
            coat = 0.85;
            float seam = band(fract(s / 16.0) * 16.0, 8.0, 0.07);
            alb *= 1.0 - 0.7 * seam;
            float open = step(abs(cl), 0.9);
            float e = band(abs(x), hw - 1.0, 0.16) * open;
            float e2 = band(abs(x), hw - 1.9, 0.05) * open;
            vec3 ec = vC.z > 0.5 ? uAccA : vec3(1.0, 0.08, 0.03) * (0.6 + 0.8 * step(0.5, fract(s / 8.0 - uTime * 1.5)));
            emi += ec * (e * 2.6 + e2 * 1.2);
            float dash = band(abs(x), hw * 0.34, 0.07) * step(0.55, fract(s / 18.0));
            emi += uAccB * dash * 0.9;
            // Richtungswinkel
            float cv = fract((s - abs(x) * 0.9) / 110.0) * 110.0;
            emi += uAccB * 0.55 * step(cv, 1.3) * step(abs(x), hw * 0.3);
            emi += uAccB * 0.35 * step(abs(cv - 3.2), 0.5) * step(abs(x), hw * 0.3);
            if (abs(cl) > 0.6) emi += uAccA * 1.3 * band(fract(s / 48.0) * 48.0, 24.0, 0.22);
            if (uStyle != 3) {
                // Lackierte statt spiegelnder Fahrbahn
                float ax = abs(x), sh1 = step(hw - 3.4, ax) * open, cb = step(hw - 1.3, ax) * open;
                float seg = step(0.5, fract(s / 96.0)), chk = step(0.5, fract(s / 12.0));
                float mid = band(ax, hw * 0.34, 0.16) * step(0.5, fract(s / 18.0));
                float arrow = step(cv, 2.2) * step(ax, hw * 0.3);
                vec3 la = uAccA / max(uAccA.r, max(uAccA.g, uAccA.b)), lb = uAccB / max(uAccB.r, max(uAccB.g, uAccB.b));
                coat = 0.0; rough = 0.85;
                if (uStyle == 0) {
                    vec3 base = uKind == 0.0 ? vec3(0.30, 0.33, 0.42) : uKind == 1.0 ? vec3(0.36, 0.41, 0.50) : uKind == 2.0 ? vec3(0.27, 0.36, 0.52) : uKind == 3.0 ? vec3(0.42, 0.37, 0.36) : uKind == 4.0 ? vec3(0.20, 0.24, 0.36) : uKind == 6.0 ? vec3(0.42, 0.46, 0.54) : vec3(0.27, 0.32, 0.36);
                    // Verlegte Platten mit eigener Tönung, Fugen, Schleifspuren in Fahrtrichtung
                    float lane = floor(x / (hw * 0.34) + 0.5), row = (s + 6.0 * mod(lane, 2.0)) / 12.0;
                    float tone = hash21(vec2(lane + 40.0, floor(row)) + 0.5);
                    float wide = fwidth(s), near = 1.0 - smoothstep(0.06, 0.7, wide);
                    float gap = max(band(fract(row) * 12.0, 6.0, 0.045), band(abs(fract(x / (hw * 0.34)) - 0.5) * hw * 0.34, 0.0, 0.035)) * (1.0 - smoothstep(0.1, 0.9, wide));
                    float wear = vnoise(vec2(x * 1.3, s * 0.035)) * vnoise(vec2(x * 5.0, s * 0.09) + 7.0);
                    float grit = mix(0.5, vnoise(vec2(x, s) * 9.0) * 0.6 + vnoise(vec2(x, s) * 31.0) * 0.4, near);
                    alb = base * (0.55 + 0.9 * texture(uDeck, vec2(x, s) / 24.0).g) * (0.88 + 0.14 * seg);
                    alb *= (0.90 + 0.17 * tone) * (0.86 + 0.28 * grit) * (1.0 - 0.42 * smoothstep(0.18, 0.55, wear)) * (1.0 - 0.62 * gap);
                    // Glatter Belag: spiegelt flach gesehen Himmel und Lichter
                    rough = 0.42 + 0.3 * grit + 0.2 * gap; coat = 0.6 * (1.0 - 0.6 * gap);
                    alb = mix(alb, mix(lb * 0.55, vec3(0.85), 0.12), sh1 * 0.85);
                    alb = mix(alb, mix(vec3(0.88), la * 0.75, chk), cb);
                    alb = mix(alb, vec3(0.9), max(mid, arrow * 0.8));
                } else if (uStyle == 1) {
                    vec3 base = mix(uGround, vec3(0.22, 0.23, 0.28), 0.7);
                    alb = base * (0.4 + 3.0 * texture(uDeck, vec2(x, s) / 28.0).g) * (0.8 + 0.4 * seg);
                    alb = mix(alb, la * 0.8, sh1);
                    alb = mix(alb, mix(vec3(0.03), vec3(0.92, 0.88, 0.78), chk), cb);
                    alb = mix(alb, vec3(0.95, 0.9, 0.78), max(mid, arrow));
                } else {
                    vec3 tx = texture(uDeck, vec2(x, s) / 11.0).rgb, tb = texture(uDeck, vec2(x, s) / 47.0).rgb;
                    alb = tx * (0.5 + 5.0 * tb.g) * 0.8 + 0.012;
                    float worn = smoothstep(0.25, 0.6, vnoise(vec2(x, s) * 1.7)) * 0.4 + 0.6;
                    alb = mix(alb, mix(vec3(0.62), vec3(0.50, 0.05, 0.03), chk) * worn, cb);
                    alb = mix(alb, vec3(0.62) * worn, max(max(mid, arrow * 0.7), band(ax, hw - 1.75, 0.12) * open));
                    rough = 0.72;
                }
                emi = vC.z > 0.5 ? vec3(0.0) : ec * e * 2.6;
                // Leuchtband der Bande spiegelt sich im Randstreifen
                if (uStyle == 0) emi += uAccA * vC.z * open * exp((ax - hw) * 0.8) * (uKind == 4.0 ? 0.24 : 0.13);
                if (abs(cl) > 0.6) emi += uAccA * 0.5 * band(fract(s / 48.0) * 48.0, 24.0, 0.22);
            }
            // Startfeld
            if (s > 2.0 && s < 8.0) { float c = mod(floor(x / 1.5) + floor(s / 1.5), 2.0); alb = mix(vec3(0.02), vec3(0.9), c); emi = vec3(0.25) * c * (uStyle == 3 ? 1.0 : 0.0); rough = 0.3; }
        }
    } else if (m == 8) {
        float x = vUV.x, s = vUV.y, hw = vC.y, len = vC.z;
        int k = int(vC.x + 0.5);
        float rim = max(band(abs(x) * hw, hw - 0.2, 0.12), max(band(s, 0.2, 0.15), band(s, len - 0.2, 0.15)));
        rough = 0.25; coat = 0.6;
        if (k == 0) {
            float c = fract((s - abs(x) * hw * 0.8) / 5.2 - uTime * 3.2);
            float a = smoothstep(0.45, 0.62, c) * (1.0 - smoothstep(0.9, 1.0, c));
            alb = vec3(0.05, 0.03, 0.02);
            emi = vec3(1.0, 0.42, 0.06) * (a * 4.2 + rim * 3.0 + 0.12);
        } else if (k == 1) {
            float c = 0.5 + 0.5 * sin(s * 0.5 - uTime * 12.0);
            float g = band(fract(x * 3.0), 0.5, 0.08);
            alb = vec3(0.02, 0.05, 0.04);
            emi = vec3(0.12, 1.0, 0.62) * (0.35 + 0.8 * c * c + rim * 2.2 + g * 0.9);
        } else if (k == 4) {
            float c = fract((s + abs(x) * hw * 0.6) / 4.0 - uTime * 2.0);
            alb = mix(vec3(0.06, 0.07, 0.09), vec3(0.85, 0.80, 0.25), step(0.5, c));
            emi = vec3(1.0, 0.85, 0.2) * (step(0.5, c) * 0.8 + rim * 2.0);
            rough = 0.6; coat = 0.0;
        } else if (k == 2) {
            vec3 r = texture(uRock, vec2(x * hw, s) * 0.11).rgb;
            alb = r * vec3(0.55, 0.42, 0.33) * (1.0 - smoothstep(0.75, 1.0, abs(x)) * 0.3);
            rough = 0.95; coat = 0.0;
        } else {
            float f = fbm(vec2(x * hw, s) * 0.35);
            alb = vec3(0.55, 0.75, 0.85) * (0.35 + 0.5 * f);
            rough = 0.03; coat = 1.5;
        }
        if (k == 2 || k == 3) {
            float a = smoothstep(1.0, 0.8, abs(x) + 0.18 * vnoise(vW.xz * 0.6)) * smoothstep(0.0, 5.0, s) * smoothstep(0.0, 5.0, len - s);
            if (a < 0.35) discard;
        }
    } else if (m == 9) {
        vec2 p = vW.xz;
        float a = exp(-dist * 0.0012);
        float h1 = vnoise(p * 0.07 + uTime * 0.6), h2 = vnoise(p * 0.19 - uTime * 0.8), hx = vnoise((p + vec2(0.7, 0)) * 0.07 + uTime * 0.6), hz = vnoise((p + vec2(0, 0.7)) * 0.07 + uTime * 0.6);
        n = normalize(vec3((h1 - hx) * 2.6 * a + (h2 - 0.5) * 0.10 * a, 1.0, (h1 - hz) * 2.6 * a + (vnoise(p * 0.21 + 9.0 + uTime) - 0.5) * 0.10 * a));
        alb = vC * 0.6; rough = 0.06 + 0.1 * (1.0 - a); coat = 1.0;
        if (uKind == 6.0) {
            // offenes Meer: lange Dünung, helle Untiefen, Schaumkronen
            float sw = fbm(p * 0.0045 + vec2(uTime * 0.02, 0.0));
            float d1 = vnoise(p * vec2(0.020, 0.008) + vec2(uTime * 0.25, uTime * 0.1)), d2 = vnoise(p * vec2(0.020, 0.008) + vec2(uTime * 0.25 + 0.02, uTime * 0.1));
            n = normalize(n + vec3((d1 - d2) * 9.0, 0.0, 0.0));
            alb = mix(vec3(0.004, 0.055, 0.21), vec3(0.01, 0.24, 0.42), smoothstep(0.35, 0.75, sw));
            float cr = vnoise(p * vec2(0.05, 0.16) + vec2(uTime * 0.5, 0.0)) * vnoise(p * vec2(0.13, 0.35) - vec2(uTime * 0.3, 0.0));
            float foam = smoothstep(0.42, 0.62, cr * (0.75 + 0.5 * d1)) * exp(-dist * 0.0007);
            alb = mix(alb, vec3(0.85, 0.93, 0.97), foam);
            rough = mix(0.09, 0.7, foam); coat = 0.75 * (1.0 - foam);
        }
    } else if (m == 10) {
        float f = fbm(vW.xz * 0.006 + uTime * 0.01), f2 = fbm(vW.xz * 0.025 - uTime * 0.02);
        n = normalize(n + vec3(f2 - 0.5, 0.0, f - 0.5) * 0.9);
        vec3 lo = skyTex(vec3(n.x, 0.15, n.z), 6.0), hi = skyTex(vec3(0.0, 0.9, 0.1), 7.0);
        float l = clamp(dot(n, uSun) * 0.6 + 0.4, 0.0, 1.0);
        float d = smoothstep(-110.0, 20.0, vW.y + 50.0 * (f2 - 0.5));
        vec3 c = mix(uGround * 0.35, lo * 0.55 + hi * 0.35, d) + uSunCol * l * l * d * (uKind == 5.0 ? 0.12 : 0.17);
        c += vec3(0.6, 0.85, 0.9) * uFlash * f * 1.5;
        vec3 dirv = -v;
        float fg = 1.0 - exp(-dist * uFog * 1.4);
        oCol = vec4(mix(c, skyTex(normalize(vec3(dirv.x, 0.02, dirv.z)), 5.0), fg), gl_FragCoord.w);
        return;
    } else if (m == 11) {
        float s = vC.x, x = vUV.x * 3.0 * s - uTime * 2.6, y = abs(vUV.y - 0.5) * 1.1;
        float c = step(0.5, fract(x + y));
        float rim = step(0.94, max(abs(vUV.x - 0.5) * 2.0, abs(vUV.y - 0.5) * 2.0));
        alb = vec3(0.02);
        emi = uAccA * (c * 2.8 + rim * 1.5) + 0.02;
    }

    if (uStyle != 3) emi *= m == 3 ? (uStyle == 2 ? 0.45 : 0.6) : 0.75;
    // Beleuchtung
    vec3 l = uSun, h = normalize(l + v);
    float nl = max(dot(n, l), 0.0), nv = max(dot(n, v), 0.02), nh = max(dot(n, h), 0.0), vh = max(dot(v, h), 0.0);
    float sh = (nl > 0.0 || sss > 0.0) ? shadow(n) : 0.0;
    if (uStyle == 1) { nl = 0.9 * smoothstep(0.10, 0.14, nl) * (0.6 + 0.4 * smoothstep(0.55, 0.59, nl)); sh = smoothstep(0.4, 0.6, sh); }
    float refl = uStyle == 3 ? 1.0 : (uStyle == 0 ? 0.32 : (uStyle == 1 ? 0.10 : 0.45));
    if (m == 2 || m == 9) refl = max(refl, 0.55);
    vec3 f0 = mix(vec3(0.04), alb, metal);
    float a2 = pow(max(rough, 0.05), 4.0);
    float dg = a2 / (3.14159 * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0));
    vec3 fr = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0);
    vec3 spec = fr * dg * 0.25 / max(0.15, mix(nl, 1.0, 0.4) * nv + 0.1);
    vec3 up = skyTex(normalize(n + vec3(0.0, 0.35, 0.0)), 7.5);
    vec3 amb = mix(uGround * 0.35, up, 0.5 + 0.5 * n.y) * 0.85;
    vec3 dif = alb * (1.0 - metal);
    vec3 col = dif * (uSunCol * nl * sh * 0.42 + amb) + spec * uSunCol * nl * sh * refl;
    if (sss > 0.0) col += alb * uSunCol * sss * pow(clamp(dot(-v, l) * 0.5 + 0.5, 0.0, 1.0), 3.0);
    // Umgebungsspiegelung
    vec3 r = reflect(-v, n);
    float fen = pow(1.0 - nv, 5.0);
    vec3 env = skyTex(r, rough * 9.0);
    col += env * (f0 + (max(vec3(1.0 - rough), f0) - f0) * fen) * (metal > 0.0 ? 1.0 : 0.6) * refl;
    if (coat > 0.0) {
        vec3 cr = skyTex(r, m == 7 ? 1.5 + rough * 4.0 : 1.0);
        col += cr * (0.045 + 0.75 * fen) * coat * refl;
        float cd = 0.0016 / (3.14159 * pow(nh * nh * (0.0016 - 1.0) + 1.0, 2.0));
        col += uSunCol * min(cd, 40.0) * 0.012 * coat * nl * sh;
    }
    // Triebwerkslicht
    for (int i = 0; i < 8; i++) {
        vec3 d = uGlowP[i].xyz - vW;
        float q = dot(d, d);
        vec3 ld = d / sqrt(q + 0.01);
        // Sättigung, sonst wird die Bahn unter mehreren Triebwerken weiß
        float att = min(uGlowP[i].w / (1.0 + q * 0.16), 2.6) * (uStyle == 3 ? 1.0 : 0.6);
        if (m == 0 || m == 2) att *= 0.10;
        col += uGlowC[i] * att * (alb * max(dot(n, ld), 0.0) * 0.8 + pow(max(dot(r, ld), 0.0), mix(60.0, 6.0, rough)) * coat * 0.9);
    }
    col += emi;
    {
        float rim = clamp(0.9 * smoothstep(0.45, 0.95, abs(vLN.x)) + 1.2 * pow(grazing, 2.0), 0.0, 1.0) * clamp(length(edge) * 0.3, 0.0, 1.0);
        col = mix(col, edge * 0.55, rim * 0.7);
    }
    if (uHurt < 0.0) { // Geistgleiter
        if (mod(floor(gl_FragCoord.x * 0.5) + floor(gl_FragCoord.y * 0.5), 2.0) < 1.0) discard;
        col = vec3(0.2, 1.0, 0.75) * (0.18 + 1.6 * fen);
    }
    if (uHurt > 0.0 && m == 0) col = mix(col, vec3(0.7, 0.22, 0.1), uHurt * 0.25);

    float fg = 1.0 - exp(-dist * uFog * (1.0 + 0.8 * exp(-max(vW.y, 0.0) * 0.012)));
    vec3 fd = -v;
    vec3 fc = skyTex(normalize(vec3(fd.x, max(fd.y, 0.025), fd.z)), 5.0) + uSunCol * 0.10 * pow(max(dot(fd, uSun), 0.0), 8.0);
    col = mix(col, fc, clamp(fg, 0.0, 1.0));
    oCol = vec4(max(col, vec3(0.0)), gl_FragCoord.w);
}

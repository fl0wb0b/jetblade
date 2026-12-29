#version 330 core
layout(location = 0) in vec3 aP;
layout(location = 1) in vec3 aN;
layout(location = 2) in vec2 aUV;
layout(location = 3) in vec3 aC;
layout(location = 4) in float aM;
uniform mat4 uVP, uModel;
uniform float uShell; // Lage der Leuchthülle, 0 = Rumpf selbst
out vec3 vW, vN, vL, vLN, vC;
out vec2 vUV;
flat out float vM;
void main() {
    vec4 w = uModel * vec4(aP + aN * uShell * 0.055, 1.0);
    vW = w.xyz;
    vN = mat3(uModel) * aN;
    vL = aP;
    vLN = aN;
    vC = aC;
    vUV = aUV;
    vM = aM;
    gl_Position = uVP * w;
}

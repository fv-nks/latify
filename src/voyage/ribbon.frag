in vec3 vColor;
in float vSide;
out vec4 color;
void main() {
    float d = vSide * 2.2;
    color = vec4(vColor * (exp(-d * d * 2.2) + 0.10 * (1.0 - vSide * vSide)), 1.0);
}

// How full of light the picture is, on a sheet of one point that follows it
// slowly, as an eye does: a beat still gets through.
uniform sampler2D uGlow4;
flat out float vFull;
void main() {
    vec2 uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0);
    vFull = 0.0;
    for (int i = 0; i < 40; i++) {
        vec3 c = textureLod(uGlow4, (vec2(i % 8, i / 8) + 0.5) / vec2(8.0, 5.0), 0.0).rgb;
        vFull += min(dot(c, vec3(0.30, 0.50, 0.20)), 3.0);
    }
    vFull /= 40.0;
}

// From one design to the next: the new one opens like spilled ink.
uniform sampler2D uOne, uTwo;
uniform float uMorph;
in vec2 uv;
out vec4 color;
void main() {
    vec2 size = vec2(uAspect, 1.0);
    vec2 p = (uv - 0.5) * size;
    float n = 0.55 * cloud(p * 2.6 + uSeed * 9.0) + 0.45 * (0.20 + 0.70 * length(p - vec2(0.62, -0.30)));
    float edge = mix(-0.35, 1.25, uMorph);
    float open = smoothstep(edge + 0.22, edge - 0.10, n);
    float rim = open * (1.0 - open) * 4.0;
    vec2 push = normalize(p + 1e-4) * rim * 0.035 / size;
    vec3 c = mix(texture(uOne, uv + push).rgb, texture(uTwo, uv - push).rgb, open);
    color = vec4(c * (1.0 + 0.9 * rim), 1.0);
}

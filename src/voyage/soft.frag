// One step of a wide, soft blur: half the size each time.
uniform sampler2D uFrom, uToo;
uniform vec2 uTexel;
uniform float uMixed;
in vec2 uv;
out vec4 color;
void main() {
    vec3 c = texture(uFrom, uv).rgb * 4.0;
    for (int i = 0; i < 4; i++) {
        vec2 o = vec2(i & 1, i >> 1) * 2.0 - 1.0;
        c += texture(uFrom, uv + o * uTexel).rgb * 2.0;
        c += texture(uFrom, uv + (i < 2 ? vec2(o.x, 0.0) : vec2(0.0, o.x)) * 2.0 * uTexel).rgb;
    }
    c /= 16.0;
    // The first step may start from the trails instead of the design.
    if (uMixed > 0.0) c = mix(c, texture(uToo, uv).rgb, uMixed);
    color = vec4(c, 1.0);
}

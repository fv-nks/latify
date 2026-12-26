// What a real lens and a real room add to a sculpted design: things near and
// far from where it is focused go soft, and corners get no light.
// The scene brings how far each point is in its fourth part, 0 where nothing is.
uniform sampler2D uSharp;
uniform vec2 uTexel;
uniform float uFocus;
in vec2 uv;
out vec4 color;
float soft(float depth) { return depth <= 0.0 ? 8.0 : clamp(abs(1.0 / uFocus - 1.0 / depth) * uFocus * 9.0 - 0.8, 0.0, 8.0) * uPixels / 540.0; }
void main() {
    vec4 here = texture(uSharp, uv);
    float turn = hash(gl_FragCoord.xy) * TAU, dark = 0.0;
    if (here.a > 0.0) {
        // The creases: who stands closer than this point, near it.
        float wide = 0.085 / here.a;
        for (int i = 0; i < 9; i++) {
            float a = float(i) * 2.399963 + turn, r = wide * sqrt((float(i) + 0.5) / 9.0);
            vec2 o = r * vec2(cos(a) / uAspect, sin(a));
            float one = texture(uSharp, uv + o).a, two = texture(uSharp, uv - o).a;
            // Both sides together, so a slope is no crease.
            float d = (max(here.a - (one > 0.0 ? one : 99.0), -0.35) + max(here.a - (two > 0.0 ? two : 99.0), -0.35));
            dark += smoothstep(0.012, 0.16, d) * smoothstep(1.6, 0.5, d);
        }
        dark /= 9.0;
    }
    float own = soft(here.a);
    vec3 sum = here.rgb;
    float all = 1.0;
    for (int i = 0; i < 20; i++) {
        float a = float(i) * 2.399963 + turn * 0.16, r = 8.0 * uPixels / 540.0 * sqrt((float(i) + 0.5) / 20.0);
        vec4 there = texture(uSharp, uv + r * vec2(cos(a), sin(a)) * uTexel);
        float s = soft(there.a);
        // What is behind does not spill over what is in focus before it.
        if (there.a <= 0.0 || (here.a > 0.0 && there.a > here.a)) s = min(s, own * 1.5);
        float w = smoothstep(r - 1.0, r + 1.0, s) / max(s * s, 1.0) * max(own * own, 1.0);
        w = min(w, 4.0);
        sum += min(there.rgb, vec3(6.0)) * w;
        all += w;
    }
    color = vec4(sum / all * (1.0 - 0.80 * dark), 1.0);
}

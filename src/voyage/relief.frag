// Gives a flat design a body: what is bright stands out, takes the light from
// one side and throws a shadow to the other.
uniform sampler2D uSheet;
uniform float uDeep;
in vec2 uv;
out vec4 color;
float high(vec2 at) { return min(sqrt(dot(max(texture(uSheet, at).rgb, 0.0), vec3(0.30, 0.45, 0.25))), 1.3); }
void main() {
    vec2 px = vec2(1.0 / uAspect, 1.0) * 0.5 / uPixels;
    float one = uPixels / 540.0;
    vec3 c = texture(uSheet, uv).rgb;
    vec2 g = vec2(0.0);
    // The slope at three sizes: the skin, the fold and the body under it.
    for (int i = 0; i < 3; i++) {
        float r = (i == 0 ? 1.3 : i == 1 ? 4.0 : 11.0) * one;
        vec2 d = r * px;
        vec2 s = vec2(high(uv + vec2(d.x, 0.0)) - high(uv - vec2(d.x, 0.0)), high(uv + vec2(0.0, d.y)) - high(uv - vec2(0.0, d.y)));
        g += s * (i == 0 ? 1.1 : i == 1 ? 1.5 : 1.7);
    }
    vec3 n = normalize(vec3(-g * 1.5 * uDeep, 1.0)), sun = normalize(vec3(-0.55, 0.62, 0.62));
    float here = high(uv), dark = 0.0, turn = hash(gl_FragCoord.xy);
    for (int i = 0; i < 9; i++) {
        float far = (float(i) + turn) * 3.6 * one;
        dark = max(dark, (high(uv + normalize(sun.xy) * far * px) - here - far / one * 0.013) * (1.0 - float(i) / 9.0));
    }
    float shade = 1.0 - 0.75 * smoothstep(0.02, 0.30, dark);
    vec3 r = reflect(vec3(0.0, 0.0, -1.0), n), h = normalize(sun + vec3(0.0, 0.0, 1.0));
    float lamp = smoothstep(0.30, 0.0, abs(r.y - 0.45 - 0.25 * r.x)) * smoothstep(-0.6, 0.4, -r.x + 0.3);
    float shine = pow(max(dot(n, h), 0.0), 90.0) * 1.6 * shade + 0.22 * lamp * smoothstep(0.02, 0.25, length(g));
    vec3 lit = c * (0.42 + 0.98 * max(dot(n, sun), 0.0) * shade) + shine * mix(c / (here * here + 0.1), vec3(1.0), 0.45) * smoothstep(0.03, 0.45, here) * 0.75;
    color = vec4(mix(c, lit, min(uDeep, 1.0)), 1.0);
}

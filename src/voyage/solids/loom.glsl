// A weave seen from a hand's breadth. Its threads slide and tighten; a note
// pushes them apart, and one after the other they find their place again.
#ifdef VERTEX
const float APART = 0.205;
float laid(vec2 q, float t) { return 0.75 * smoothly(vec3(q * 0.36, t)); }
vec3 thread(float s, float part, float t) {
    bool warp = part > 53.5;
    float k = mod(part, 54.0) - 26.5, x = (s - 0.5) * (warp ? 11.4 : 13.4);
    vec4 r = rnd4(part, 1.0);
    vec2 q = warp ? vec2(k * APART * 1.18, x) : vec2(x, k * APART);
    // Over two, under two, a step further on each thread: ribs that run aslant.
    float at = warp ? x / APART : x / (APART * 1.18);
    float over = clamp(1.7 * cos((at + k + 0.5) * TAU * 0.25), -1.0, 1.0) * (warp ? 1.0 : -1.0);
    vec2 to = q;
    float lift = 0.0;
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 95.0);
        vec2 d = q - (h.xy * 2.0 - 1.0) * vec2(2.4, 1.5);
        float l = length(d) + 0.06, near = uAct[i].w * exp(-l * l / (0.35 + 1.2 * h.z));
        to += d / l * near * (0.55 + 0.35 * r.x);
        lift += near * (warp ? 0.55 : -0.10) * (0.3 + r.y) + near * uArc[i].x * 0.12 * (warp ? 1.0 : -1.0);
    }
    float band = spec(fract(abs(k) * 0.037 + uSeed));
    float shake = (0.030 * band + 0.07 * uSnare) * sin(x * 5.0 + r.z * TAU + uFlow * 2.0);
    to += (warp ? vec2(1.0, 0.0) : vec2(0.0, 1.0)) * (shake + 0.05 * smoothly(vec3(q * 1.2, part)));
    return vec3(to.x, laid(q, t) + over * (0.078 + 0.03 * uBass + 0.09 * uKick) + lift + 0.10 * wave(length(q - vec2(-1.2, 0.8)), 3.4, 0.4), to.y);
}
Spot form(vec2 u, float part) {
    float a = u.y * TAU, t = uFlow * 0.104 + uSeed * 30.0;
    vec4 r = rnd4(part, 1.0);
    vec3 c = thread(u.x, part, t), way = normalize(thread(u.x + 0.0012, part, t) - c + 1e-6);
    vec3 x = normalize(cross(way, vec3(0.0, 1.0, 0.0))), y = cross(x, way);
    float twist = a * 3.0 + u.x * 900.0, ridge = abs(cos(twist * 0.5));
    float band = spec(fract(abs(mod(part, 54.0) - 26.5) * 0.037 + uSeed));
    vec2 e = vec2(cos(a) * 0.104, sin(a) * 0.066) * (0.86 + 0.18 * ridge) * (0.92 + 0.12 * r.w + 0.22 * band * band);
    return Spot(c + x * e.x + y * e.y, vec4((part > 53.5 ? 0.34 : 0.0) + 0.05 * r.x + 0.16 * smoothly(vec3(c.xz * 0.35, t)), band * band, 0.18 + 0.82 * smoothstep(-0.8, 0.9, sin(a)) * (0.5 + 0.5 * ridge), twist));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x);
    float w = vSkin.w * 7.0 + 2.0 * smoothly(vec3(vU * vec2(300.0, 5.0), vPart)), fine = smoothstep(2.0, 0.5, fwidth(w));
    vec3 b = normalize(n + 0.24 * fine * sin(w) * normalize(cross(n, vec3(0.4, 0.2, 0.9))));
    vec4 r = hash4(vec2(vPart, 8.0 + floor(uSeed * 40.0)));
    if (r.x > 0.86) return Matter(mix(c, vec3(1.0), 0.35), 1.0, 0.30, 0.0, 0.0, c * vSkin.y * 0.5, 0.0, b);
    return Matter(c * (0.55 + 0.40 * r.y), 0.0, 0.75, 0.0, 0.6, c * vSkin.y * 0.45, 0.0, b);
}
#endif

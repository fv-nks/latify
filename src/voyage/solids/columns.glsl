// Thousands of pieces of cut metal, each at the height its voice had a moment
#define FLAT
// ago: what sounds now rises in one place and travels out through the rest.
#ifdef VERTEX
Spot form(vec2 u, float part) {
    float wide = 56.0, x = mod(part, wide), y = floor(part / wide);
    vec2 c = vec2(x - 27.5 + 0.5 * mod(y, 2.0), (y - 22.5) * 0.866) * 0.236;
    vec4 r = rnd4(part, 1.0);
    vec2 heart = vec2(1.9 * sin(uSeed * 60.0 + uTime * 0.06), 1.0 * cos(uSeed * 43.0 + uTime * 0.05));
    vec2 d = c - heart;
    float far = length(d), t = uFlow * 0.130 + uSeed * 20.0;
    float turn = atan(d.y, d.x) / TAU, bent = far + 0.35 * smoothly(vec3(c * 0.9, t));
    float voice = past(abs(fract(turn + 0.15 * bent + uSeed) * 2.0 - 1.0) * 0.9, bent * 0.022);
    float land = 0.5 + 0.8 * smoothly(vec3(c * 0.55, t * 0.8));
    float high = 0.10 + 1.05 * land + 0.32 * (r.y - 0.5) + 1.25 * voice * voice + 0.30 * uBass * exp(-far * far * 0.6) + 0.30 * wave(bent, 5.5, 0.40) + uKick * (0.20 + 0.75 * r.z * r.z) + uSnare * 0.9 * step(0.72, r.w);
    float loose = 0.0;
    vec3 way = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 75.0);
        vec2 e = c - (h.xy * 2.0 - 1.0) * vec2(2.6, 1.6);
        float near = uAct[i].w * exp(-dot(e, e) / (0.25 + 0.9 * h.z));
        way += near * vec3(e.x * 0.5, 1.5 * r.x + 0.3, e.y * 0.5) * (0.4 + r.y);
        loose += near;
    }
    // Turned on a lathe with six sides: a wall, a bevel and a lid.
    float row = floor(u.y * 4.0 + 0.5), a = u.x * TAU + PI / 6.0;
    float rad = 0.1325 * (row < 1.5 ? 1.0 : row < 2.5 ? 0.90 : row < 3.5 ? 0.72 : 0.0);
    float up = row < 0.5 ? high - 2.6 : row < 1.5 ? high - 0.016 : row < 2.5 ? high : row < 3.5 ? high - 0.030 * step(0.5, r.z) : high - 0.030 * step(0.5, r.z);
    vec3 p = vec3(rad * cos(a), up, rad * sin(a));
    p = about(p - vec3(0.0, high, 0.0), normalize(r.xyz - 0.5 + 1e-3), loose * 1.6 * (r.w - 0.3)) + vec3(0.0, high, 0.0);
    p += vec3(c.x, 0.0, c.y) + way;
    return Spot(p, vec4(0.12 * bent + 0.10 * r.x, voice * voice + max(loose, 0.0) * r.z, clamp(1.0 - (high - up) * 0.75, 0.12, 1.0), row > 2.5 ? 1.0 : 0.0));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x);
    vec4 r = hash4(vec2(vPart, 3.0));
    bool gold = r.x > 0.80;
    return Matter(gold ? mix(palette(0.6 + vSkin.x), vec3(1.0), 0.25) : c * 0.22 + 0.02, gold ? 1.0 : 0.75, 0.20 + 0.32 * r.y, 0.0, 0.0,
        c * 1.6 * pow(vSkin.y, 1.6) * smoothstep(0.55, 1.0, vSkin.w), 0.0, n);
}
#endif

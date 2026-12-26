// Paper on edge: long strips side by side, bent by a slow current. A note rolls
// them up into a scroll, which springs open again.
#define FLAT
#ifdef VERTEX
vec2 bent(vec2 q, float t) {
    vec2 w = q + 0.85 * vec2(smoothly(vec3(q * 0.42, t)), smoothly(vec3(q.yx * 0.42 + 8.0, t))) * 1.6;
    w += 0.22 * vec2(smoothly(vec3(q * 1.3, t * 1.5 + 4.0)), smoothly(vec3(q.yx * 1.3 + 8.0, t * 1.5)));
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 81.0);
        vec2 d = w - (h.xy * 2.0 - 1.0) * vec2(2.5, 1.5);
        float open = uAct[i].w, near = exp(-dot(d, d) / (0.35 + 1.1 * h.z));
        float turn = open * near * (h.w > 0.5 ? 4.6 : -4.6) + near * uArc[i].x * 0.5 * open;
        w += rot(turn) * d - d;
        w -= d * near * open * 0.25;
    }
    return w;
}
Spot form(vec2 u, float part) {
    vec4 r = rnd4(part, 1.0);
    mat2 turn = rot(uSeed * 40.0);
    float t = uFlow * 0.117 + uSeed * 30.0, x = (u.x - 0.5) * 13.2, y = (part - 51.5) * 0.120;
    vec2 a = bent(turn * vec2(x, y), t), b = bent(turn * vec2(x + 0.01, y), t), way = normalize(b - a + 1e-6);
    float voice = spec(fract(part * 0.021 + u.x * 0.9 + uSeed));
    float run = wave(abs(u.x - 0.5) * 7.0, 4.2, 0.45);
    float tall = 0.34 + 0.30 * r.x + 0.40 * voice * voice + 0.18 * run + uKick * (0.10 + 0.40 * r.z) + 0.45 * uSnare * step(0.7, r.y) + 0.10 * uBass * sin(x * 2.0 + part * 0.35);
    // Up one face, over the edge, down the other.
    float row = floor(u.y * 3.0 + 0.5), side = row < 1.5 ? -1.0 : 1.0, up = row > 0.5 && row < 2.5 ? 1.0 : 0.0;
    vec2 q = a + vec2(-way.y, way.x) * side * 0.0095;
    float low = 0.30 * smoothly(vec3(a * 0.5, t + 50.0));
    return Spot(vec3(q.x, low + mix(-0.75, tall, up), q.y), vec4(part * 0.012 + 0.16 * r.y, voice * voice + run * 0.4, 0.05 + 0.95 * up, up));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec4 r = hash4(vec2(vPart, 6.0));
    vec3 c = palette(vSkin.x);
    vec3 paper = r.x > 0.72 ? mix(c, vec3(1.0), 0.78) : r.x > 0.40 ? c * 0.85 : c * 0.35;
    float edge = smoothstep(0.985, 1.0, vSkin.w);

    return Matter(mix(paper, mix(paper, vec3(1.0), 0.35), edge), 0.0, 0.85, 0.0, 0.85, paper * edge * 0.45 * vSkin.y, 0.0, n);
}
#endif

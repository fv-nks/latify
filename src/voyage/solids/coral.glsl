// Cups one inside the other that have grown more rim than they have room for,
// so that it ruffles, and the ruffles ruffle again. The bass spreads them, the
// high notes frill them and a note tears one side open.
#ifdef VERTEX
Spot form(vec2 u, float part) {
    vec4 r = rnd4(part, 1.0), g = rnd4(part, 2.0), one = rnd4(1.0, 5.0);
    float a = u.x * TAU, v = 0.04 + 0.96 * u.y, t = uFlow * 0.130, late = part / 6.0;
    float size = 0.95 + 1.90 * late, voice = past(0.06 + 0.8 * r.y, 0.08 * late), wild = 0.55 * uSnare, hot = 0.0;
    float open = mix(0.30, 1.30, late) + 0.10 * sin(t + part) + 0.16 * past(0.05, 0.10 * late) + 0.20 * uKick * (0.4 + late);
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 93.0);
        float near = uAct[i].w * exp(3.0 * (cos(a - h.x * TAU) - 1.0)) * exp(-pow(late - h.y, 2.0) * 3.0);
        open += near * 0.75;
        wild += near;
        hot += max(near, 0.0);
    }
    open = min(open, 1.42);
    float f = v * v, turn = a + 0.35 * v * (r.w - 0.5) + part * 1.3;
    float big = sin(turn * floor(3.0 + 3.0 * r.x) + r.y * TAU + t), mid = sin(turn * floor(13.0 + 6.0 * g.x) + 1.7 * big - t * 1.3);
    float low = sin(turn * floor(41.0 + 14.0 * g.y) + 2.0 * mid + t * 1.7), last = sin(turn * floor(107.0 + 9.0 * g.z) + 2.2 * low);
    float ruffle = f * (0.15 * big + v * (0.150 + 0.12 * wild) * mid + v * f * (0.080 + 0.05 * uHigh + 0.08 * voice * voice) * low + f * f * 0.022 * last);
    ruffle += 0.10 * f * wave(late * 1.5 + 0.3, 3.0, 0.35) * mid;
    float lean = open * (0.55 + 0.45 * v), slip = f * (0.20 * cos(turn * floor(13.0 + 6.0 * g.x) + 1.7 * big - t * 1.3) + 0.055 * v * cos(turn * floor(41.0 + 14.0 * g.y) + 2.0 * mid + t * 1.7));
    vec3 away = vec3(cos(a), 0.0, sin(a)), up = vec3(0.0, 1.0, 0.0), round_ = vec3(-sin(a), 0.0, cos(a));
    vec3 p = away * sin(lean) * v + up * cos(lean) * v + (up * sin(lean) - away * cos(lean)) * ruffle + round_ * slip * 0.35;
    p = p * size - up * (0.25 + 0.25 * late);
    p = about(p, normalize(vec3(one.x - 0.5, 0.05, one.y - 0.5)), 0.35);
    return Spot(p + vec3(one.z - 0.5, 0.0, one.w - 0.5) * 0.9, vec4(0.10 * part + 0.34 * v, 0.5 * hot + voice * voice * 0.4, 0.10 + 0.90 * smoothstep(0.0, 0.85, v + 0.25 * ruffle / (f + 0.1)), v));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x);
    float w = vU.x * 150.0 + 1.6 * smoothly(vec3(vU.x * 60.0, vU.y * 4.0, vPart)), vein = pow(0.5 + 0.5 * cos(w * TAU), 5.0) * smoothstep(0.6, 0.15, fwidth(w)) * (1.0 - vSkin.w * vSkin.w);
    float rim = smoothstep(0.955, 0.995, vSkin.w);
    vec3 base = mix(c * 0.35, mix(c, vec3(1.0), 0.16), vSkin.w * vSkin.w) * (1.0 - 0.45 * vein);
    return Matter(mix(base, mix(c, vec3(1.0), 0.70), rim), 0.0, 0.42, 0.35, 0.9, c * rim * (0.04 + vSkin.y * 0.8), 0.12, n);
}
#endif

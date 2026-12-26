// Ninety thousand bristles that lie and stand as the music strokes them, as a
// wind would, or a hand against the grain.
#define HAIR
#ifdef VERTEX
Spot form(vec2 u, float part) {
    // Evenly spread, with no rows to be seen.
    vec2 q = (fract(vec2(part * 0.7548776662, part * 0.5698402910)) - 0.5) * vec2(12.8, 9.8);
    vec4 r = rnd4(part, 1.0);
    float s = u.x, t = uFlow * 0.170 + uSeed * 30.0;
    float land = 0.85 * smoothly(vec3(q * 0.36, t * 0.7)), whirl = 2.6 * smoothly(vec3(q * 0.33 + 4.0, t)) + 0.9 * smoothly(vec3(q * 0.95, t * 1.3));
    vec2 way = vec2(cos(whirl), sin(whirl));
    float voice = spec(fract(0.12 * q.x - 0.17 * q.y + uSeed)), hit = wave(length(q - vec2(1.2, 0.9)), 3.8, 0.50);
    float lie = 0.95 - 0.70 * voice * voice - 0.55 * hit + 0.25 * smoothly(vec3(q * 1.6, t * 2.0)), hot = 0.0;
    way += 0.35 * (r.xy - 0.5);
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 91.0);
        vec2 d = q - (h.xy * 2.0 - 1.0) * vec2(2.6, 1.6);
        float l = length(d) + 0.05, near = uAct[i].w * exp(-l * l / (0.5 + 1.7 * h.z));
        way += (h.w > 0.45 ? d / l : vec2(-d.y, d.x) / l) * near * 3.2 + near * uArc[i].x * vec2(d.y, -d.x);
        lie += near * 0.5;
        hot += max(near, 0.0);
    }
    float tall = (0.40 + 0.42 * r.z) * (1.0 + 0.35 * voice + 0.15 * uBass);
    float bend = clamp(lie, 0.05, 1.45) * (0.45 + 1.0 * s);
    vec2 dir = way / max(length(way), 0.2);
    vec3 p = vec3(q.x, land, q.y) + tall * s * vec3(dir.x * sin(bend), cos(bend), dir.y * sin(bend));
    // Across the eye, wherever that is.
    float wide = (0.0085 + 0.0065 * r.w) * (1.0 - 0.85 * s * s) * (u.y * 2.0 - 1.0);
    vec3 side = normalize(vec3(-dir.y, 0.0, dir.x) + 0.4 * (r.xyz - 0.5));
    p += side * wide;
    return Spot(p, vec4(0.20 * whirl + 0.25 * land + 0.10 * r.x, hot + voice * voice * 0.5, 0.06 + 0.94 * s * s * exp(-0.5 * hot), s));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x), tip = mix(palette(vSkin.x + 0.18), vec3(1.0), 0.18);
    // Seen from its edge a bristle is thinner than a point, and what it brings
    // runs past its ends there.
    float s = clamp(vSkin.w, 0.0, 1.0);
    return Matter(mix(c * 0.30, tip * 1.15, s * s), 0.0, 0.62, 0.0, 0.7, tip * pow(s, 5.0) * min(vSkin.y, 0.6) * 0.22, 0.0, n);
}
#endif

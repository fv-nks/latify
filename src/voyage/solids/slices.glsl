// A body cut into seventy plates of clear plastic, lit from their edges. The
// music goes through it from plate to plate and shifts them against each other.
#define FLAT
#ifdef VERTEX
float outline(float a, float z, float t) {
    vec3 q = vec3(cos(a), sin(a), z * 0.55);
    return 1.0 + 0.62 * smoothly(q * 0.95 + vec3(0.0, 0.0, t)) + 0.30 * smoothly(q * 2.1 + vec3(5.0, t, 0.0)) + 0.10 * smoothly(q * 4.6 + t);
}
Spot form(vec2 u, float part) {
    float a = u.x * TAU, z = (part - 35.5) * 0.112, t = uFlow * 0.130 + uSeed * 40.0, late = abs(part / 72.0 - 0.30 - 0.4 * uSeed);
    vec4 r = rnd4(part, 1.0);
    float voice = past(0.08 + 0.75 * fract(late * 1.7), late * 0.14), low = past(0.05, late * 0.12);
    float far = outline(a, z, t) * (1.45 + 0.35 * low), in_ = far * (0.52 + 0.20 * smoothly(vec3(cos(a) * 1.4, sin(a) * 1.4, z + t * 1.3)));
    float row = floor(u.y * 4.0 + 0.5);
    bool rim = row < 1.5 || row > 3.5, top = row > 0.5 && row < 2.5;
    float rad = rim ? far : in_;
    vec3 p = vec3(rad * cos(a), z + (top ? 0.022 : -0.022), rad * sin(a));
    vec2 slide = vec2(cos(z * 1.3 + t * 2.0), sin(z * 1.1 - t * 1.6)) * (0.18 + 0.55 * voice * voice + 0.35 * low + 0.30 * uKick);
    float turn = 0.35 * z + 0.6 * voice + 0.30 * uSnare * uSide * sin(z * 2.0), open = 0.0;
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 85.0);
        float d = part / 72.0 - (0.15 + 0.7 * h.x), near = uAct[i].w * exp(-d * d * (60.0 + 200.0 * h.y));
        slide += near * heading(h.z) * 1.5;
        turn += near * (h.w - 0.5) * 3.0 + near * uArc[i].x * 0.3;
        open += uAct[i].w * 0.42 * tanh(d * 14.0) * exp(-d * d * 9.0);
    }
    p.xz = rot(turn) * p.xz + slide;
    p.y += open;
    p = about(p, normalize(vec3(0.5, 0.2, 0.9)), 1.05);
    return Spot(p, vec4(part * 0.011 + 0.08 * r.x, voice * voice, rim ? 1.0 : 0.45, rim ? 1.0 : 0.0));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x);
    // Which face this is: the light that runs inside the plate leaves it at the edge.
    float side = fract(vU.y * 2.0) < 0.5 ? 1.0 : 0.0, face = 1.0 - side;
    float edge = side * step(vU.y, 0.25) + side * step(0.5, vU.y) * 0.5;
    float near = face * smoothstep(0.80, 1.0, vSkin.w);
    vec3 glow = c * (edge * (0.35 + 1.5 * vSkin.y) + near * near * (0.10 + 0.35 * vSkin.y));
    return Matter(c * mix(0.16, 0.5, edge), 0.0, 0.34, edge * 0.4, 0.7, glow, 0.0, n);
}
#endif

// The hide of nothing alive: five thousand horny plates that lie one over the
// other, and bristle where the music touches them.
#ifdef VERTEX
float ground(vec2 q, float t) { return 0.95 * smoothly(vec3(q * 0.34, t)) + 0.22 * smoothly(vec3(q * 0.9 + 7.0, t)); }
Spot form(vec2 u, float part) {
    const float ACROSS = 98.0;
    float x = mod(part, ACROSS), y = floor(part / ACROSS), t = uFlow * 0.104 + uSeed * 30.0;
    vec4 r = rnd4(part, 1.0);
    vec2 c = vec2((x - 48.5 + 0.5 * mod(y, 2.0)) * 0.130, (y - 38.5) * 0.125) + (r.xy - 0.5) * 0.018;
    float h0 = ground(c, t);
    vec3 up = normalize(vec3(h0 - ground(c + vec2(0.03, 0.0), t), 0.03, h0 - ground(c + vec2(0.0, 0.03), t)));
    // Which way they lie changes slowly from place to place.
    float turn = 0.9 * smoothly(vec3(c * 0.30, t + 30.0)) + 1.2 * (uSeed - 0.5);
    vec3 along = vec3(sin(turn), 0.0, cos(turn));
    float voice = spec(fract(0.17 * c.x + 0.11 * c.y + uSeed)), stir = 0.0;
    float lift = 0.20 + 0.10 * r.z + 0.55 * voice * voice + 0.45 * wave(length(c - vec2(1.6, -0.8)), 5.0, 0.5) + 0.40 * uKick * (0.4 + r.z) + 0.6 * uSnare * step(0.75, r.x);
    vec3 fly = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 83.0);
        vec2 d = c - (h.xy * 2.0 - 1.0) * vec2(2.5, 1.5);
        float l = length(d) + 0.05, near = uAct[i].w * exp(-l * l / (0.45 + 1.5 * h.z));
        lift += near * 1.5;
        along += vec3(d.x, 0.0, d.y) / l * near * 1.2 + near * uArc[i].x * vec3(-d.y, 0.0, d.x);
        fly += near * near * up * step(0.80, r.w) * (0.4 + r.x) * 1.3;
        stir += max(near, 0.0);
    }
    along = normalize(along - up * dot(along, up));
    vec3 side = cross(up, along);
    lift = clamp(lift, 0.08, 1.75);
    vec3 out_ = along * cos(lift) + up * sin(lift), over = cross(out_, side);
    // A plate: pointed, hollow inside, with a keel.
    float s = u.x, v = u.y * 2.0 - 1.0;
    float wide = 0.092 * pow(max(1.0 - pow(s, 3.2), 0.0), 0.62) * (0.70 + 0.5 * s) * (0.9 + 0.3 * r.y);
    vec3 p = vec3(c.x, h0, c.y) + out_ * s * 0.245 * (0.9 + 0.35 * r.z) + side * v * wide;
    p -= over * (0.030 * (1.0 - v * v) + 0.012 * exp(-v * v * 30.0) - 0.05 * s * s);
    return Spot(p + fly, vec4(0.16 * c.x + 0.10 * h0 + 0.10 * r.x, stir + voice * voice * 0.4, 0.22 + 0.78 * smoothstep(0.05, 0.75, s + 0.5 * lift - 0.2), s));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x);
    float w = vU.x * 34.0, ring = sin(w * TAU * 0.5 + 6.0 * vU.y * (1.0 - vU.y)), fine = smoothstep(1.2, 0.3, fwidth(w * PI));
    vec3 b = normalize(n + 0.12 * ring * fine * normalize(cross(n, vec3(0.8, 0.1, 0.5))));
    vec3 base = mix(c * 0.16, c * 0.95, smoothstep(0.25, 1.0, vSkin.w));
    return Matter(base, 0.65, 0.26, 0.6, 0.0, c * vSkin.y * smoothstep(0.80, 1.0, vSkin.w) * 0.9, 0.55, b);
}
#endif

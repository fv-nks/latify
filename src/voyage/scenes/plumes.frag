// Thousands of quills lying the same way, like the coat of an animal at rest.
// A note goes through them: they rise, turn over and glitter, and lie down.
// The events, worked out once for the whole point: a place and its shape.
int busy = 0;
vec4 what[3], how[3];
vec2 where_[3];
void gather() {
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) < 0.003 && uAct[i].y > 1.2) continue;
        vec4 k = lot(i, 17.0);
        where_[busy] = site(i, 18.0);
        what[busy] = k;
        how[busy++] = vec4(uAct[i].w, uArc[i].x, uAct[i].z * exp(-uAct[i].y * 2.2), (1.0 - exp(-uAct[i].y * 4.0)) * (1.3 + k.z));
    }
}
vec4 coat(vec2 p, float size, float n) {
    vec2 q = p * size + n * 31.0, cell = floor(q);
    vec4 best = vec4(0.0);
    float top = -9.0;
    for (int y = -1; y < 2; y++) for (int x = -1; x < 2; x++) {
        vec2 id = cell + vec2(x, y);
        vec4 h = hash4(id + n * 3.0 + 0.5);
        vec2 root = (id + h.xy - n * 31.0) / size;
        // Too far from this point to reach it, however it lies.
        vec2 d = p - root;
        float most = 0.5 * (1.30 + 0.55 * h.w) / size;
        if (dot(d, d) > most * most * 1.10) continue;
        // How they lie: slow, wide partings.
        float a = uSeed * TAU + 2.6 * (noise(root * 0.75 + uSeed * 30.0 + uTime * 0.015) - 0.5) * 2.0 + 0.45 * (h.z - 0.5);
        a += 0.10 * uKick * sin(root.x * 3.0 + root.y * 4.0 + uFlow * 0.3) + 0.12 * uSnare * uSide * (h.w - 0.3);
        float up = 0.0, fire = 0.0;
        for (int i = 0; i < busy; i++) {
            float open = how[i].x;
            vec4 k = what[i];
            vec2 at = aside(root - where_[i], k.w);
            at.y += (0.4 * (k.x - 0.5) + 0.30 * how[i].y) * at.x * at.x;
            // It comes from one side and passes: a front, not a ring.
            float front = at.x + 0.35 * sin(at.y * 3.0 + k.y * 9.0) - how[i].w + 0.6;
            float past_ = smoothstep(0.25, -0.25, front), near = exp(-at.y * at.y * (0.9 + 2.0 * k.y));
            float f = open * past_ * near;
            a += f * (k.x > 0.5 ? 1.0 : -1.0) * (1.6 + 1.4 * k.z) + how[i].y * 0.4 * f;
            up += f;
            fire += how[i].z * near * exp(-front * front * 26.0);
        }
        vec2 way = vec2(cos(a), sin(a));
        float long_ = (1.30 + 0.55 * h.w) / size * (1.0 - 0.35 * clamp(up, 0.0, 1.0));
        float u = dot(d, way) / long_ + 0.5, v = dot(d, vec2(-way.y, way.x)) * size;
        // They curve, more so as they rise.
        v -= (0.25 * (h.x - 0.5) + 0.35 * up * (h.z - 0.3)) * u * u;
        float wide = 0.17 * sqrt(clamp(u * 3.0, 0.0, 1.0)) * (1.0 - u) + 0.004;
        if (u < 0.0 || u > 1.0) continue;
        float px = size / uPixels, in_ = smoothstep(px, -px, abs(v) - wide);
        float order = h.y + 0.6 * up;
        if (in_ > 0.02 && order > top) {
            top = order;
            // A shaft, barbs on both sides, and light that depends on how it lies.
            float s = v / wide, shaft = exp(-s * s * 60.0);
            float lie = 0.5 + 0.5 * cos(2.0 * (a - uTime * 0.05) + s * 1.3);
            float barb = 0.75 + 0.25 * sin((u * 26.0 - abs(s) * 5.0) * 2.0) * smoothstep(0.5, 0.1, px * 9.0);
            float light = (0.09 + 0.80 * pow(lie, 4.0)) * barb * (0.35 + 0.65 * u) + shaft * 0.16;
            best = vec4(h.z * 0.18 + 0.10 * a + 0.20 * u + 0.35 * up, light * (0.55 + 1.5 * up + 1.2 * spec(h.w) * spec(h.w)) + 0.9 * fire * (0.3 + u), up, 1.0) * vec4(1.0, in_, 1.0, in_);
        }
    }
    return best;
}
vec3 scene(vec2 p) {
    gather();
    vec3 c = palette(0.2) * 0.008;
    vec4 low = coat(p + vec2(0.02, 0.03), 7.0, 1.0), high = coat(p, 4.9, 0.0);
    c = mix(c, palette(low.x + 0.12) * low.y * 0.40, low.w);
    vec3 top = mix(palette(high.x), vec3(1.0), 0.30 * smoothstep(0.6, 1.8, high.y)) * high.y;
    return mix(c, top, high.w) * 1.9;
}

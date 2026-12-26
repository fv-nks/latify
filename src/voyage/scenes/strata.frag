// Leaves of something heavy, one upon the other, each with a shadow. They
// hardly move. A note drives them apart, the upper ones furthest, down to what
// shines at the bottom.
const float LEAVES = 8.0;
// The events, worked out once for the whole point.
int busy = 0;
vec4 what[3], how[3];
vec2 where_[3];
float ground(vec2 p) {
    float t = uFlow * 0.070 + uSeed * 30.0;
    vec2 q = rot(uSeed * TAU) * p * 0.62 + vec2(t, -t * 0.6);
    q += 0.32 * vec2(sin(q.y * 2.1 + t), sin(q.x * 1.8 - t));
    return noise(q * 1.5) * 0.72 + noise(q * 3.3 + 5.0) * 0.22 + noise(q * 8.0) * 0.045;
}
// How far inside a leaf a point is; below zero it is not there.
float leaf(vec2 p, float n) {
    float up = 1.0 - n / LEAVES, gap = 9.0;
    p *= 1.0 + 0.030 * n;
    p += up * up * vec2(0.05, 0.035) * (uKick + 0.5 * uSnare * uSide);
    for (int i = 0; i < busy; i++) {
        float open = how[i].x;
        vec4 h = what[i];
        vec2 d = p - where_[i], along = how[i].zw, across = vec2(-along.y, along.x);
        float u = dot(d, along), v = dot(d, across), reach = 0.7 + 1.3 * h.z;
        if (abs(u) > reach) continue;
        v += (0.30 * (h.x - 0.5) + 0.18 * uArc[int(h.w)].x) * u * u + 0.13 * sin(u * 3.1 + h.y * 9.0) + 0.05 * sin(u * 9.0 + n * 0.5 + h.x * 7.0) + 0.02 * noise(u * 24.0 + n * 3.0);
        // Each leaf lets go a moment after the one above it.
        float late = smoothstep(0.0, 0.10, how[i].y - 0.022 * n);
        float w = open * late * (0.16 + 0.42 * h.y) * (0.12 + 0.88 * up) * sqrt(max(1.0 - u * u / (reach * reach), 0.0));
        float past_ = abs(v) - w;
        if (w > 0.001) gap = min(gap, past_);
        p -= across * sign(v) * w * exp(-max(past_, 0.0) * 1.7);
    }
    float level = 0.255 + 0.069 * (LEAVES - n) - 0.018 * uBass * up;
    return min((ground(p + n * 0.012) - level) * 1.15, gap);
}
vec3 scene(vec2 p) {
    float px = 1.5 / uPixels, opened = 0.0;
    for (int i = 0; i < 3; i++) {
        float open = max(uAct[i].w, 0.0);
        if (open < 0.004) continue;
        vec4 h = lot(i, 5.0);
        where_[busy] = site(i, 6.0) * 0.9;
        how[busy] = vec4(open, uAct[i].y, heading(h.w));
        what[busy++] = vec4(h.xyz, float(i));
        opened = max(opened, open);
    }
    vec2 lamp = 0.040 * vec2(cos(uTime * 0.06 + uSeed * 6.0), 0.8 + 0.3 * sin(uTime * 0.05));
    vec3 c = vec3(0.0);
    // From the top down, and no further than what can be seen.
    float left = 1.0, shade = 1.0;
    for (float n = 0.0; n < LEAVES; n++) {
        float d = leaf(p, n), up = 1.0 - n / LEAVES, in_ = smoothstep(-px, px, d);
        if (in_ > 0.001) {
            float band = spec(0.05 + 0.10 * n);
            vec2 q = p * (1.0 + 0.030 * n);
            float grain = noise(rot(0.5 + n) * q * vec2(5.0, 60.0)) * 0.6 + 0.2;
            vec3 ink = palette(n * 0.105 + 0.03 * q.x + uSeed) * (0.09 + 0.17 * up + 0.24 * band * band) * (0.72 + 0.45 * grain);
            ink *= 0.75 + 0.45 * smoothstep(1.4, -0.8, dot(p, lamp) * 20.0);
            // Its edge: a bevel that takes the light, brighter where it was torn.
            float bevel = exp(-max(d, 0.0) * 75.0);
            if (bevel > 0.02) {
                vec2 slope = vec2(leaf(p + vec2(0.012, 0.0), n) - d, leaf(p + vec2(0.0, 0.012), n) - d);
                float lit = 0.5 + 0.5 * dot(normalize(slope + 1e-5), -normalize(lamp));
                ink += palette(n * 0.105 + 0.25) * bevel * (0.06 + 0.85 * lit * lit) * (0.5 + 0.8 * band + 0.3 * uBeat * up);
            }
            c += ink * in_ * left * shade;
            left *= 1.0 - in_;
            if (left < 0.01) break;
        }
        // The shadow it throws on those below, longer the higher it is.
        if (d > -0.20) shade *= 1.0 - 0.62 * smoothstep(-0.055, 0.030, leaf(p + lamp * (0.9 + 0.5 * up), n));
    }
    // At the bottom something shines.
    float ember = cloud(p * 2.2 - uFlow * 0.10 + 4.0);
    c += left * shade * palette(0.55 + ember * 0.3) * (0.10 + 1.9 * ember * ember * ember) * (0.35 + 0.3 * uBass + 1.5 * opened);
    return c * 1.7;
}

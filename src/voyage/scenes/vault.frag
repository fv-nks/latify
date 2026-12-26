// Inside a building of one endless shell. It is still; a note bursts a wall
// open or wrings a whole nave, and it grows together again.
vec3 eye;
// The events, worked out once for the whole point.
int busy = 0;
vec4 what[3], how[3];
float shell(vec3 p, out float raw) {
    raw = 9.0;
    vec3 q = p;
    float hole = 9.0;
    for (int i = 0; i < busy; i++) {
        vec4 h = what[i];
        float open = how[i].w;
        vec3 d = p - how[i].xyz;
        float r = length(d);
        if (r > 3.2) continue;
        // Gone before the limit above, or the wall would show a seam there.
        float push = open * smoothstep(3.2, 1.8, r);
        q.xy = rot(push * exp(-r * r * 0.35) * h.y) * q.xy;
        q += d / (r + 0.2) * push * 0.35 * exp(-r * 1.1);
        float far = r - open * (0.75 + 0.95 * h.z) - open * (0.42 * sin(d.x * 5.0 + h.w * 9.0) * sin(d.y * 4.3 + d.z * 3.0) + 0.10 * sin(d.x * 17.0) * sin(d.y * 15.0 + d.z * 13.0));
        hole = min(hole, far);
    }
    vec3 a = q * 1.45 + vec3(uSeed * 20.0, 0.0, 0.0);
    float g = dot(sin(a), cos(a.yzx)) / 1.45 * 0.62;
    float fine = dot(sin(a * 5.0), cos(a.zxy * 5.0)) * 0.012;
    float wall = abs(g + 0.10) - 0.045 - 0.02 * uBass + fine;
    raw = hole;
    // Whoever walks here is never inside a wall.
    return max(max(wall, -hole), 0.62 - length(p - eye));
}
vec3 scene(vec2 p) {
    float go = uFlow * 0.30, turn = 0.35 * sin(uTime * 0.05 + uSeed * 9.0);
    vec3 from = vec3(0.30 * sin(go * 0.4), 0.25 * cos(go * 0.33), go);
    eye = from;
    for (int i = 0; i < 3; i++) {
        float open = max(uAct[i].w, 0.0);
        if (open < 0.004) continue;
        vec4 h = lot(i, 15.0);
        // It breaks out ahead of us, now near and now far.
        how[busy] = vec4(site(i, 16.0) * (0.55 + 0.6 * h.x), go + 1.1 + 1.6 * h.x, open);
        what[busy++] = vec4(h.x, 2.4 * (h.y - 0.5) + 0.75 * uArc[i].x, h.zw);
    }
    vec3 way = normalize(vec3(p, 1.35));
    way.xy = rot(turn) * way.xy;
    way.xz = rot(0.30 * sin(uTime * 0.043) + 0.25) * way.xz;
    float far = 0.60, raw = 9.0, glow = 0.0, d = 1.0;
    bool hit = false;
    for (int i = 0; i < 54; i++) {
        d = shell(from + way * far, raw);
        glow += exp(-abs(raw) * 6.0) * exp(-far * 0.30);
        if (d < 0.0012 * (1.0 + far)) { hit = true; break; }
        far += max(d, 0.005) * 0.95;
        if (far > 7.5) break;
    }
    vec3 deep = palette(0.55 + 0.1 * p.y) * (0.010 + 0.035 * uBass), c = deep;
    float opened = max(max(uAct[0].w, uAct[1].w), uAct[2].w);
    if (hit) {
        vec3 at = from + way * far;
        vec2 e = vec2(0.003, -0.003);
        float s;
        vec3 n = normalize(e.xyy * shell(at + e.xyy, s) + e.yyx * shell(at + e.yyx, s) + e.yxy * shell(at + e.yxy, s) + e.xxx * shell(at + e.xxx, s));
        // A lamp far ahead, one behind us, and what the walls send each other.
        float ahead = max(dot(n, normalize(vec3(0.3, 0.5, 0.8))), 0.0), ours = max(dot(n, -way), 0.0);
        float shut = clamp(shell(at + n * 0.16, s) / 0.16, 0.0, 1.0);
        float lines = at.z * 7.0 + 2.0 * noise(at * 2.0), rib = pow(crest(fract(lines)), 10.0) * smoothstep(1.0, 0.3, fwidth(lines));
        vec3 tone = palette(0.10 * at.z + 0.12 * n.y + 0.05);
        c = tone * (0.008 + 0.55 * ahead * ahead * ahead + 0.07 * ours) * (0.10 + 0.90 * shut * shut);
        c += palette(0.10 * at.z + 0.45) * pow(1.0 - ours, 3.0) * (0.22 + 0.5 * uMid);
        c += palette(0.10 * at.z + 0.30) * rib * (0.10 + 0.8 * uMid * uMid + 0.3 * uSnare);
        vec3 half_ = normalize(normalize(vec3(0.3, 0.5, 0.8)) - way);
        c += vec3(0.8) * pow(max(dot(n, half_), 0.0), 50.0) * (0.25 + uHat);
        // A broken edge burns.
        c += mix(palette(0.72), vec3(1.0), 0.3) * exp(-abs(raw) * 34.0) * noise(at * 7.0) * (0.3 + 2.0 * opened);
        c = mix(deep, c, exp(-far * far * 0.055));
    }
    return c * 1.7 + palette(0.70) * glow * 0.018 * (0.3 + opened);
}

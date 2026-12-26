// Heavy satin, gathered and let go. Its pleats tighten with the bass, and a
// note takes the cloth in its fist and lifts it.
#ifdef VERTEX
Spot form(vec2 u, float part) {
    vec2 q = (u - 0.5) * vec2(13.4, 10.4);
    float t = uFlow * 0.117 + uSeed * 30.0, up = 0.0, pull = 0.0;
    vec2 at = q;
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 73.0);
        vec2 d = q - (h.xy * 2.0 - 1.0) * vec2(2.6, 1.7);
        float l = length(d) + 0.02, open = uAct[i].w, near = open * exp(-l * l / (0.7 + 1.6 * h.z));
        // Gathered: rays of small pleats that run to the fist.
        float ray = atan(d.y, d.x) * floor(9.0 + 8.0 * h.w) + l * 2.0 * uArc[i].x;
        up += near * (1.25 + 0.16 * sin(ray) * smoothstep(0.05, 0.6, l));
        at += d * near * 0.55;
        pull += abs(near);
    }
    float slow = smoothly(vec3(at * 0.33, t)), other = smoothly(vec3(at.yx * 0.42 + 5.0, t * 1.2));
    float phase = 2.2 * dot(at, heading(0.03 + 0.24 * uSeed)) + 4.2 * slow + 1.6 * other;
    float deep = 0.36 + 0.18 * uBass + 0.26 * uKick + 0.25 * smoothly(vec3(at * 0.5 + 30.0, t));
    float one = sin(phase), two = sin(phase * 2.1 + 5.0 * other + 1.0), three = smoothly(vec3(at.x * 2.1 + phase, at.y * 1.1, t * 1.7));
    float high = deep * (1.0 - sqrt(one * one + 0.03)) * 1.35 + 0.15 * two + (0.10 + 0.10 * uMid + 0.22 * uSnare) * three;
    high += 0.05 * wave(length(at - vec2(1.5, -0.6)), 3.2, 0.35) * sin(phase * 5.0);
    // The crests lean over.
    vec2 side = heading(0.03 + 0.24 * uSeed) * deep * 0.62 * cos(phase) * sqrt(one * one + 0.03);
    vec3 p = vec3(q.x + side.x, high + up, q.y + side.y);
    float cave = smoothstep(-0.10, 0.45, high);
    return Spot(p, vec4(0.10 * slow + 0.12 * other + 0.18 * pull, pull, 0.35 + 0.65 * max(cave, min(up, 1.0)), phase));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(0.18 + vSkin.x * 1.6);
    float sheen = pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 2.5);
    return Matter(c * 0.62 + 0.02, 0.55, 0.36, 0.0, 0.0, c * sheen * 0.16 + palette(0.7) * vSkin.y * 0.05, 0.22, n);
}
#endif

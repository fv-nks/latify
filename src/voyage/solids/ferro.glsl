// Black liquid in a magnet's field: hundreds of thorns, each a voice of the
// spectrum, that rise, lean and sink back.
#ifdef VERTEX
const float WIDE = 0.27;
vec2 hexed(vec2 q) {
    vec2 r = vec2(1.0, 1.7320508) * WIDE, a = (floor(q / r) + 0.5) * r, b = (floor(q / r - 0.5) + 1.0) * r;
    return dot(q - a, q - a) < dot(q - b, q - b) ? a : b;
}
Spot form(vec2 u, float part) {
    vec2 q = (u - 0.5) * vec2(12.8, 9.8), c = hexed(q);
    float t = uFlow * 0.130 + uSeed * 40.0;
    vec4 r = rnd4(floor(c.x / WIDE * 2.0 + 0.5) + 97.0 * floor(c.y / WIDE + 0.5), 3.0);
    vec2 heart = vec2(1.7 * sin(uSeed * 50.0 + uTime * 0.05), 1.3 * cos(uSeed * 71.0 + uTime * 0.04));
    float field = smoothstep(-0.60, 0.50, smoothly(vec3(c * 0.50, t)) + 0.25 * uBass);
    float far = length(c - heart);
    float voice = past(0.04 + 0.85 * fract(r.x + 0.13 * far), far * 0.025);
    float high = field * (0.10 + 0.30 * uBass + 0.95 * voice * voice + 0.45 * wave(far, 5.0, 0.6) + 0.60 * uKick + 0.55 * uSnare * step(0.6, r.y));
    vec2 lean = 0.35 * vec2(smoothly(vec3(c * 0.4 + 9.0, t)), smoothly(vec3(c * 0.4 - 9.0, t)));
    float hot = voice * field;
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 71.0);
        vec2 d = c - (h.xy * 2.0 - 1.0) * vec2(2.4, 1.6);
        float l = length(d), near = exp(-l * l / (0.5 + 1.3 * h.z)) * uAct[i].w;
        high += near * (0.9 + 0.8 * r.y);
        lean += d / (l + 0.2) * near * 0.9 + near * uArc[i].x * 0.5 * vec2(-d.y, d.x);
        hot += max(near, 0.0);
    }
    high = max(high, 0.0);
    // A thorn: a wide foot, hollow flanks and a tip as sharp as the points allow.
    float d = min(sqrt(dot(q - c, q - c) + 0.00006) / (WIDE * 0.499), 1.0), foot = 1.0 - d;
    float rise = high * (0.30 * foot * foot * (3.0 - 2.0 * foot) + 0.70 * pow(foot, 2.6));
    float swell = 0.75 * smoothly(vec3(q * 0.30, t * 0.8 + 20.0)) + 0.18 * uBass * field + 0.05 * smoothly(vec3(q * 1.9, t * 3.0));
    vec3 p = vec3(q.x, swell + rise, q.y);
    p.xz += lean * rise;
    return Spot(p, vec4(0.13 * length(q - heart) + 0.2 * swell, hot * pow(foot, 3.0) , mix(1.0, 0.25 + 0.75 * smoothstep(0.0, 0.35, rise / max(high, 0.05)), smoothstep(0.05, 0.5, high)), foot));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 ink = palette(vSkin.x);
    return Matter(ink * 0.05, 0.6, 0.24, 1.0, 0.0, ink * 1.3 * pow(vSkin.y, 2.0) * smoothstep(0.45, 1.0, vSkin.w), 0.30, n);
}
#endif

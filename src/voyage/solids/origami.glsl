// One sheet of foil in a thousand folds that all hang together: pressed in one
// place, it closes in another. The bass shuts it and a note creases it anew.
#define FLAT
#ifdef VERTEX
const vec2 SIZE = vec2(13.0, 10.0);
Spot form(vec2 u, float part) {
    vec2 k = floor(u * uGrid.xy + 0.5), odd = mod(k, 2.0), q = (u - 0.5) * SIZE;
    float t = uFlow * 0.117 + uSeed * 30.0;
    float shut = 0.42 + 0.55 * smoothly(vec3(q * 0.42, t)) + 0.35 * uBass + 0.30 * wave(length(q - vec2(-1.4, 0.7)), 5.0, 0.6) + 0.30 * uKick - 0.20 * uSnare;
    float swell = 0.85 * smoothly(vec3(q * 0.33, t * 0.8 + 9.0)), hot = 0.0;
    // Larger folds that the small ones follow.
    float wide = abs(fract((q.x * 0.55 + 0.9 * abs(fract(q.y * 0.36 + 0.2) - 0.5)) * 0.9 + 0.12 * t) - 0.5) * 2.0;
    swell += (0.30 + 0.25 * uLoad + 0.55 * uKick) * wide + 0.45 * uSnare * smoothly(vec3(q * 0.8, uCount * 3.7));
    vec2 pull = vec2(0.0);
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 89.0);
        vec2 d = q - (h.xy * 2.0 - 1.0) * vec2(2.5, 1.6);
        // A crease, not a dent: it runs along a line.
        vec2 e = aside(d, h.w);
        float near = uAct[i].w * exp(-e.x * e.x / (0.8 + 2.6 * h.z)) * max(1.0 - abs(e.y) * 1.1, 0.0);
        swell += near * 1.35;
        shut += near * 0.9;
        pull -= vec2(-sin(h.w * TAU), cos(h.w * TAU)) * e.y * near * 0.5;
        hot += max(near, 0.0);
    }
    shut = clamp(shut, 0.04, 1.5);
    float voice = spec(fract(0.13 * q.x + 0.2 * q.y + uSeed));
    vec2 cell = SIZE / uGrid.xy;
    vec3 p = vec3(q.x + (odd.y - 0.5) * cell.x * 1.25 * min(shut, 1.0), swell + (odd.x - 0.5) * cell.x * (0.35 + 1.75 * shut + 0.8 * voice * voice), q.y);
    p.xz += pull;
    return Spot(p, vec4(0.13 * q.x + 0.25 * swell, hot + 0.25 * voice * voice, mix(1.0, 0.35 + 0.65 * odd.x, min(shut, 1.0)), odd.x));
}
#else
Matter matter(vec3 n, vec3 v) {
    // Each side of a fold takes another colour.
    float side = step(0.0, n.x);
    vec3 c = palette(vSkin.x + 0.22 * side);
    float crease = smoothstep(0.93, 1.0, abs(vSkin.w * 2.0 - 1.0));
    return Matter(mix(c * 0.75, vec3(1.0), 0.10 + 0.12 * crease), 0.80, 0.26 + 0.12 * side, 0.0, 0.0, c * vSkin.y * (0.10 + 0.8 * crease * vSkin.w), 0.12, n);
}
#endif

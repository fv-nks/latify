// A kaleidoscope that never closes: a number folded onto itself.
vec3 scene(vec2 p) {
    float sides = 3.0 + floor(uSeed * 5.99);
    // A note cracks the glass: what lies beyond the crack slides off, turns
    // with the bend and no longer matches, until it fits again.
    float crack = 0.0, off = 0.0, gap = 0.0;
    for (int i = 0; i < 3; i++) {
        float open = uAct[i].w;
        if (abs(open) < 0.003) continue;
        vec4 h = lot(i, 29.0);
        float way = 0.10 + 0.30 * h.w;
        vec2 from = site(i, 30.0) * 0.7, d = aside(p - from, way);
        float v = d.y + (0.7 * (h.x - 0.5) + 0.4 * uArc[i].x) * d.x * d.x + 0.12 * abs(fract(d.x * 1.7 + h.y) - 0.5);
        float side = h.z > 0.5 ? 1.0 : -1.0, over = smoothstep(-0.004, 0.004, v * side) * exp(-max(v * side, 0.0) * 0.9);
        // The cut itself: dark, with one of its two edges catching the light.
        gap = max(gap, smoothstep(0.045, 0.0, abs(v)) * min(open * 2.0, 1.0));
        crack += exp(-abs(v * side - 0.012 * open) * 420.0) * min(open * 1.6, 1.0);
        off = max(off, over * open);
        p = from + rot(over * open * side * (0.55 + 0.35 * uArc[i].x)) * (p - from) + heading(way) * over * open * 0.42;
    }
    p *= 1.02 - 0.04 * uKick + 0.12 * sin(uTime * 0.11);
    p += vec2(0.30 * cos(uSeed * 50.0), 0.18 * sin(uSeed * 50.0));
    p = rot(uTime * 0.05 + 0.05 * uSnare * uSide) * p;
    float a = atan(p.y, p.x), r = length(p);
    a = abs(mod(a, TAU / sides) - 0.5 * TAU / sides);
    vec2 q = r * vec2(cos(a), sin(a));
    q += 0.16 * uChaos * vec2(noise(q * 5.0 + uFlow) - 0.5, noise(q * 5.0 - uFlow + 7.0) - 0.5);
    vec2 at = vec2(0.74 + 0.10 * sin(uFlow * 0.11) + 0.02 * uBass, 0.46 + 0.13 * cos(uFlow * 0.083));
    vec3 c = vec3(0.0);
    float scale = 1.0, px = 1.3 / uPixels;
    for (int i = 0; i < 6; i++) {
        float d = clamp(dot(q, q), 0.06, 4.0);
        q = abs(q) / d - at;
        scale /= d;
        q = rot(0.4 * sin(uFlow * 0.05 + float(i))) * q;
        // Each fold draws its own thin lines, as wide on screen as the first.
        float w = px * scale;
        float line = abs(q.x) / w, ring = abs(length(q) - 0.42) / w;
        float band = spec(0.05 + 0.17 * float(i));
        float fine = 1.0 / (1.0 + scale * px * 60.0);
        c += palette(0.17 * float(i) + r * 0.22 + uTime * 0.012) * (exp(-line * 0.7) + 0.07 / (1.0 + line * 0.10)) * (0.58 + 0.45 * band) * fine;
        c += palette(0.17 * float(i) + 0.45 + r * 0.15) * (exp(-ring * 0.7) + 0.05 / (1.0 + ring * 0.12)) * (0.38 + 0.25 * uHigh + 0.05 * uSnare) * fine;
    }
    c *= 0.70 + 0.20 * uBass + 0.12 * uBeat;
    // Only the lines are of light: between them it is black glass.
    c = c * c / (c + 0.40) * (1.5 + 0.9 * off);
    return c * smoothstep(0.0, 0.12, r) * 1.6 * (1.0 - 0.85 * gap) + palette(0.5 + r * 0.2) * crack * 0.8;
}

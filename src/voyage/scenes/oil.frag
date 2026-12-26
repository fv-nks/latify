// A film of oil on moving water: its colour is how thick it is.
float film(vec2 p, float t) {
    vec2 q = p * 1.15;
    float sum = 0.0;
    for (float i = 1.0; i < 7.0; i++) {
        q += (0.78 + 0.30 * uChaos) / i * vec2(sin(i * q.y * 1.25 + t * 0.9 + i * 1.9), cos(i * q.x * 1.35 - t * 0.7 + i * 2.7));
        q = rot(0.62) * q * 1.04;
        sum += sin(q.x * 0.9 + 0.7 * q.y + i) / i;
    }
    return sum * 0.42 + 0.07 * length(q);
}
vec3 scene(vec2 p) {
    float t = uFlow * 0.30 + uSeed * 40.0;
    p *= 1.0 - 0.03 * uKick;
    p += 0.05 * uSnare * uSide * vec2(sin(p.y * 3.0 + t), cos(p.x * 2.6 - t));
    vec2 e = vec2(0.004, 0.0), at = p;
    // A note breaks the film: the hole draws back in a thick rim that sheds
    // fingers, and heals from its edge.
    float hole = 0.0, rim = 0.0, bead = 0.0;
    for (int i = 0; i < 3; i++) {
        float open = max(uAct[i].w, 0.0);
        if (open < 0.004) continue;
        vec4 h = lot(i, 23.0);
        vec2 d = aside(p - site(i, 24.0) * 0.8, h.w);
        d.y += 0.45 * uArc[i].x * d.x * d.x;
        d.x *= 0.28 + 0.4 * h.x;
        float far = length(d), a = atan(d.y, d.x);
        float wide = open * (0.24 + 0.36 * h.y) * (1.0 + 0.30 * sin(a * 2.0 + h.z * 9.0));
        // The rim is uneven, and lags where it is thick.
        wide *= 0.45 + 1.1 * noise(vec2(cos(a), sin(a)) * 1.2 + h.xz * 40.0);
        float off = far - wide;
        at -= vec2(cos(h.w * TAU) * d.x - sin(h.w * TAU) * d.y, sin(h.w * TAU) * d.x + cos(h.w * TAU) * d.y) / (far + 0.02) * wide * exp(-max(off, 0.0) * 2.4);
        rim += min(wide * 7.0, 1.0) * exp(-max(off, 0.0) * 13.0);
        hole = max(hole, smoothstep(0.004, -0.004, off));
        // What still floats in it, drawn out towards its rim.
        bead = max(bead, pow(crest(noise(vec2(a * 2.0 / TAU * 9.0, off * 9.0) + h.xy * 30.0)), 9.0) * smoothstep(-0.30, -0.02, off));
    }
    float f = film(at, t);
    vec2 slope = vec2(film(at + e.xy, t) - f, film(at + e.yx, t) - f) / e.x;
    float thick = f * 1.9 + 0.55 * rim + 0.10 * uBass, steep = length(slope);
    // Interference: each colour comes back at its own thickness.
    vec3 bow = 0.5 + 0.5 * cos(TAU * (thick * vec3(1.00, 1.09, 1.20) * 2.1 + vec3(0.0, 0.08, 0.17)));
    bow *= bow;
    float hue = thick * 0.55 + uTime * 0.01;
    vec3 c = palette(hue) * bow.r * 0.80 + palette(hue + 0.30) * bow.g * 0.42 + palette(hue + 0.62) * bow.b * 0.55;
    // It gathers in dark rims, and thins to nothing where it is steep.
    c *= smoothstep(0.03, 0.50, abs(fract(thick * 1.05) - 0.5) * 2.0) * (0.35 + 0.65 * smoothstep(5.5, 0.6, steep));
    float fine = thick * 13.0, thin = fwidth(fine);
    c += palette(hue + 0.45) * pow(crest(fract(fine)), 5.0) * smoothstep(0.9, 0.2, thin) * (0.09 + 0.55 * uHigh + 0.3 * uSnare);
    c *= 0.65 + 0.45 * uMid + 0.28 * uBass + 0.5 * rim;
    vec3 n = normalize(vec3(-slope * 0.42, 1.0));
    float gloss = pow(max(dot(n, normalize(vec3(0.45, 0.62, 0.75))), 0.0), 34.0);
    c = c * 1.3 + (palette(0.2) * 0.5 + 0.5) * gloss * (0.30 + 0.6 * uKick + 1.1 * uHat);
    // Under it there is only dark water, and the threads it left.
    vec3 under = palette(0.6 + p.x * 0.1) * 0.012 + (palette(hue) + 0.25) * bead * 0.30;
    return mix(c, under, hole);
}

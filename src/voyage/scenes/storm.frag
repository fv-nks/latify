// What is left when only the noise remains: folded, wrung, thrown about.
vec3 scene(vec2 p) {
    float wild = 0.35 + 0.65 * uChaos;
    // Each drum wrings the whole of it, and it never springs back the same.
    float blow = max(uSnare, uKick * 0.8);
    // A note is a shear: one side is torn past the other along a line that the
    // bend curls, and what lay between is drawn out into threads.
    float scarred = 0.0;
    for (int i = 0; i < 3; i++) {
        float open = uAct[i].w;
        if (abs(open) < 0.003) continue;
        vec4 h = lot(i, 21.0);
        vec2 d = aside(p - site(i, 22.0) * 0.9, h.w);
        d.y += (0.5 * (h.x - 0.5) + 0.35 * uArc[i].x) * d.x * d.x + 0.12 * sin(d.x * 3.0 + h.y * 9.0);
        float near = exp(-d.x * d.x * (0.35 + 0.8 * h.z)), v = d.y * (5.0 + 5.0 * h.y);
        p -= heading(h.w) * open * near * (0.55 + 0.55 * h.z) * v / (1.0 + abs(v)) * exp(-abs(d.y) * 1.1);
        p = rot(uArc[i].x * 0.35 * open * exp(-dot(d, d) * 1.6)) * p;
        scarred = max(scarred, open * near * exp(-v * v * 0.20));
    }
    vec2 wring = vec2(noise(vec2(p.y * 2.3, uFlow * 0.8)), noise(vec2(p.x * 2.3 + 7.0, uFlow * 0.8))) - 0.5;
    p += wring * (0.26 + 1.1 * wild * blow);
    p = rot(0.5 * (noise(uFlow * 0.4) - 0.5) + uSeed * TAU) * p;
    float t = uFlow * 0.55;
    vec2 q = p * 1.25;
    float sum = 0.0, amp = 1.0;
    for (int i = 0; i < 5; i++) {
        vec2 w = vec2(noise(q + vec2(t, 1.7)), noise(q * 1.1 + vec2(5.2, -t))) - 0.5;
        q += w * (1.5 + 1.8 * wild);
        q = rot(0.9) * q * 1.32;
        sum += amp * abs(w.x + w.y);
        amp *= 0.78;
    }
    float a = crest(noise(q * 0.9)), b = crest(noise(q * 2.3 + 9.0)), g = noise(q * 14.0 + t * 20.0);
    float scar = pow(a, 10.0 - 4.0 * wild), hair = pow(b, 13.0);
    vec3 c = palette(sum * 0.33 + a * 0.12) * scar * (1.05 + 0.55 * uMid);
    c += palette(sum * 0.22 + 0.45) * hair * (0.90 + 0.60 * uHigh);
    c += palette(sum * 0.5 + 0.2) * smoothstep(0.9, 1.9, sum) * (0.24 + 0.32 * uLow);
    // Grain that boils with the hiss.
    c += c * (g - 0.35) * 1.7 * uChaos;
    // Holes that open and shut, and what is left of the light in between.
    float dark = smoothstep(0.44, 0.74, cloud(p * 1.1 + 0.25 * q * 0.3 - t * 0.6 + 3.0) + 0.10 * uPower + 0.04 * max(uKick, uSnare) + 0.28 * scarred);
    return c * c * (0.03 + 2.6 * dark * dark) * (1.0 + 0.7 * scarred);
}

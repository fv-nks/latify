// A sea of liquid metal, in slow folds, that carries the lights around it.
float swell(vec2 p, float t) {
    float h = 0.0, a = 0.62;
    vec2 q = p * 0.80;
    for (float i = 0.0; i < 4.0; i++) {
        q += (0.60 + 0.25 * uChaos) * vec2(sin(q.y * 1.15 + t * 0.7 + i * 2.1), cos(q.x * 1.25 - t * 0.6 + i * 1.4));
        h += a * sin(q.x * 1.5 + q.y * 0.9 + t * (0.45 + 0.1 * i) + i);
        q = rot(1.15) * (q + 0.7) * 1.18;
        a *= 0.60;
    }
    float r = length(p);
    h += 0.10 * uBass * sin(p.x * 1.3 + t) + 0.05 * uKick * sin(r * 5.0 + p.x * 3.0);
    // A note is a magnet under it: the metal stands up in blades, which lean with
    // the bend and sink back smooth.
    for (int i = 0; i < 3; i++) {
        float open = uAct[i].w;
        if (abs(open) < 0.003) continue;
        vec4 k = lot(i, 25.0);
        vec2 d = aside(p - site(i, 26.0) * 0.75, k.w);
        d.y += 0.45 * uArc[i].x * d.x * d.x;
        d.x *= 0.40 + 0.5 * k.x;
        float near = exp(-dot(d, d) * (2.6 + 3.0 * k.y));
        // Blades, not waves: sharp above and wide below, broken along their length.
        float blade = d.y * (10.0 + 7.0 * k.z) + 1.6 * sin(d.x * 3.0 + k.w * 9.0) + 1.1 * noise(d * 5.0);
        float sharp = pow(0.5 + 0.5 * cos(blade), 2.5) * (0.45 + 0.75 * noise(d * vec2(4.0, 6.0) + k.xy * 40.0));
        h += open * (0.50 * near + 0.48 * near * sharp);
    }
    return h;
}
vec3 scene(vec2 p) {
    float t = uFlow * 0.34 + uSeed * 30.0;
    vec2 e = vec2(0.005, 0.0);
    float h = swell(p, t);
    vec2 slope = vec2(swell(p + e.xy, t) - h, swell(p + e.yx, t) - h) / e.x;
    vec3 n = normalize(vec3(-slope * 0.60, 1.0));
    // What it mirrors: long lamps that bend with it, a horizon and the dark.
    float x = n.x * 2.3 + p.x * 0.18, y = n.y * 2.3 + p.y * 0.18, turn = uFlow * 0.10;
    float lamp = pow(0.5 + 0.5 * sin(x * 3.1 + 1.5 * sin(y * 1.7 + turn) + turn), 7.0);
    float line = pow(0.5 + 0.5 * sin(y * 3.6 + 1.2 * sin(x * 2.1 - turn)), 22.0);
    float thin = pow(0.5 + 0.5 * sin((x + y) * 7.0 + 2.0 * sin(x * 3.0) + turn), 26.0);
    float hue = 0.16 * x + 0.12 * y + 0.10 * h + uTime * 0.01;
    vec3 c = palette(hue + 0.05) * (0.035 + 0.10 * smoothstep(-0.9, 1.0, h));
    c += palette(hue + 0.10) * lamp * (0.55 + 0.65 * uMid + 0.35 * uBass);
    c += palette(hue + 0.45) * line * (0.75 + 0.3 * uKick);
    c += palette(hue + 0.75) * thin * (0.20 + 0.8 * uHigh + 0.4 * uSnare);
    float rim = 1.0 - n.z;
    c += palette(hue + 0.30) * rim * rim * rim * 1.6;
    float shine = pow(max(dot(n, normalize(vec3(-0.35, 0.55, 0.75))), 0.0), 90.0);
    c += (palette(0.3) * 0.4 + 0.6) * shine * (0.7 + 1.2 * uKick + 1.8 * uHat);
    return c * 1.25;
}

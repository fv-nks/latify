// A nest of a hundred metal hoops. Each follows the one inside it a little
// later, so every blow turns into a wave that opens and shuts the whole.
#ifdef VERTEX
Spot form(vec2 u, float part) {
    float a = u.x * TAU, b = u.y * TAU;
    vec4 r = rnd4(part, 1.0), one = rnd4(1.0, 2.0);
    float rad = 0.42 + part * 0.046, late = part / 104.0;
    float voice = past(0.03 + 0.80 * fract(late * 2.0 + one.x), late * 0.10);
    // A square bar with round corners.
    vec2 bar = vec2(cos(b), sin(b));
    bar = bar / pow(pow(abs(bar.x), 6.0) + pow(abs(bar.y), 6.0), 1.0 / 6.0);
    float t = uFlow * 0.195 - late * 3.4 + uSeed * 30.0;
    float away = 0.0;
    vec3 push = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 79.0);
        float near = exp(-pow((late - h.x) * (3.0 + 5.0 * h.y), 2.0)) * uAct[i].w;
        away += near * (h.z - 0.5) * 3.2;
        push += near * (vec3(h.w, h.y, h.x) - 0.5) * 1.6;
    }
    float beat = past(0.05, late * 0.10);
    vec3 p = vec3((rad + bar.x * 0.0175) * cos(a), bar.y * (0.030 + 0.075 * voice * voice + 0.02 * r.x), (rad + bar.x * 0.0175) * sin(a));
    p = about(p, normalize(vec3(one.xy - 0.5, 0.9)), 1.15 * sin(t) + 0.30 * beat + 0.55 * uKick * sin(late * 7.0 + one.x * 9.0) + away);
    p = about(p, normalize(vec3(0.9, one.zw - 0.5)), 0.95 * sin(t * 0.73 + 2.0) - 0.20 * voice + 0.45 * uSnare * uSide * sin(late * 11.0) + 0.6 * away);
    p += push;
    return Spot(p, vec4(late * 0.9 + 0.12 * r.y, voice * voice, 1.0, bar.x));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec4 r = hash4(vec2(vPart, 4.0));
    vec3 c = palette(vSkin.x);
    // Marks cut into the bar, like those of an instrument.
    float many = floor(70.0 + 110.0 * r.x) * 2.0, x = fract(vU.x * many), w = fwidth(vU.x * many);
    float cut = r.z > 0.72 ? smoothstep(0.07 + w, 0.07, abs(x - 0.5)) * smoothstep(0.6, 0.2, w) : 0.0;
    vec3 base = r.y > 0.55 ? mix(c, vec3(1.0), 0.30) : r.y > 0.2 ? c * 0.55 : vec3(0.05) + c * 0.05;
    return Matter(base * (1.0 - 0.85 * cut), 1.0, 0.16 + 0.24 * r.w, 0.0, 0.0, c * (0.9 * vSkin.y * vSkin.y * r.z + cut * vSkin.y * 1.4), 0.0, n);
}
#endif

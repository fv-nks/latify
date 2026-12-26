// Something that has grown: one long horn wound round itself, ribbed and
// thorned, with mother of pearl on it. It breathes, and a note bends it open.
#ifdef VERTEX
Spot form(vec2 u, float part) {
    float s = u.x * 5.4, f = s * TAU, a = u.y * TAU, t = uFlow * 0.130;
    vec4 one = rnd4(1.0, 3.0);
    float big = exp(0.150 * f) * 0.040;
    float voice = past(0.05 + 0.85 * fract(s * 0.37), abs(5.4 - s) * 0.05);
    float n = floor(9.0 + 8.0 * one.x), rib = pow(0.5 + 0.5 * cos(f * n), 1.6);
    float back = 0.5 + 0.5 * cos(a), thorn = pow(max(cos(a * 0.5 + 0.2), 0.0), 40.0) + 0.7 * pow(max(cos(a * 0.5 - 0.75), 0.0), 60.0);
    float thick = 0.56 + 0.075 * rib * (0.35 + back) + 0.10 * uBass * back + 0.25 * voice * voice * rib * back + 0.13 * uKick * rib;
    thick += thorn * rib * rib * (0.24 + 0.55 * voice * voice + 0.35 * wave(5.4 - s, 4.0, 0.45) + 0.45 * uSnare);
    thick += 0.014 * cos(a * 46.0) * smoothstep(0.0, 0.5, back);
    thick += 0.05 * smoothly(vec3(f * 0.9, a * 1.2, t));
    // How tightly it is wound.
    float turn = f + 0.06 * sin(t + s) + 0.10 * uLoad;
    vec3 heart = vec3(cos(turn), 0.0, sin(turn)), way = vec3(-sin(turn), 0.0, cos(turn));
    float climb = -1.25 + 0.25 * sin(t * 0.7 + one.y * 9.0);
    vec3 p = big * (heart * (1.0 + thick * cos(a)) + vec3(0.0, climb + thick * 1.12 * sin(a), 0.0)) + vec3(0.0, 1.65, 0.0);
    p += way * big * 0.10 * sin(a * 2.0 + f * n);
    float hot = 0.0;
    for (int i = 0; i < 3; i++) {
        if (abs(uAct[i].w) + abs(uArc[i].x) < 0.002) continue;
        vec4 h = lot(i, 87.0);
        float d = s - (3.2 + 2.1 * h.x), near = exp(-d * d * (3.0 + 9.0 * h.y)) * uAct[i].w;
        p += (heart * 0.9 + vec3(0.0, h.z - 0.5, 0.0) * 1.6) * big * near * 0.75;
        hot += max(near, 0.0);
    }
    p = about(p, normalize(one.xyz - 0.45), one.w * 2.4 - 1.2);
    p += vec3(1.2 * (one.y - 0.5), 0.0, 1.0 * (one.z - 0.5));
    return Spot(p, vec4(0.10 * s + 0.10 * rib + 0.12 * back, hot + voice * voice * 0.35, 0.30 + 0.70 * max(smoothstep(0.0, 0.6, rib), back * 0.6), rib));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x);
    float line = smoothly(vec3(vU.x * 340.0, vU.y * 9.0, 2.0)), fine = smoothstep(1.4, 0.4, fwidth(vU.x * 340.0));
    vec3 base = mix(c * 0.55, mix(c, vec3(1.0), 0.62), smoothstep(0.1, 0.9, vSkin.w + 0.30 * line * fine));
    return Matter(base, 0.12, 0.28, 0.8, 0.45, c * vSkin.y * 0.35 * (1.0 - vSkin.w), 0.55, n);
}
#endif

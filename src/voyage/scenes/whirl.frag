// Fine hair drawn into a whirlpool.
vec3 scene(vec2 p) {
    p = rot(0.35 * sin(uTime * 0.07)) * p;
    p.y *= 1.15 + 0.45 * sin(uTime * 0.09 + uSeed * 6.0);
    p += vec2(0.75 * cos(uSeed * 40.0), 0.34 * sin(uSeed * 40.0)) + 0.12 * vec2(sin(uFlow * 0.07), cos(uFlow * 0.05));
    float r = length(p) + 1e-3, a = atan(p.y, p.x), l = log(r);
    float way = uSeed > 0.5 ? 1.0 : -1.0;
    float turn = a * way + l * (1.7 + 0.8 * uSeed) + uFlow * 0.13 + uKick * 0.10 * exp(-r * 1.3);
    // A note lets go of an arm: it is thrown out, whips round and is drawn in.
    float loose = 0.0;
    for (int i = 0; i < 3; i++) {
        float open = uAct[i].w;
        if (abs(open) < 0.003) continue;
        vec4 h = lot(i, 31.0);
        float at = mix(-0.9, 0.35, h.x) + 0.45 * (1.0 - exp(-uAct[i].y * 2.6)) * uAct[i].z;
        float from = cos(a - h.y * TAU - 0.8 * uArc[i].x * (l - at)), near = exp(-pow((l - at) / (0.30 + 0.35 * h.z), 2.0)) * smoothstep(-0.7, 0.9, from);
        turn += open * near * (h.w > 0.5 ? 1.0 : -1.0) * (1.7 + 1.5 * h.z) + 0.55 * uArc[i].x * open * near;
        l -= open * near * 0.75;
        loose = max(loose, open * near);
    }
    vec3 c = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        float n = float(i);
        float sway = (0.24 + 0.45 * uChaos) * (noise(vec3(cos(turn) * 1.4, sin(turn) * 1.4, l * 1.3 + n * 5.0 - uFlow * 0.22)) - 0.5);
        float b = turn + sway * (1.0 + n * 0.4);
        // Round the circle without a seam: noise on a cylinder.
        vec2 rim = vec2(cos(b), sin(b)) * (4.0 + 5.5 * n);
        float s = noise(vec3(rim, l * 0.55 + n * 9.0 + uFlow * 0.10));
        float hair = pow(crest(s), 7.0 + 6.0 * n);
        float band = spec(0.08 + 0.25 * n);
        c += palette(s * 0.35 + n * 0.17 - l * 0.09) * hair * (0.30 + 1.3 * band + 1.3 * (i == 0 ? uKick : i == 1 ? uSnare : uHat)) * (1.0 - 0.14 * n);
    }
    float arms = 0.35 + 0.65 * pow(0.5 + 0.5 * cos(turn * (2.0 + floor(uSeed * 2.99)) + 0.8 * sin(l * 2.0)), 2.0);
    c *= arms * (0.8 + 0.25 * uBass + 1.9 * loose);
    c *= smoothstep(0.07, 0.40, r) * exp(-r * 0.28);
    float eye = abs(r - 0.11);
    return c * 1.5 + palette(0.3) * exp(-eye * 38.0) * (0.35 + 1.6 * uBeat);
}

// A band of broken mirror that holds its shape by itself. A blow scatters a
// part of it, the pieces hang for a moment, and go back to where they were.
#define FLAT
#ifdef VERTEX
vec3 band(vec2 q, float t) {
    float a = q.x * 0.62 + uSeed * 20.0;
    vec3 p = vec3(q.x * 1.0, 0.9 * sin(a * 1.7 + t) + 0.35 * sin(a * 3.1 - t), 0.9 * cos(a * 1.3 - t * 0.7));
    float turn = a * 1.5 + 0.8 * sin(a * 0.9 + t * 0.8);
    return p + q.y * vec3(0.12 * sin(a), cos(turn), sin(turn));
}
Spot form(vec2 u, float part) {
    const float ACROSS = 132.0;
    float x = mod(part, ACROSS), y = floor(part / ACROSS), t = uFlow * 0.130;
    vec4 r = rnd4(part, 1.0), g = rnd4(part, 2.0);
    vec2 c = vec2((x - 65.5 + 0.5 * mod(y, 2.0)) * 0.098, (y - 12.5) * 0.088) + (r.xy - 0.5) * 0.045;
    vec3 at = band(c, t), one = normalize(band(c + vec2(0.01, 0.0), t) - at), two = normalize(band(c + vec2(0.0, 0.01), t) - at), up = normalize(cross(one, two));
    two = cross(up, one);
    float voice = past(0.05 + 0.85 * fract(c.x * 0.13 + 0.2 * r.z), abs(c.x) * 0.02), rough = 0.10 + 0.8 * voice * voice + 0.7 * uKick + 0.6 * uSnare * step(0.6, g.y);
    // Five uneven sides, a bevel on both faces.
    float side = mod(floor(u.x * 5.0 + 0.5), 5.0), row = floor(u.y * 3.0 + 0.5), a = (side + 0.55 * (rnd4(part * 7.0 + side, 5.0).x - 0.5)) * TAU / 5.0 + r.w * TAU;
    float rad = 0.074 * (0.75 + 0.55 * rnd4(part * 7.0 + side, 6.0).y) * (row < 0.5 ? 0.0 : row < 1.5 ? 1.0 : row < 2.5 ? 0.86 : 0.0) * (1.0 + 0.5 * step(0.93, g.x));
    vec3 p = one * rad * cos(a) + two * rad * sin(a) + up * (row < 1.5 ? -0.011 : 0.011);
    vec3 far = thrown(at, part, r.x, 97.0, 1.0) - at;
    float loose = length(far);
    p = about(p, normalize(g.xyz - 0.5 + 1e-3), 0.35 * rough * (g.w - 0.3) + loose * 2.6 * (g.w + 0.3));
    p += at + up * (0.10 * (r.z - 0.5) * rough + 0.26 * wave(abs(c.x + 1.0), 3.8, 0.35) * r.z) + far;
    return Spot(p, vec4(0.10 * c.x + 0.10 * g.y, loose + voice * voice * 0.4, 1.0, row));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec4 r = hash4(vec2(vPart, 9.0));
    vec3 c = palette(vSkin.x);
    float hot = pow(r.w, 6.0) * vSkin.y;
    if (r.x > 0.55) return Matter(mix(c, vec3(1.0), 0.45), 1.0, 0.07, 0.0, 0.0, c * hot, 0.0, n);
    return Matter(c * 0.35, 0.35, 0.12, 1.0, 0.0, c * hot * 2.0, 0.45, n);
}
#endif

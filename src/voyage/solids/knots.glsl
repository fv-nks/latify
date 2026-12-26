// Cables of many plies wound round each other, right across the room. The beat
// runs along them as a swelling; a note pulls the braid apart.
#ifdef VERTEX
vec3 line(float s, float part) {
    float rope = floor(part / 3.0), ply = mod(part, 3.0);
    vec4 a = rnd4(rope, 1.0), b = rnd4(rope, 2.0);
    float x = (s - 0.5) * 19.0, t = uFlow * 0.130;
    vec3 p = vec3(x, (a.x - 0.5) * 5.0, (a.y - 0.5) * 3.6);
    p.y += (0.5 + 0.9 * a.z) * sin(x * (0.45 + 0.5 * b.x) + a.w * TAU + t) + 0.45 * sin(x * 1.3 + b.y * TAU - t * 1.4);
    p.z += (0.5 + 0.9 * b.z) * cos(x * (0.40 + 0.5 * b.w) + a.y * TAU - t * 0.8);
    float turn = x * (1.4 + 1.2 * b.x) + ply * TAU / 3.0 + t * 2.0, open = 0.17 + 0.13 * a.z;
    // The strands part where a note takes hold of them.
    p += vec3(0.0, cos(turn), sin(turn)) * open * (1.0 + 0.30 * uBass + 0.70 * uKick - 0.25 * uLoad);
    p.xy = rot((uSeed - 0.5) * 2.6 + 0.9 * (rope > 4.5 ? 1.0 : 0.0)) * p.xy;
    return thrown(p, part, s, 77.0, 1.0);
}
Spot form(vec2 u, float part) {
    float s = u.x, a = u.y * TAU;
    vec4 r = rnd4(floor(part / 3.0), 3.0);
    vec3 c = line(s, part), way = normalize(line(s + 0.002, part) - c + 1e-6);
    vec3 x = normalize(cross(way, vec3(0.31, 0.22, 0.92))), y = cross(way, x);
    float hit = wave(abs(s - r.x) * 5.0, 3.0, 0.30), band = spec(r.y * 0.9);
    float thick = (0.085 + 0.12 * r.z * r.z) * (1.0 + 0.45 * hit + 0.30 * uSnare * r.w + 0.5 * band * band + 0.15 * uBass);
    // Six plies twisted in each strand.
    float twist = a * 6.0 + s * 420.0, ridge = abs(cos(twist * 0.5));
    thick *= 0.86 + 0.22 * pow(ridge, 0.6);
    return Spot(c + (x * cos(a) + y * sin(a)) * thick, vec4(r.w * 0.6 + 0.10 * mod(part, 3.0), (hit * 0.45 + 0.22 * stirred(c, 77.0, 1.0)) * ridge * ridge, 0.25 + 0.75 * smoothstep(0.0, 0.6, ridge), twist));
}
#else
Matter matter(vec3 n, vec3 v) {
    vec3 c = palette(vSkin.x);
    float kind = hash(floor(vPart / 3.0) + 3.0 + floor(uSeed * 40.0));
    float fibre = sin(vSkin.w * 5.0 + vU.x * 900.0), fine = 1.0 - smoothstep(0.4, 1.6, fwidth(vSkin.w * 5.0 + vU.x * 900.0));
    vec3 b = normalize(n + 0.16 * fine * fibre * normalize(cross(n, vec3(0.3, 0.9, 0.2))));
    if (kind < 0.34) return Matter(mix(c, vec3(1.0), 0.22), 1.0, 0.24, 0.0, 0.0, c * vSkin.y * 0.6, 0.0, b);
    if (kind < 0.67) return Matter(c * 0.75, 0.0, 0.62, 0.0, 0.5, c * vSkin.y * 0.7, 0.0, b);
    return Matter(c * 0.14, 0.3, 0.30, 1.0, 0.0, palette(vSkin.x + 0.4) * vSkin.y * 0.9, 0.0, b);
}
#endif

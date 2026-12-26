// Inks poured into moving water. This only pours: the water, which is what is
// left of the last picture, carries them off, folds them and thins them out.
vec3 scene(vec2 p) {
    vec3 c = vec3(0.0);
    // Springs that wander and never stop; each runs with a part of the sound.
    for (float i = 0.0; i < 7.0; i++) {
        vec4 h = hash4(vec2(i + 3.0, floor(uSeed * 91.0)));
        float t = uTime * (0.16 + 0.10 * h.x) + uFlow * 0.09 + h.y * TAU;
        vec2 at = vec2(1.50 * sin(t * 1.1 + 2.0 * h.z), 0.82 * sin(t * 0.8 + 5.0 * h.w));
        vec2 d = rot(t * 1.7) * (p - at);
        float band = spec(0.03 + 0.13 * i);
        float size = 0.030 + 0.050 * band + 0.028 * uBass;
        // Thin and long, so that the water has something to fold.
        float jet = exp(-pow(d.y / size, 2.0) - pow(d.x / (size * 5.0), 2.0));
        c += palette(h.x + uTime * 0.013) * jet * (0.10 + 0.95 * band * band + 0.40 * uKick * step(0.5, h.z) + 0.40 * uSnare * step(h.z, 0.5));
    }
    // A note is a whole jug thrown across it: fast, then braked by the water,
    // and turned aside by the bend.
    for (int i = 0; i < 3; i++) {
        float age = uAct[i].y;
        if (age > 1.6) continue;
        vec4 h = lot(i, 37.0);
        vec2 from = site(i, 38.0);
        float gone = 1.0 - exp(-age * 3.6), long_ = (0.8 + 1.1 * h.x) * uAct[i].z;
        // From where it breaks out, towards the emptier side.
        float turn = atan(-from.y + (h.y - 0.5) * 1.6, -from.x + (h.z - 0.5) * 1.6) / TAU + 0.10 * uArc[i].x * gone;
        vec2 d = aside(p - from - heading(turn) * gone * long_, turn);
        d.y += 0.10 * sin(d.x * 9.0 + h.w * 9.0) * (0.4 + gone);
        float tail = 0.10 + 0.45 * exp(-age * 5.0), wide = (0.035 + 0.070 * h.w) * (1.0 + 2.0 * gone);
        float u = d.x < 0.0 ? d.x / tail : d.x / (wide * 1.4);
        float jet = exp(-u * u - pow(d.y / wide, 2.0)) * (0.5 + 0.9 * noise(d * vec2(6.0, 40.0) + h.x * 50.0));
        c += palette(h.x + 0.15) * jet * uAct[i].z * exp(-age * 2.6) * 20.0;
    }
    // Every beat lets a drop fall, each in another place and colour.
    for (int i = 0; i < 3; i++) {
        vec4 h = hash4(vec2(uCount - float(i) + 4096.0, 5.0));
        vec2 d = p - (h.xy - 0.5) * vec2(2.7, 1.5);
        float r = length(d), a = atan(d.y, d.x), age = uAges[i];
        float far = 0.06 + 0.46 * (1.0 - exp(-age * 5.0)) * (0.7 + 0.5 * h.w);
        float rim = 0.5 * far * (1.0 + 0.16 * sin(a * 2.0 + h.w * 9.0) + 0.05 * sin(a * 5.0 + h.x * 9.0));
        c += palette(h.z) * exp(-pow((r - rim) / (0.020 + 0.05 * age), 2.0)) * uHits[i] * exp(-age * 5.5) * 0.8;
    }
    // Hats scatter it.
    vec2 q = p * 8.0 + uCount;
    vec4 h = hash4(floor(q));
    c += palette(h.z) * exp(-dot(fract(q) - h.xy, fract(q) - h.xy) * 90.0) * step(0.90, h.w) * uHat * 0.9;
    return c;
}

// Ink on still water. Every beat lets a drop fall, which pushes aside all that
// was there; a snare draws a comb through it.
vec3 scene(vec2 p) {
    float grown = 1.0 - exp(-uAges.x * 8.0);
    float t = uFlow * 0.22;
    p += 0.16 * vec2(sin(p.y * 2.1 + t * 1.3), cos(p.x * 1.8 - t)) + 0.05 * vec2(sin(p.y * 5.3 - t * 2.0), cos(p.x * 4.7 + t * 1.6));
    // A note draws a comb through it, on a line that its bend turns aside.
    for (int i = 0; i < 3; i++) {
        float open = uAct[i].w;
        if (abs(open) < 0.003) continue;
        vec4 h = lot(i, 27.0);
        vec2 d = aside(p - site(i, 28.0) * 0.8, h.w);
        d.y += (0.6 * (h.x - 0.5) + 0.45 * uArc[i].x) * d.x * d.x;
        float gap = 0.26 + 0.26 * h.y, tooth = clamp(floor(d.y / gap + 0.5), -1.0, 1.0), v = d.y - tooth * gap;
        float drag = exp(-abs(v) * (13.0 - 6.0 * h.z)) * exp(-d.x * d.x * 0.5) * smoothstep(0.5 * gap, 0.2 * gap, tooth * d.y > gap ? 0.0 : abs(v));
        p -= heading(h.w) * open * (0.75 + 0.6 * h.z) * drag * (mod(tooth, 2.0) == 0.0 ? 1.0 : -0.6);
    }
    p += uChaos * 0.30 * (vec2(noise(p * 2.6 + uFlow * 0.5), noise(p * 2.6 - uFlow * 0.5 + 8.0)) - 0.5);
    vec3 c = vec3(0.0);
    float rest = 1.0, px = 1.4 / uPixels, rim = 0.0;
    for (int i = 0; i < 13; i++) {
        // The oldest shrink away; none jumps when a new one takes its place.
        float rank = float(i) - 1.0 + grown;
        vec4 h = hash4(vec2(uCount - float(i) + 4096.0, floor(uSeed * 97.0)));
        vec2 at = (h.xy - 0.5) * vec2(3.1, 1.75) + 0.10 * vec2(sin(t + h.z * 9.0), cos(t * 0.8 + h.w * 9.0));
        float wide = (0.24 + 0.34 * h.w) * sqrt(i == 0 ? grown : 1.0) * smoothstep(12.0, 8.0, rank) * (1.0 + 0.10 * uBass);
        vec2 d = p - at;
        float far = length(d), edge = far - wide;
        float in_ = smoothstep(px, -px, edge) * step(1e-3, wide);
        float s = far / max(wide, 1e-3);
        // Each drop is itself of several inks, one inside the other.
        float bands = s * (3.0 + floor(h.z * 4.0)) + 0.35 * sin(atan(d.y, d.x) * 3.0 + h.x * 9.0);
        float fold = pow(crest(fract(bands)), 3.0);
        vec3 ink = palette(h.z + floor(bands) * 0.21 + 0.10 * s) * (0.10 + 0.95 * fold) * (0.55 + 0.9 * spec(h.y * 0.9) + (i == 0 ? 0.6 * uBeat : 0.0));
        ink += palette(h.z + 0.4) * exp(-abs(s - 0.93) * 26.0) * (0.6 + 0.4 * uSnare);
        c += rest * in_ * ink;
        rim += rest * exp(-abs(edge) / (px * 1.8)) * step(1e-3, wide);
        rest *= 1.0 - in_;
        p = at + d * sqrt(max(1.0 - wide * wide / max(far * far, 1e-6), 0.0));
    }
    // The water they float on, veined by all that has passed through it.
    float a = p.x * 2.4 + 1.3 * sin(p.y * 2.7 + t) + 0.8 * noise(p * 3.0 + t);
    float vein = pow(crest(fract(a)), 4.0), hair = pow(crest(fract(a * 4.0 + 0.6 * noise(p * 7.0))), 6.0);
    c += rest * (palette(floor(a) * 0.19 + p.y * 0.12) * (vein * (0.35 + 0.7 * uMid) + hair * (0.12 + 0.9 * uHigh)) + palette(p.y * 0.2 + 0.6) * 0.035);
    return c * 1.15 + palette(0.5 + p.x * 0.1) * rim * (0.35 + 1.4 * uHat);
}

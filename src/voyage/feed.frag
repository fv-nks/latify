// What was there a moment ago, carried off: outwards, round, or by a current.
uniform sampler2D uOld, uNow;
uniform float uStep, uKeep, uZoom, uTwist, uWarp, uAdd;
in vec2 uv;
out vec4 color;
float height(vec2 p) {
    // Each size lies another way round: with one grid for all, and flat along
    // its lines, the water would stop at straight walls.
    return 0.85 * smoothly(vec3(rot(0.6) * p * 1.7, uFlow * 0.16)) + 0.38 * smoothly(vec3(rot(1.9) * p * 3.9 + 7.0, uFlow * 0.30)) + uChaos * 0.25 * smoothly(vec3(rot(2.8) * p * 9.0, uFlow * 0.9));
}
void main() {
    vec2 size = vec2(uAspect, 1.0);
    vec2 p = (uv - 0.5) * size;
    vec2 q = rot(uTwist * uStep * (1.0 + 1.5 * uBeat)) * p * (1.0 - uStep * uZoom * (0.6 + 2.0 * uKick + 0.8 * uPower));
    if (uWarp > 0.0) {
        // What breaks out drags the water with it.
        for (int i = 0; i < 3; i++) {
            float rush = max(uArc[i].y, 0.0) * 0.10 + uAct[i].z * exp(-uAct[i].y * 4.0);
            if (rush < 0.01) continue;
            vec4 h = lot(i, 37.0);
            vec2 from = site(i, 38.0) * 0.5;
            float turn = atan(-from.y * 2.0 + (h.y - 0.5) * 1.6, -from.x * 2.0 + (h.z - 0.5) * 1.6) / TAU + 0.10 * uArc[i].x;
            vec2 d = aside(p - from - heading(turn) * 0.3 * (1.0 - exp(-uAct[i].y * 3.0)), turn);
            float near = exp(-d.x * d.x * 5.0 - d.y * d.y * 26.0);
            q -= (heading(turn) + vec2(-sin(turn * TAU), cos(turn * TAU)) * d.y * 5.0 * sin(d.x * 7.0)) * near * rush * uStep * 0.55 * min(uWarp, 1.0);
        }
        // A current that neither gathers nor thins: round the hills of a map.
        const float E = 0.02;
        float h = height(p);
        vec2 slope = vec2(height(p + vec2(E, 0.0)) - h, height(p + vec2(0.0, E)) - h) / E;
        q += vec2(slope.y, -slope.x) * uStep * uWarp * (0.05 + 0.10 * uPower + 0.12 * uChaos + 0.10 * uKick);
    }
    vec3 old = texture(uOld, inside(q / size + 0.5)).rgb;
    vec3 now = texture(uNow, uv).rgb;
    vec3 trail = max(old * uKeep - 0.0004, now * 0.62);
    vec3 pour = old * uKeep + now * uStep * 5.0;
    color = vec4(min(mix(trail, pour, uAdd), 24.0), 1.0);
}

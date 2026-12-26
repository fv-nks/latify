// Trails of light. Each one is a strip along a path that comes only from its
// number, the time and the music.
uniform int uForm;
uniform float uAway;
out vec3 vColor;
out float vSide;

const float RIBBONS = 176.0;
const float STEPS = 95.0;

vec3 drift(vec3 p, float t) {
    return vec3(
        sin(p.y * 1.7 + t) + sin(p.z * 1.1 - t * 0.7 + 1.3),
        sin(p.z * 1.5 + t * 0.9 + 2.1) + sin(p.x * 1.3 + t * 0.6),
        sin(p.x * 1.6 - t * 0.8 + 4.2) + sin(p.y * 1.2 + t * 1.1 + 0.7)) * 0.5;
}

// Where a trail is, `s` of the way from its head to its end.
vec3 path(float n, float s, vec4 h, vec4 g) {
    float t = uFlow * 0.30;
    vec3 rough = smoothstep(0.30, 1.0, uChaos) * 0.17 * drift(vec3(s * 23.0 + h.x * 40.0, s * 17.0, n) , uFlow * 3.0) * smoothstep(0.0, 0.3, s);
    if (uForm == 0) {
        // Flying along with them, through a passage that turns.
        float z = mod(h.w * 24.0 + uFlow * (1.0 + 2.6 * g.x), 24.0) - 18.0 - s * (3.0 + 8.0 * h.z);
        float a = h.x * TAU + z * 0.10 * (uSeed - 0.5) * 4.0 + 0.4 * sin(z * 0.35 + t);
        float r = 0.55 + 2.6 * sqrt(h.y) + 0.35 * sin(z * 0.5 + n + t * 2.0);
        vec2 turn = 0.030 * z * z * vec2(sin(uFlow * 0.13), 0.7 * cos(uFlow * 0.11 + uSeed * 5.0));
        vec3 p = vec3(r * cos(a) + turn.x, r * sin(a) * 0.75 + turn.y, z) + rough * 0.8;
        return thrown(p - vec3(0.0, 0.0, -4.0), n, s, 51.0, 1.5) + vec3(0.0, 0.0, -4.0);
    }
    // Wind over a wide plain.
    float x = mod(h.x * 20.0 + uFlow * (0.4 + 1.0 * g.x), 20.0) - 7.0 - s * (3.0 + 4.0 * h.z);
    float y = (h.y - 0.5) * 4.6;
    float bend = noise(vec2(x * 0.32 + 3.0, y * 0.55 + t * 0.35)) - 0.5;
    float swirl = noise(vec2(x * 0.8 - t, y * 1.3 + 7.0)) - 0.5;
    vec3 p = vec3(x, y * 0.62 + 2.3 * bend + (0.8 + 1.3 * uLow) * swirl, (h.w - 0.5) * 3.4 + 1.4 * bend) + rough * 0.5;
    p = thrown(p, n, s, 57.0, 1.0);
    p.xz = rot(0.30 * sin(uTime * 0.05 + uSeed * 7.0)) * p.xz;
    p.xy = rot((uSeed - 0.5) * 1.4) * p.xy;
    return p;
}

void main() {
    float n = float(gl_InstanceID);
    float s = float(gl_VertexID >> 1) / STEPS;
    float side = float(gl_VertexID & 1) * 2.0 - 1.0;
    vec4 h = hash4(vec2(n, floor(uSeed * 97.0))), g = hash4(vec2(n + 0.5, 7.0));
    float away = uForm == 0 ? 0.0 : uAway;
    vec3 a = path(n, s, h, g), b = path(n, s + 0.006, h, g);
    float za = max(away - a.z, 0.02), zb = max(away - b.z, 0.02);
    vec2 pa = a.xy * 1.7 / za, pb = b.xy * 1.7 / zb;
    // The hand on the glass parts them.
    vec2 da = pa - uHand.xy, db = pb - uHand.xy;
    pa += da * exp(-dot(da, da) * 3.5) * uHand.z * (0.9 + 1.4 * uHand.w);
    pb += db * exp(-dot(db, db) * 3.5) * uHand.z * (0.9 + 1.4 * uHand.w);
    vec2 along = pa - pb;
    along /= max(length(along), 1e-5);
    float band = spec(h.x * 0.92);
    float body = pow(1.0 - s, 0.9) * smoothstep(0.0, 0.03, s);
    float wide = (0.0045 + 0.024 * pow(g.w, 5.0)) * (0.7 + 0.9 * uLow + 1.5 * band * band);
    // The beat runs along each trail, from its head back.
    float hit = 0.6 * wave(s, 1.5, 0.12);
    float stir = stirred(uForm == 0 ? path(n, s, h, g) + vec3(0.0, 0.0, 4.0) : path(n, s, h, g), uForm == 0 ? 51.0 : 57.0, uForm == 0 ? 1.5 : 1.0);
    wide *= 1.0 + 1.3 * hit + 0.5 * stir;
    float thick = wide * 1.7 / za * (0.35 + 0.65 * body);
    float least = 1.1 / uPixels;
    float faint = min(thick / least, 1.0);
    thick = max(thick, least) * 2.2;
    vec2 at = pa + vec2(-along.y, along.x) * side * thick;
    gl_Position = vec4(at.x / uAspect, at.y, 0.0, 1.0);
    // Past the eye, or about to be: gone.
    float front = away - a.z;
    float seen = smoothstep(0.35, uForm == 0 ? 1.3 : 2.4, front) * smoothstep(0.02, 0.10, zb);
    if (front < 0.06 || away - b.z < 0.06) gl_Position = vec4(3.0, 3.0, 3.0, 1.0);
    float far = uForm == 0 ? exp(-front * 0.10) * smoothstep(18.0, 13.0, front) : exp(-max(front - away * 0.6, 0.0) * 0.38);
    if (uForm == 1) seen *= smoothstep(7.5, 5.5, abs(a.x));
    vSide = side;
    float light = 0.30 + 1.6 * stir * g.y + 1.9 * band * band + 1.6 * hit + 1.0 * uSnare * step(0.80, g.x) + 0.7 * uHat * step(0.75, g.y);
    vColor = palette((h.z * 0.42 + s * 0.16) + uTime * 0.01) * seen * faint * far * body * light;
}

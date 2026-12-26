// What every design shares: the music, the cover's colours and some noise.
uniform float uTime, uFlow, uAspect, uPixels, uSeed;
// Attacks: up at once and gone within a quarter second. `uBeat` lingers.
uniform float uKick, uBeat, uSnare, uHat, uNote;
// One melodic onset per ID. Age and duration in seconds, signed bend in semitones.
// Force and bend persist for the tail. Use Hold for sustain and Attack for the edge.
uniform float uLeadId, uLeadAge, uLeadAttack, uLeadForce;
uniform float uLeadHold, uLeadDuration, uLeadBend;
// Exposed mids (voice proxy), low transient, rising energy, accent, space.
uniform float uVoice, uBassAttack, uTension, uImpact, uRest;
// The last three events: a leading note or a great blow that sets matter free.
// Each has a number of its own, its age, how hard it was and how far it has
// opened, which has weight: it starts fast, goes too far and settles late.
uniform vec4 uAct[3];
// How far its note is bent in semitones, how fast it opens and how much of the
// note still sounds.
uniform vec4 uArc[3];
// What gathers while nothing is set free.
uniform float uLoad;
// The beat to come, which grows until it falls; the bass, without edges; and
// a side that changes with each snare.
uniform float uWind, uBass, uSide;
// What holds: how full each part is, the bass note's height, how loud, how noisy.
uniform float uLow, uMid, uHigh, uPitch, uPower, uChaos;
// Seconds since the last four beats, how hard they hit, and how many so far.
uniform vec4 uAges, uHits;
uniform float uCount;
uniform float uSpec[32];
uniform vec3 uPal[4];
// The spectrum of the last two seconds, newest first.
uniform sampler2D uPast;
// The pointer: where it is on the picture, from 0 to 1 how much it moves
// things, and a press that fades away.
uniform vec4 uHand;
uniform float uSlip;

const float TAU = 6.2831853;

mat2 rot(float a) { float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
float hash(vec2 p) { return fract(sin(dot(p, vec2(41.3, 289.1))) * 43758.5453); }
vec4 hash4(vec2 p) {
    float n = dot(p, vec2(17.17, 113.7));
    return fract(sin(vec4(n, n + 17.3, n + 41.7, n + 93.1) * vec4(12.9898, 78.233, 37.719, 59.17)) * 43758.5453);
}
float noise(float x) {
    float i = floor(x), f = fract(x);
    return mix(hash(i), hash(i + 1.0), f * f * (3.0 - 2.0 * f));
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float noise(vec3 p) {
    float i = floor(p.z), f = fract(p.z);
    f = f * f * (3.0 - 2.0 * f);
    return mix(noise(p.xy + i * vec2(37.1, 17.7)), noise(p.xy + (i + 1.0) * vec2(37.1, 17.7)), f);
}
float cloud(vec2 p) {
    float v = 0.0, a = 0.55;
    for (int i = 0; i < 4; i++) { v += a * noise(p); p = mat2(1.6, 1.2, -1.2, 1.6) * p + 7.3; a *= 0.48; }
    return v;
}
// Past its edge a picture goes on as in a mirror, so that nothing smears.
vec2 inside(vec2 at) { return 1.0 - abs(1.0 - abs(at)); }
// Sharp crests where the noise crosses its middle.
float crest(float n) { return 1.0 - abs(n * 2.0 - 1.0); }

// Four numbers of an event. Every design draws them with a salt of its own.
vec4 lot(int i, float salt) { return hash4(vec2(floor(uAct[i].x * 4096.0) + 0.5, salt + floor(uSeed * 53.0))); }
// Where on the picture it breaks out: anywhere, and often at its border.
vec2 site(int i, float salt) {
    vec4 h = lot(i, salt);
    vec2 at = (h.xy * 2.0 - 1.0) * vec2(1.45, 0.80);
    if (h.z < 0.35) at = h.x > 0.5 ? vec2(sign(h.y - 0.5) * 1.75, at.y) : vec2(at.x, sign(h.y - 0.5) * 1.0);
    return at;
}
// A point as an event sees it: how far along its own line and how far across.
vec2 aside(vec2 d, float turn) { float c = cos(turn * TAU), s = sin(turn * TAU); return vec2(c * d.x + s * d.y, c * d.y - s * d.x); }
vec2 heading(float turn) { return vec2(cos(turn * TAU), sin(turn * TAU)); }

vec3 palette(float x) {
    x = fract(x) * 4.0;
    int i = int(x);
    return mix(uPal[i], uPal[(i + 1) % 4], smoothstep(0.0, 1.0, fract(x)));
}
float spec(float x) {
    float at = clamp(x, 0.0, 1.0) * 31.0;
    int i = int(at);
    return mix(uSpec[i], uSpec[min(i + 1, 31)], fract(at));
}
// The spectrum `ago` moments back, from 0 to 1.
float past(float x, float ago) { return texture(uPast, vec2(clamp(x, 0.0, 1.0) * 0.96875 + 0.015625, ago - uSlip + 0.004)).r; }
// The last four beats, each a wave that leaves the middle and travels on.
float wave(float x, float speed, float wide) {
    vec4 d = (vec4(x) - uAges * speed) / wide;
    return dot(uHits * exp(-d * d) * exp(-uAges * 1.3), vec4(1.0));
}
// What an event does to things in space: it takes hold of a part of them, throws
// them its way, turns them with the bend and lets them swing back.
vec3 thrown(vec3 p, float n, float s, float salt, float reach) {
    for (int i = 0; i < 3; i++) {
        float open = uAct[i].w, age = uAct[i].y;
        if (abs(open) < 0.003 && age > 1.5) continue;
        vec4 h = lot(i, salt), g = lot(i, salt + 1.0);
        vec3 d = p - vec3((h.xy * 2.0 - 1.0) * vec2(1.9, 1.1), (h.z * 2.0 - 1.0) * 0.8) * reach;
        float r = (0.80 + 0.90 * h.w) * reach, near = exp(-dot(d, d) / (r * r));
        vec3 way = normalize(g.xyz - 0.5 + 1e-3), other = normalize(cross(way, vec3(0.3, 0.8, 0.5)));
        float own = 0.35 + 1.3 * hash(n * 1.7 + h.x * 91.0);
        // Not all of it is as heavy: the light ones go far.
        p += way * open * near * own * 2.0 * reach;
        p += other * near * uAct[i].z * 0.50 * reach * sin(s * 11.0 - age * 15.0 + n) * exp(-age * 2.0) * smoothstep(0.0, 0.07, age);
        vec3 a = cross(way, d);
        p += a * near * (uArc[i].x * 0.80 * open + 0.9 * open * (g.w - 0.5));
    }
    return p;
}
// How much of an event is at a place, to light it.
float stirred(vec3 p, float salt, float reach) {
    float all = 0.0;
    for (int i = 0; i < 3; i++) {
        vec4 h = lot(i, salt);
        vec3 d = p - vec3((h.xy * 2.0 - 1.0) * vec2(1.9, 1.1), (h.z * 2.0 - 1.0) * 0.8) * reach;
        float r = (0.80 + 0.90 * h.w) * reach;
        all += max(uAct[i].w, 0.0) * exp(-dot(d, d) / (r * r));
    }
    return min(all, 1.5);
}
// The corners of the noise below.
vec3 corner(vec3 p) { p = fract(p * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yxz + 33.33); return fract((p.xxy + p.yxx) * p.zyx); }
// Smooth noise without a grid to be seen in it, from -1 to 1.
float smoothly(vec3 p) {
    vec3 i = floor(p), f = p - i, w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    float v[8];
    for (int k = 0; k < 8; k++) {
        vec3 o = vec3(k & 1, (k >> 1) & 1, k >> 2);
        v[k] = dot(corner(i + o) * 2.0 - 1.0, f - o);
    }
    return 1.25 * mix(mix(mix(v[0], v[1], w.x), mix(v[2], v[3], w.x), w.y), mix(mix(v[4], v[5], w.x), mix(v[6], v[7], w.x), w.y), w.z);
}

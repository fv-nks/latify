// What every sculpted design shares. Each is a grid of points that its own
// `form` puts in space, drawn twice: once from the light, for the shadows, and
// once for the eye. Everything is lit in the space of the eye.
uniform vec3 uGrid;
uniform int uFromLight;
// How far it reaches, how far the eye stands, how much that looks down and
// how much it wanders.
uniform vec4 uView;
#define REACH uView.x
#define AWAY uView.y
#define PITCH uView.z
#define SWAY uView.w

const float PI = 3.14159265;

struct Spot {
    vec3 at;
    // For the matter: a colour's place, light of its own, how deep in a hollow
    // it lies (0 deep, 1 open) and one number more.
    vec4 skin;
};

uvec3 mixed(uvec3 v) {
    v = v * 1664525u + 1013904223u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    v ^= v >> 16u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    return v;
}
vec3 rnd3(vec3 p) { return vec3(mixed(uvec3(ivec3(floor(p)) + 32768))) * (1.0 / 4294967295.0); }
vec4 rnd4(float n, float salt) {
    vec3 a = rnd3(vec3(n, salt, floor(uSeed * 4096.0)));
    return vec4(a, rnd3(vec3(n, salt + 77.0, 5.0)).x);
}
vec3 about(vec3 p, vec3 axis, float a) { return p * cos(a) + cross(axis, p) * sin(a) + axis * dot(axis, p) * (1.0 - cos(a)); }

mat3 rotated(float a) { return mat3(cos(a), 0.0, -sin(a), 0.0, 1.0, 0.0, sin(a), 0.0, cos(a)); }

// The eye goes round on its own, never twice the same way and with or without
// music, and the drums rock it.
mat3 looking(float pitch, float sway) {
    // A sheet seen from above has to fill the picture, so there it turns less.
    float over = step(1.1, pitch), less = 1.0 - 0.75 * over;
    float a = mix(uSeed * TAU, (uSeed - 0.5) * 0.3, over) + sway * less * (0.9 * sin(uTime * 0.105 + uSeed * 9.0) + 0.35 * sin(uTime * 0.233)) + (0.10 + 0.16 * less) * uHand.x * uHand.z;
    float b = pitch + 0.16 * less * sin(uTime * 0.149 + uSeed * 20.0) - (0.04 + 0.12 * less) * uHand.y * uHand.z + 0.012 * uKick;
    float c = 0.18 * less * sin(uTime * 0.083 + uSeed * 31.0) + 0.010 * uSnare * uSide;
    mat3 y = mat3(cos(a), 0.0, sin(a), 0.0, 1.0, 0.0, -sin(a), 0.0, cos(a));
    mat3 x = mat3(1.0, 0.0, 0.0, 0.0, cos(b), sin(b), 0.0, -sin(b), cos(b));
    mat3 z = mat3(cos(c), sin(c), 0.0, -sin(c), cos(c), 0.0, 0.0, 0.0, 1.0);
    return z * x * y;
}
const vec3 SUN = vec3(-0.5145, 0.6860, 0.5145);
// The picture as the light sees it, `REACH` wide on each side.
vec3 fromSun(vec3 p) {
    vec3 x = normalize(cross(vec3(0.0, 1.0, 0.0), SUN)), y = cross(SUN, x);
    return vec3(dot(p, x), dot(p, y), dot(p, SUN)) / REACH;
}

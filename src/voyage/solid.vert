out vec3 vAt, vNormal;
out vec2 vU;
out vec4 vSkin;
flat out float vPart;

vec3 placed(vec2 u, float part, mat3 eye, out vec4 skin) {
    Spot s = form(u, part);
    skin = s.skin;
    vec3 p = eye * s.at + (PITCH > 1.1 ? 0.0 : 0.09 * AWAY) * vec3(sin(uSeed * 40.0), 0.6 * cos(uSeed * 57.0), 0.0);
    // The hand on the glass: matter moves out of its way and rises round it.
    float depth = max(AWAY - p.z, 0.3);
    vec2 d = p.xy - uHand.xy * depth / 1.7;
    float near = exp(-dot(d, d) / (0.040 * depth * depth + 0.05)) * uHand.z;
    p.xy += (d * 0.75 + vec2(-d.y, d.x) * 0.55) * near;
    p.z += near * (0.55 + 0.20 * uKick - 1.9 * uHand.w);
    return p;
}

void main() {
    int rows = int(uGrid.y), row = gl_InstanceID % rows;
    vPart = float(gl_InstanceID / rows);
    vec2 u = vec2(float(gl_VertexID >> 1) / uGrid.x, (float(row) + float(gl_VertexID & 1)) / uGrid.y);
    mat3 eye = looking(PITCH, SWAY);
    vec3 p = placed(u, vPart, eye, vSkin);
    vU = u;
    vAt = p;
    if (uFromLight == 1) {
        vec3 s = fromSun(p);
        gl_Position = vec4(s.xy, -s.z * 0.5, 1.0);
        return;
    }
    vNormal = vec3(0.0, 0.0, 1.0);
#ifdef HAIR
    vec4 none;
    vNormal = placed(u + vec2(u.x > 0.5 ? -0.05 : 0.05, 0.0), vPart, eye, none) - p;
#elif !defined(FLAT)
    vec2 e = 0.35 / uGrid.xy;
    // Never past an end, where a closed form would fold onto itself.
    e *= vec2(u.x > 1.0 - 1.5 * e.x ? -1.0 : 1.0, u.y > 1.0 - 1.5 * e.y ? -1.0 : 1.0);
    vec4 no;
    vec3 a = placed(u + vec2(e.x, 0.0), vPart, eye, no) - p, b = placed(u + vec2(0.0, e.y), vPart, eye, no) - p;
    vec3 n = cross(a, b);
    float l = length(n);
    if (l > 1e-12) vNormal = n / l;
#endif
    // It also comes and goes, though a sheet only comes: its ends stay out of
    // sight.
    float nearer = 0.5 + 0.5 * sin(uTime * 0.127 + uSeed * 44.0);
    float depth = AWAY * (1.0 - (PITCH > 1.1 ? 0.10 * nearer : 0.16 * (nearer - 0.35))) - p.z;
    gl_Position = vec4(p.xy * vec2(1.7 / uAspect, 1.7), depth * 1.005 - 0.2005, depth);
}

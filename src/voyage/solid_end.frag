float lit(vec3 p, vec3 n) {
    vec3 s = fromSun(p + n * 0.012 * REACH) ;
    vec3 at = vec3(s.xy, -s.z * 0.5) * 0.5 + 0.5;
    if (any(greaterThan(abs(s.xy), vec2(0.995)))) return 1.0;
    float turn = hash(gl_FragCoord.xy) * TAU, sum = 0.0;
    for (int i = 0; i < 5; i++) {
        float a = float(i) * 2.399963 + turn, r = sqrt((float(i) + 0.5) / 5.0) * 0.0060;
        sum += texture(uShadow, vec3(at.xy + r * vec2(cos(a), sin(a)), at.z - 0.0016 - r * 0.25));
    }
    return sum / 5.0;
}
float box(vec2 p, vec2 half_, float soft) { vec2 d = abs(p) - half_; return smoothstep(soft, -soft, max(d.x, d.y)); }
// The room it stands in: dark, with three large lamps in the cover's colours.
vec3 room(vec3 r, float rough) {
    float soft = 0.05 + 0.75 * rough;
    vec3 c = mix(uPal[0], uPal[1], 0.5 + 0.5 * r.x) * (0.035 + 0.060 * smoothstep(-0.6, 1.0, r.y));
    vec3 a = r * rotated(0.026 * uTime);
    float gain = 1.0 - 0.45 * rough;
    if (a.y > 0.02) c += mix(vec3(1.0), uPal[3], 0.35) * box(a.xz / a.y - vec2(-0.7, 0.5), vec2(0.75, 0.16) , soft) * 3.2 * gain;
    if (a.x > 0.02) c += mix(uPal[2], vec3(1.0), 0.25) * box(a.yz / a.x - vec2(0.15, 0.25), vec2(1.1, 0.13), soft) * 3.0 * gain;
    if (a.x < -0.02) c += mix(uPal[1], vec3(1.0), 0.10) * box(a.yz / -a.x - vec2(0.3, 0.1), vec2(0.35, 0.55), soft) * 1.9 * gain;
    if (a.z > 0.02) c += uPal[0] * box(a.xy / a.z - vec2(0.2, 1.5), vec2(1.7, 0.22), soft) * 1.5 * gain;
    return c;
}
float ggx(float nh, float rough) { float a = rough * rough, d = nh * nh * (a * a - 1.0) + 1.0; return a * a / (PI * d * d + 1e-5); }

void main() {
    vec3 v = normalize(vec3(0.0, 0.0, AWAY) - vAt);
#ifdef FLAT
    vec3 n = normalize(cross(dFdx(vAt), dFdy(vAt)));
#elif defined(HAIR)
    // A bristle is round, though it is drawn flat.
    vec3 way = normalize(vNormal), n = normalize(cross(way, cross(v, way)) + 0.75 * cross(way, v) * (clamp(vU.y, 0.0, 1.0) * 2.0 - 1.0));
#else
    vec3 n = normalize(vNormal);
#endif
    if (dot(n, v) < 0.0) n = -n;
    Matter m = matter(n, v);
    vec3 b = normalize(m.normal);
    if (dot(b, v) < 0.02) b = normalize(b + v * (0.04 - dot(b, v)));
    float nv = clamp(dot(b, v), 0.02, 1.0), shade = lit(vAt, n), nl = dot(b, SUN), cave = clamp(vSkin.z, 0.0, 1.0);
    vec3 h = normalize(SUN + v);
    float edge = pow(1.0 - nv, 5.0);
#ifdef HAIR
    // Too thin to mirror anything.
    edge = 0.0;
#endif
    if (m.film > 0.0) {
        vec3 turn = 0.5 + 0.5 * cos(TAU * (vec3(0.0, 0.33, 0.67) + 1.25 * nv + 0.6 * vSkin.x));
        m.base = mix(m.base, m.base * 0.35 + turn * (0.25 + 0.75 * mix(uPal[2], uPal[3], turn.g)), m.film);
    }
    vec3 f0 = mix(vec3(0.045), m.base, m.metal), f = f0 + (max(vec3(1.0 - m.rough), f0) - f0) * edge;
    vec3 white = mix(vec3(1.0, 0.95, 0.88), uPal[3], 0.18);
    // The lamp wraps round what lets light through.
    float round_ = clamp((nl + 0.45 * m.thin) / (1.0 + 0.45 * m.thin), 0.0, 1.0);
    vec3 rough_ = m.base * (1.0 - m.metal);
    vec3 c = rough_ * white * round_ * mix(shade, 1.0, 0.25 * m.thin) * 1.75;
    c += rough_ * m.thin * pow(clamp(dot(-SUN, v) * 0.5 + 0.55, 0.0, 1.0), 2.0) * 0.8 * (0.4 + 0.6 * shade);
    c += rough_ * (mix(uPal[1], vec3(0.6), 0.5) * (0.16 + 0.14 * b.y) + uPal[2] * 0.25 * max(-b.x, 0.0) + uPal[0] * 0.20 * max(b.x, 0.0)) * cave;
    float k = m.rough * m.rough * 0.5, g = 1.0 / ((nv * (1.0 - k) + k) * (max(nl, 0.0) * (1.0 - k) + k) * 4.0 + 1e-3);
    c += min(ggx(max(dot(b, h), 0.0), max(m.rough, 0.08)) * g * max(nl, 0.0), 14.0) * f * white * shade * 1.6;
    vec3 r = reflect(-v, b);
    c += room(r, m.rough) * f * cave * (0.55 + 0.45 * shade);
    if (m.coat > 0.0) {
        vec3 w = reflect(-v, n);
        float fc = 0.04 + 0.96 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0);
        c = c * (1.0 - fc * m.coat) + room(w, 0.03) * fc * m.coat * cave + min(ggx(max(dot(n, h), 0.0), 0.10), 30.0) * 0.05 * m.coat * shade * max(dot(n, SUN), 0.0) * white;
    }
    c *= 0.30 + 0.70 * cave;
    c += m.glow;
    // Far things sink into the dark of the room.
    float depth = AWAY - vAt.z;
    c = mix(c, uPal[0] * 0.012, 1.0 - exp(-pow(max(depth - AWAY * 0.85, 0.0) / (REACH * 0.95), 2.0)));
    if (!(c.r + c.g + c.b < 1e4)) c = vec3(0.0);
    color = vec4(min(c, vec3(7.0)) * 0.9, depth);
}

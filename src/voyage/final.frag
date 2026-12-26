// The design, what it leaves behind and the glow of both, through a lens that
// feels the music too. `uBlur` turns it all into a backdrop for the cover and
// the words.
uniform sampler2D uScene, uTrail, uGlow1, uGlow2, uGlow3, uGlow4, uMeter;
uniform float uBlur, uSky, uTrailGain, uSceneGain;
in vec2 uv;
out vec4 color;

void main() {
    vec2 size = vec2(uAspect, 1.0);
    // The lens: it leans in on the kick and swells with the bass, but only just.
    // What the music does shows in the matter of each design, not in a zoom
    // over all of them. A cut here would look like a fault.
    float calm = 1.0 - uBlur, vFull = texture(uMeter, vec2(0.5)).r;
    vec2 q = (uv - 0.5) * size;
    float near2 = dot(q, q);
    float push = 0.030 + 0.022 * uKick - 0.008 * uWind + 0.022 * uBass * (1.05 - near2);
    vec2 to = rot(0.008 * uSnare * uSide * calm) * q * (1.0 - push * calm);
    float boil = calm * uChaos * max(uKick, uSnare);
    if (boil > 0.002) {
        vec2 slow = vec2(noise(vec3(q * 2.7, uFlow * 0.7)), noise(vec3(q * 2.7 + 9.0, uFlow * 0.7))) - 0.5;
        vec2 fast = vec2(noise(vec3(q * 7.0 + 3.0, uFlow * 1.3)), noise(vec3(q * 7.0 + 17.0, uFlow * 1.3))) - 0.5;
        to += (slow * 0.050 + fast * 0.012) * boil;
    }
    vec2 at = inside(0.5 + to / size);
    vec2 split = (uv - 0.5) * (0.0010 + 0.0040 * uSnare + 0.0045 * uChaos) * calm;

    vec2 p = (at - 0.5) * size;
    vec3 back = vec3(0.0);
    if (uSky > 0.0) {
        float t = uFlow * 0.05;
        vec2 w = vec2(cloud(p * 1.5 + t), cloud(p * 1.5 - t + 5.2));
        float n = cloud(p * 1.7 + 2.1 * w + vec2(t * 0.6, -t));
        vec3 sky = mix(uPal[0], uPal[1], smoothstep(0.30, 0.75, w.y));
        sky = mix(sky, uPal[2], smoothstep(0.45, 0.85, w.x) * 0.7);
        back = uSky * sky * (0.006 + smoothstep(0.40, 0.98, n) * (0.07 + 0.06 * uLow));
    }
    vec3 near = texture(uGlow1, at).rgb * 0.13 + texture(uGlow2, at).rgb * 0.17;
    vec3 wide = texture(uGlow3, at).rgb * 0.16 + texture(uGlow4, at).rgb * 0.20;
    vec3 sharp = vec3(texture(uScene, at + split).r, texture(uScene, at).g, texture(uScene, at - split).b) * uSceneGain;
    sharp += vec3(texture(uTrail, at + split).r, texture(uTrail, at).g, texture(uTrail, at - split).b) * uTrailGain;
    // A snare is crisp, a cymbal glitters and a kick glows.
    sharp *= 1.0 + 0.22 * uSnare * calm;
    sharp += sharp * min(sharp, 2.0) * uHat * 0.22 * calm;
    vec3 c = back + sharp + (near + wide) * (0.50 + 0.16 * uKick);
    // A full picture takes less light and gets deeper blacks. A drum shows in
    // how things move: the light holds back a little, or it would flash.
    float hold = min(1.0, pow(0.085 / max(vFull, 1e-3), 0.72));
    float hit = 1.0 - 0.14 * uKick - 0.10 * uSnare;
    c = max(c * hold * hit - min(vFull * hold, 0.30) * 0.22, 0.0);
    if (uBlur > 0.0) {
        // Out of focus: shapes and colours stay, fine lines do not.
        vec3 soft = vec3(0.0);
        for (int i = 0; i < 20; i++) {
            float turn = float(i) * 2.399963, r = 0.030 * sqrt((float(i) + 0.5) / 20.0);
            vec2 to = uv + r * vec2(cos(turn) / uAspect, sin(turn));
            soft += texture(uGlow4, to).rgb * 0.65 + texture(uGlow3, to).rgb * 0.35;
        }
        vec3 haze = back * 1.4 + soft / 20.0 * hold * (0.85 + 0.6 * uKick);
        // Darks sink without an edge.
        float level = max(haze.r, max(haze.g, haze.b));
        haze *= 0.50 * level / (level + min(vFull * hold, 0.30) * 0.90);
        c = mix(c, haze + 0.010 * uPal[0], uBlur);
    }

    c *= mix(1.0, 0.50, smoothstep(0.35, 1.15, length((uv - 0.5) * size)));
    // Bright light keeps its colour as it nears white.
    float top = max(c.r, max(c.g, c.b));
    // And the dark stays deep.
    c *= top / (top + mix(0.035, 0.022, uBlur));
    top = max(c.r, max(c.g, c.b));
    c = c * 2.5 / (1.0 + top * 1.9);
    c = mix(c, vec3(top / (1.0 + top)), smoothstep(1.6, 6.0, top) * 0.6);
    c = pow(max(c, 0.0), vec3(1.0 / 2.2));
    // Behind words it never gets light enough to hide them.
    float grey = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = max(mix(vec3(grey), c, 1.0 + 0.30 * uBlur), 0.0);
    c *= mix(1.0, 1.0 / pow(1.0 + pow(grey / 0.30, 4.0), 0.25), uBlur);
    float grain = hash(gl_FragCoord.xy + fract(uTime) * 61.0) - 0.5;
    c += grain * (1.0 / 160.0 + 0.03 * uChaos * calm * grey);
    color = vec4(c, 1.0);
}

in vec2 uv;
out vec4 color;
void main() {
    vec2 p = (uv - 0.5) * vec2(uAspect, 1.0) * 2.0;
    // The hand on the glass bends what is under it, and a press sends it off.
    vec2 d = p - uHand.xy;
    float near = exp(-dot(d, d) * 4.0) * uHand.z, l = length(d);
    p = uHand.xy + rot(0.95 * near) * d * (1.0 - 0.55 * near + 0.16 * uHand.w * sin(l * 14.0 - uHand.w * 9.0) * exp(-l * l * 2.5));
    // Its own slow way across the picture, with or without music.
    float way = uTime * 0.11 + uSeed * 40.0;
    p = rot(0.10 * sin(way * 0.83)) * p * (1.0 - 0.07 * sin(way)) + vec2(0.15 * sin(way * 0.71), 0.09 * cos(way * 1.13));
    vec3 c = scene(p);
    // One broken point would spread through the trails and the glow.
    if (!(c.r + c.g + c.b < 1e4)) c = vec3(0.0);
    color = vec4(clamp(c, 0.0, 12.0), 1.0);
}

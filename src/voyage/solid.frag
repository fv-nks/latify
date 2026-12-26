uniform sampler2DShadow uShadow;
in vec3 vAt, vNormal;
in vec2 vU;
in vec4 vSkin;
flat in float vPart;
out vec4 color;

// What a thing is made of.
struct Matter {
    vec3 base;
    float metal, rough;
    // A clear layer on top, light that goes through, light of its own.
    float coat, thin;
    vec3 glow;
    // Colour that turns with the angle.
    float film;
    vec3 normal;
};

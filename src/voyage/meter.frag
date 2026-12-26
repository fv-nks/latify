uniform float uFollow;
flat in float vFull;
out vec4 color;
void main() { color = vec4(vec3(vFull), uFollow); }

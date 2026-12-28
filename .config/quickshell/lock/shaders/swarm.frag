#version 440
// Draws the swarm from the pictures of login-background: see picture.rs for their pixels.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // Size of the screen, in cells
    vec2 grid;
    // Number of characters in the alphabet picture
    float alphabetLength;
    vec4 water;
};
layout(binding = 1) uniform sampler2D cells;
// All characters in one row, each three cells wide: two for the character, and half a cell free on each side, so
// that neighbours do not touch
layout(binding = 2) uniform sampler2D alphabet;

void main() {
    vec2 place = qt_TexCoord0 * grid;
    ivec2 here = ivec2(floor(place));
    vec3 colour = water.rgb;
    // A character starts in its cell and can reach the next row and the next two columns
    for (int up = 1; up >= 0; up--) {
        for (int left = 2; left >= 0; left--) {
            ivec2 cell = here - ivec2(left, up);
            if (cell.x < 0 || cell.y < 0) continue;
            vec4 glyph = texelFetch(cells, ivec2(cell.x * 2, cell.y), 0);
            float index = floor(glyph.r * 255.0 + 0.5) - 1.0;
            if (index < 0.0) continue;
            vec2 inside = place - vec2(cell) - glyph.gb * 255.0 / 256.0;
            if (inside.x < 0.0 || inside.x >= 2.0 || inside.y < 0.0 || inside.y >= 1.0) continue;
            float ink = texture(alphabet, vec2((index + (inside.x + 0.5) / 3.0) / alphabetLength, inside.y)).a;
            colour = mix(colour, texelFetch(cells, ivec2(cell.x * 2 + 1, cell.y), 0).rgb, ink);
        }
    }
    fragColor = vec4(colour, 1.0) * qt_Opacity;
}

#version 440
// The ring, in flat colours: a band, a scale that turns slowly around it, and a lit part for each of the last keys.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // Side of the square, in pixels
    float side;
    float radius;
    float thickness;
    float seconds;
    vec4 disc;
    vec4 ring;
    vec4 letterColour;
    vec4 deleteColour;
    // The last four keys: where each one lights the ring (in turns), how much, and whether it deleted a letter
    vec4 keyPlaces;
    vec4 keyLights;
    vec4 keyDeletes;
};

const float TURN = 6.28318530718;
// Same length as in swaylock: a sixth of a turn
const float KEY_LENGTH = 1.0 / 6.0;
const float SCALE_MARKS = 120.0;
const float MARKS_PER_LONG_MARK = 10.0;

// 1 inside of a band, with soft edges
float band(float distance, float halfWidth) {
    return 1.0 - smoothstep(halfWidth - 0.8, halfWidth + 0.8, abs(distance));
}

void main() {
    vec2 place = (qt_TexCoord0 - 0.5) * side;
    float fromCentre = length(place);
    float fromRing = fromCentre - radius;
    // In turns, clockwise from the right, as in swaylock
    float angle = fract(atan(place.y, place.x) / TURN);

    // Qt gives and expects colours that are already multiplied by their opacity
    vec4 result = disc * (1.0 - smoothstep(-1.0, 1.0, fromRing));

    float turned = (angle + seconds * 0.003) * SCALE_MARKS;
    float fromMark = abs(fract(turned) - 0.5) * TURN * radius / SCALE_MARKS;
    float isLong = step(mod(floor(turned), MARKS_PER_LONG_MARK), 0.5);
    float halfLength = radius * mix(0.01, 0.022, isLong);
    float scale = band(fromMark, 0.8) * band(fromRing - thickness * 0.5 - radius * 0.025 - halfLength, halfLength);
    result = mix(result, vec4(ring.rgb, 1.0), scale * 0.8);

    result = mix(result, vec4(ring.rgb, 1.0), band(fromRing, thickness * 0.5));

    // From the oldest to the newest, so that the newest is on top
    for (int key = 3; key >= 0; key--) {
        // Distance to the middle of the lit part, in pixels along the ring
        float along = abs(fract(angle - keyPlaces[key] - KEY_LENGTH * 0.5 + 0.5) - 0.5) * TURN * radius;
        float part = band(along, KEY_LENGTH * 0.5 * TURN * radius) * keyLights[key];
        vec4 colour = vec4(mix(letterColour.rgb, deleteColour.rgb, keyDeletes[key]), 1.0);
        result = mix(result, colour, part * max(band(fromRing, thickness * 0.5), scale));
    }
    fragColor = result * qt_Opacity;
}

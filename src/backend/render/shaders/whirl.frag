#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

// The size of the window, if its diagonal is 1. With a pull: if its farthest corner is 1 away from the hole.
uniform vec2 window;
// Its corners, in the same unit.
uniform float radius;
// From the coordinates of the texture to a spot in the whirlpool, which has a radius of 1.
uniform mat3 view;
// The size of a pixel in there.
uniform float pixel;
// From 0, the whole window, to 1, all of it swallowed.
uniform float gone;
// Where the middle of the window is, seen from the hole that pulls it in. Zero if it vanishes into its own middle.
uniform vec2 pull;
// Above 0 the texture is the blurred background, and this is how much of it shows through the window.
uniform float glass;

const float PI = 3.14159265;

vec2 turned(vec2 spot, float angle) {
    return mat2(cos(angle), sin(angle), -sin(angle), cos(angle)) * spot;
}

// Where the part of the window that is at this spot now came from, seen from the middle of the window.
vec2 before_the_pull(vec2 spot) {
    float now = max(length(spot), 0.0001);
    // Everything falls, but what is closest to the hole falls in first.
    float before = pow(pow(now, 2.2) + pow(gone, 1.8), 1.0 / 2.2);
    float fallen = 1.0 - now / before;
    // The stream winds on its way in, first to the side that is away from the edge of the screen.
    float side = pull.x * pull.y > 0.0 ? -1.0 : 1.0;
    float wind = side * 4.0 * fallen * fallen * (1.0 - fallen) * sin(5.5 * fallen + 3.5 * gone);
    // It ends straight above the hole, or it would slide along the bar and over the other icons.
    // shortcut: or straight below it, a bar on the left or right would need the stream to end beside the hole
    wind += fallen * fallen * fallen * atan(pull.x * sign(pull.y), abs(pull.y));
    float angle = atan(pull.x * spot.y - pull.y * spot.x, dot(pull, spot)) - wind;
    angle = mod(angle + PI, 2.0 * PI) - PI;
    // It gets narrow too, unless the window is all around the hole: that would tear it open.
    if (any(greaterThan(abs(pull), 0.5 * window))) {
        angle /= 1.0 - 0.87 * mix(gone * gone, 1.0, fallen);
        if (abs(angle) > PI) {
            return window;
        }
    }
    return before * turned(normalize(pull), angle) - pull;
}

vec2 before_the_whirl(vec2 spot) {
    float far = length(spot);
    float turn = 9.0 * gone * pow(max(1.0 - far, 0.0), 1.5);
    // The middle is swallowed first.
    return 0.5 * turned(spot, turn) * pow(max(far, 0.0001), 0.5 * gone);
}

vec4 window_at(vec2 spot) {
    vec2 from = pull == vec2(0.0) ? before_the_whirl(spot) : before_the_pull(spot);
    if (length(max(abs(from) - 0.5 * window + radius, 0.0)) > radius) {
        return vec4(0.0);
    }
    return glass > 0.0 ? vec4(1.0) : texture2D(tex, from / window + 0.5);
}

void main() {
    vec2 spot = (view * vec3(v_coords, 1.0)).xy;
    // Four looks per pixel, or the small parts sparkle.
    vec2 near = pixel * vec2(0.125, 0.375);
    vec4 color = window_at(spot + near) + window_at(spot - near)
        + window_at(spot + vec2(near.y, -near.x)) + window_at(spot + vec2(-near.y, near.x));
    color *= 0.25 * alpha;
    gl_FragColor = glass > 0.0 ? color * glass * texture2D(tex, v_coords) : color;
}

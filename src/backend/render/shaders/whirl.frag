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

// The size of the window, if its diagonal is 1.
uniform vec2 window;
// Its corners, in the same unit.
uniform float radius;
// From the coordinates of the texture to a spot in the whirlpool, which has a radius of 1.
uniform mat3 view;
// The size of a pixel in there.
uniform float pixel;
// From 0, the whole window, to 1, all of it swallowed.
uniform float gone;
// Above 0 the texture is the blurred background, and this is how much of it shows through the window.
uniform float glass;

vec4 window_at(vec2 spot) {
    float far = length(spot);
    float turn = 9.0 * gone * pow(max(1.0 - far, 0.0), 1.5);
    mat2 twist = mat2(cos(turn), sin(turn), -sin(turn), cos(turn));
    // The middle is swallowed first.
    vec2 from = 0.5 * twist * spot * pow(max(far, 0.0001), 0.5 * gone);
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

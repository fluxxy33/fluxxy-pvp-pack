#version 330

// Leaves a fading trail behind all that moves: this picture over what stays of those before.

uniform sampler2D InSampler;
uniform sampler2D BeforeSampler;

// x: how much of the picture before stays.
layout(std140) uniform HorizonModEffect {
    vec4 Cue;
};

in vec2 texCoord;
out vec4 fragColor;

void main() {
    vec4 now = texture(InSampler, texCoord);
    vec3 before = texture(BeforeSampler, texCoord).rgb;
    vec3 mixed = mix(now.rgb, before, Cue.x);
    // Rounded to a byte, the last of a trail would never go: it is dropped.
    vec3 seen = step(vec3(3.0 / 255.0), abs(before - now.rgb));
    fragColor = vec4(mix(now.rgb, mixed, seen), now.a);
}

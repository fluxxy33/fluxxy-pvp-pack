#version 330

// Blurs the picture along the way each point of it moved as the view turned.

uniform sampler2D InSampler;
uniform sampler2D DepthSampler;

// xyz: the turn during the exposure, an axis in camera space as long as its angle.
// w: the tangent of half the field of view; negative to blur the hand too.
layout(std140) uniform HorizonModEffect {
    vec4 Cue;
};

in vec2 texCoord;
out vec4 fragColor;

// Depth is reversed: 0 is the sky, this is a block away. The hand is drawn on a depth of its own,
// so the world is all 0 then, except under HDR or a render scale: there what is this near is sharp.
const float HAND = 0.05;
const int MOST = 24;

float world(vec2 at) {
    return Cue.w < 0.0 || texture(DepthSampler, at).r < HAND ? 1.0 : 0.0;
}

void main() {
    vec4 here = texture(InSampler, texCoord);
    if (world(texCoord) == 0.0) {
        fragColor = here;
        return;
    }
    vec2 size = vec2(textureSize(InSampler, 0));
    vec2 lens = abs(Cue.w) * vec2(size.x / size.y, 1.0);
    vec3 ray = vec3((texCoord * 2.0 - 1.0) * lens, -1.0);
    vec3 moved = ray + cross(Cue.xyz, ray);
    vec2 streak = (moved.xy / max(-moved.z, 0.1)) / lens * 0.5 + 0.5 - texCoord;
    float pixels = length(streak * size);
    if (pixels < 1.0) {
        fragColor = here;
        return;
    }
    int count = int(clamp(pixels * 0.5, 4.0, float(MOST)));
    // Each pixel starts elsewhere on its streak: a fine grain rather than ghosts of every edge.
    float start = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    vec3 sum = here.rgb;
    float total = 1.0;
    for (int i = 0; i < count; i++) {
        vec2 at = texCoord + streak * ((float(i) + start) / float(count) - 0.5);
        if (at.x < 0.0 || at.y < 0.0 || at.x > 1.0 || at.y > 1.0) {
            continue;
        }
        float weight = world(at);
        sum += texture(InSampler, at).rgb * weight;
        total += weight;
    }
    fragColor = vec4(sum / total, here.a);
}

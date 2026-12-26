// What is under the Earth in the world view while that opens and closes: the drop in the colour of
// the main section, and its shadow.

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    let s = Drop(params.body, params.button, params.room);
    let cover = clamp(0.5 - drop_field(p, s) * aw_box.scale, 0.0, 1.0);
    let under = drop_field(p - vec2<f32>(0.0, 8.0), s);
    let shade = params.wet * 0.28 * pow(smoothstep(34.0, -10.0, under), 1.7);
    return params.color * cover + vec4<f32>(0.0, 0.0, 0.0, shade) * (1.0 - cover);
}

// What is in the drops of the alarms and around them: the system colour where one rings within a day,
// and a line around one that is picked. The glass is ShojiWM's. Lengths are logical pixels.

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale + params.origin;
    var a = 0.0;
    for (var i = 0; i < i32(params.count); i++) {
        let b = params.drops[i];
        let far = length(p - b.xy);
        a = max(a, clamp(0.5 - (far - b.w) * aw_box.scale, 0.0, 1.0) * min(b.w, 1.0));
        a = max(a, clamp(0.5 - (abs(far - b.z - 3.5) - 1.25) * aw_box.scale, 0.0, 1.0) * params.inks[i].y);
    }
    return vec4<f32>(params.accent, 1.0) * a;
}

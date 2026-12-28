// Something to look at through glass: soft colours with sharp lines over them.

fn blob(p: vec2<f32>, at: vec2<f32>, r: f32) -> f32 {
    return smoothstep(r, 0.0, length(p - at));
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    var c = vec3<f32>(0.13, 0.20, 0.33);
    c = mix(c, vec3<f32>(0.90, 0.45, 0.60), blob(p, vec2<f32>(90.0, 20.0), 230.0));
    c = mix(c, vec3<f32>(0.98, 0.72, 0.36), blob(p, vec2<f32>(430.0, 190.0), 230.0));
    c = mix(c, vec3<f32>(0.20, 0.66, 0.62), blob(p, vec2<f32>(690.0, 30.0), 260.0));
    let across = (p.x + p.y * 0.7) / 42.0;
    let line = abs(fract(across) - 0.5) * 42.0 - 1.5;
    let light = vec3<f32>(step(1.0, floor(across) - 2.0 * floor(floor(across) * 0.5)));
    return vec4<f32>(mix(c, light, clamp(0.5 - line * aw_box.scale, 0.0, 1.0) * 0.8), 1.0);
}

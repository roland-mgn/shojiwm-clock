// How much of a list is there at a line of pixels: it melts away where it scrolls out of view, without
// a line to be seen at either end. `ends` is where the top edge starts and how far it reaches down, and
// where the bottom one ends and how far it reaches up. `much` is how far each of the two is there.
fn melt(y: f32, ends: vec4<f32>, much: vec2<f32>) -> f32 {
    let t = clamp(vec2<f32>((y - ends.x) / ends.y, (ends.z - y) / ends.w), vec2<f32>(0.0), vec2<f32>(1.0));
    let s = mix(vec2<f32>(1.0), t * t * t * (t * (t * 6.0 - 15.0) + 10.0), much);
    return s.x * s.y;
}

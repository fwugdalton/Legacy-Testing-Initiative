// Draws the level. Colors are linear here; the target converts them to sRGB.

struct View {
    // Takes a position in blocks to the screen.
    matrix: mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var materials: texture_2d_array<f32>;
@group(0) @binding(2) var material_sampler: sampler;

struct SurfaceInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) material: u32,
    @location(3) light: f32,
}

struct SurfaceOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) material: u32,
    @location(2) light: f32,
}

@vertex
fn surface_vertex(input: SurfaceInput) -> SurfaceOutput {
    var output: SurfaceOutput;
    output.position = view.matrix * vec4(input.position, 1.0);
    output.uv = input.uv;
    output.material = input.material;
    output.light = input.light;
    return output;
}

@fragment
fn surface_fragment(input: SurfaceOutput) -> @location(0) vec4<f32> {
    let sample = textureSample(materials, material_sampler, input.uv, input.material);
    let texel = sample.rgb;

    // Grid line at the border of each block, about one and a half pixels wide
    // at any distance.
    let to_border = 0.5 - abs(fract(input.uv) - 0.5);
    let pixels = to_border / max(fwidth(input.uv), vec2(1e-6));
    let line = 1.0 - clamp(min(pixels.x, pixels.y) - 0.5, 0.0, 1.0);
    // Far away the lines would merge into a solid color, so they fade out.
    let density = max(fwidth(input.uv).x, fwidth(input.uv).y);
    // Only the first five materials cover blocks. The others are for models.
    let on_block = select(0.0, 1.0, input.material < 5u);
    let strength = on_block * line * 0.55 * (1.0 - smoothstep(0.05, 0.25, density));

    // Holes in the textures of models, such as around the digits of a sign.
    if sample.a < 0.5 {
        discard;
    }

    // The textures are dark because the game lights them. The factor makes up
    // for the missing lamps.
    var lit = texel * abs(input.light) * 1.9;
    // A negative light marks what has a problem.
    if input.light < 0.0 {
        let gray = dot(lit, vec3(0.3, 0.6, 0.1));
        lit = vec3(0.25 + gray, 0.15 * gray, 0.12 * gray);
    }
    return vec4(mix(lit, vec3(0.02, 0.05, 0.08), strength), 1.0);
}

struct ColorInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
}

struct ColorOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn color_vertex(input: ColorInput) -> ColorOutput {
    var output: ColorOutput;
    output.position = view.matrix * vec4(input.position, 1.0);
    output.color = input.color;
    return output;
}

@fragment
fn color_fragment(input: ColorOutput) -> @location(0) vec4<f32> {
    return input.color;
}

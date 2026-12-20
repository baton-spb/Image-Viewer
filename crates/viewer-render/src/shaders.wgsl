// ============================================================================
// Neo Glass Windows Image Viewer — WGSL GPU Shaders
// 1. Ambient Neo Glass Backdrop (adaptive palette glow + anti-banding grain)
// 2. High-Precision Image Viewport (Nearest / Bilinear / Catmull-Rom / Lanczos3)
// 3. GPU Mipmap Chain Downsampler
// ============================================================================

struct AmbientUniforms {
    viewport: vec2<f32>,
    time_sec: f32,
    is_light: f32,
    primary: vec4<f32>,    // rgb + ambient_strength
    secondary: vec4<f32>,  // rgb + grain_strength
    accent: vec4<f32>,     // rgb + glass_opacity
};

@group(0) @binding(0)
var<uniform> u_ambient: AmbientUniforms;

struct FullscreenOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) vid: u32) -> FullscreenOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -3.0),
        vec2<f32>(-1.0,  1.0),
        vec2<f32>( 3.0,  1.0),
    );
    let p = positions[vid];
    var out: FullscreenOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

fn interleaved_gradient_noise(pixel: vec2<f32>) -> f32 {
    let magic = vec3<f32>(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(pixel, magic.xy)));
}

@fragment
fn fs_ambient(in: FullscreenOut) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let aspect = max(u_ambient.viewport.x / max(u_ambient.viewport.y, 1.0), 0.1);
    let ambient_strength = u_ambient.primary.w;
    let grain_strength = u_ambient.secondary.w;
    let is_light = u_ambient.is_light;

    // Gentle organic drift (time_sec stays constant when Reduced Motion is active)
    let drift_x = sin(u_ambient.time_sec * 0.22) * 0.045;
    let drift_y = cos(u_ambient.time_sec * 0.17) * 0.035;

    let c1 = vec2<f32>(0.24 + drift_x, 0.30 + drift_y);
    let c2 = vec2<f32>(0.76 - drift_x, 0.68 - drift_y);
    let c3 = vec2<f32>(0.50 + drift_y * 0.7, 0.14);
    let c4 = vec2<f32>(0.50 - drift_x * 0.6, 0.88);

    let d1 = length((uv - c1) * vec2<f32>(aspect, 1.0));
    let d2 = length((uv - c2) * vec2<f32>(aspect, 1.0));
    let d3 = length((uv - c3) * vec2<f32>(aspect, 1.0));
    let d4 = length((uv - c4) * vec2<f32>(aspect, 1.0));

    let bloom1 = exp(-d1 * d1 * 2.0);
    let bloom2 = exp(-d2 * d2 * 1.85);
    let bloom3 = exp(-d3 * d3 * 3.1);
    let bloom4 = exp(-d4 * d4 * 2.8);

    // Calm neutral studio charcoal glass vs airy frosted alabaster (calibrated in sRGB space)
    let dark_base = mix(vec3<f32>(0.072, 0.078, 0.092), vec3<f32>(0.046, 0.050, 0.060), uv.y);
    let light_base = mix(vec3<f32>(0.958, 0.965, 0.978), vec3<f32>(0.912, 0.923, 0.942), uv.y);

    let dark_glow =
        u_ambient.primary.rgb * bloom1 * 0.24 +
        u_ambient.secondary.rgb * bloom2 * 0.19 +
        u_ambient.accent.rgb * bloom3 * 0.14 +
        mix(u_ambient.primary.rgb, u_ambient.accent.rgb, 0.5) * bloom4 * 0.09;

    let light_glow =
        (u_ambient.primary.rgb - vec3<f32>(0.5)) * bloom1 * 0.10 +
        (u_ambient.secondary.rgb - vec3<f32>(0.5)) * bloom2 * 0.08 +
        (u_ambient.accent.rgb - vec3<f32>(0.5)) * bloom3 * 0.06 +
        (u_ambient.accent.rgb - vec3<f32>(0.5)) * bloom4 * 0.04;

    let dark_col = dark_base + dark_glow * ambient_strength;
    let light_col = clamp(light_base + light_glow * ambient_strength, vec3<f32>(0.86), vec3<f32>(0.99));

    var col = mix(dark_col, light_col, is_light);

    // Gentle optical vignette keeping focus squarely on the artwork
    let centered = (uv - vec2<f32>(0.5)) * vec2<f32>(1.1, 1.1);
    let vig = 1.0 - dot(centered, centered) * mix(0.22, 0.04, is_light);
    col = col * clamp(vig, 0.72, 1.02);

    // Subtle anti-banding dither
    let noise = (interleaved_gradient_noise(in.pos.xy) - 0.5) * (0.012 * grain_strength + 0.002);
    col = clamp(col + vec3<f32>(noise), vec3<f32>(0.0), vec3<f32>(1.0));

    return vec4<f32>(col, 1.0);
}

// ============================================================================
// High-Precision Image Viewport Shader
// ============================================================================

struct ImageUniforms {
    // Center of tile/image in NDC [-1, 1] and half-size in NDC
    center_ndc: vec2<f32>,
    half_size_ndc: vec2<f32>,
    // Texture dimensions in pixels (w, h), inverse (1/w, 1/h)
    tex_size: vec2<f32>,
    inv_tex_size: vec2<f32>,
    // Screen pixels per texel (used to choose analytical upsampling vs mipmapped downsampling)
    screen_scale: f32,
    // 0 = Nearest, 1 = Bilinear, 2 = Bicubic Catmull-Rom, 3 = Lanczos3
    filter_mode: u32,
    // 0, 1, 2, 3 quarter turns CW
    rotation_steps: u32,
    // bit 0 = flip_h, bit 1 = flip_v
    flip_flags: u32,
    // Fade-in opacity [0..1]
    opacity: f32,
    // Light theme flag for adaptive subtle checkerboard & bounds frame
    is_light: f32,
    // 0 = Clean Canvas (None), 1 = Subtle Checker, 2 = Light Matte, 3 = Dark Matte, 4 = Neutral Gray
    transparency_mode: u32,
    // Cell size in screen pixels for Subtle Checker mode
    checker_cell_px: f32,
    // Non-destructive GPU color grading: (exposure, contrast, saturation, temperature)
    grade_a: vec4<f32>,
    // (sharpness, reserved, reserved, reserved)
    grade_b: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u_img: ImageUniforms;

@group(1) @binding(0)
var t_image: texture_2d<f32>;
@group(1) @binding(1)
var s_linear: sampler;
@group(1) @binding(2)
var s_nearest: sampler;

struct ImageVertOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_image(@builtin(vertex_index) vid: u32) -> ImageVertOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    let c = corners[vid];
    // Expand quad slightly for subtle soft drop shadow framing when zoomed out
    let pos_ndc = u_img.center_ndc + c * u_img.half_size_ndc;

    // Base UV in [0, 1] (top-left origin)
    var uv = vec2<f32>(c.x * 0.5 + 0.5, 0.5 - c.y * 0.5);

    // Apply flips in display space before inverse-rotating into source texture space
    if ((u_img.flip_flags & 1u) != 0u) {
        uv.x = 1.0 - uv.x;
    }
    if ((u_img.flip_flags & 2u) != 0u) {
        uv.y = 1.0 - uv.y;
    }

    // Rotate UV to correspond to clockwise quarter-turns of the displayed image
    let rot = u_img.rotation_steps % 4u;
    if (rot == 1u) {
        uv = vec2<f32>(uv.y, 1.0 - uv.x);
    } else if (rot == 2u) {
        uv = vec2<f32>(1.0 - uv.x, 1.0 - uv.y);
    } else if (rot == 3u) {
        uv = vec2<f32>(1.0 - uv.y, uv.x);
    }

    var out: ImageVertOut;
    out.pos = vec4<f32>(pos_ndc, 0.0, 1.0);
    out.uv = uv;
    return out;
}

fn catmull_rom_weight(x: f32) -> f32 {
    let ax = abs(x);
    if (ax <= 1.0) {
        return (1.5 * ax - 2.5) * ax * ax + 1.0;
    } else if (ax < 2.0) {
        return ((-0.5 * ax + 2.5) * ax - 4.0) * ax + 2.0;
    }
    return 0.0;
}

fn sinc(x: f32) -> f32 {
    let ax = abs(x);
    if (ax < 1e-5) {
        return 1.0;
    }
    let px = 3.14159265359 * ax;
    return sin(px) / px;
}

fn lanczos3_weight(x: f32) -> f32 {
    let ax = abs(x);
    if (ax >= 3.0) {
        return 0.0;
    }
    return sinc(ax) * sinc(ax / 3.0);
}

fn sample_texel(coord: vec2<i32>, max_coord: vec2<i32>) -> vec4<f32> {
    let clamped = clamp(coord, vec2<i32>(0, 0), max_coord);
    return textureLoad(t_image, clamped, 0);
}

fn sample_bicubic(uv: vec2<f32>) -> vec4<f32> {
    let max_coord = vec2<i32>(i32(u_img.tex_size.x) - 1, i32(u_img.tex_size.y) - 1);
    let pos = uv * u_img.tex_size - vec2<f32>(0.5);
    let base = vec2<i32>(floor(pos));
    let frac = pos - vec2<f32>(base);

    // Precompute 1D separable Catmull-Rom weights once (4x fewer polynomial evaluations)
    var wx: array<f32, 4>;
    var wy: array<f32, 4>;
    for (var k: i32 = 0; k < 4; k = k + 1) {
        let d = f32(k - 1);
        wx[k] = catmull_rom_weight(d - frac.x);
        wy[k] = catmull_rom_weight(d - frac.y);
    }

    var acc = vec4<f32>(0.0);
    var wsum = 0.0;
    for (var j: i32 = 0; j < 4; j = j + 1) {
        let row_w = wy[j];
        var row_acc = vec4<f32>(0.0);
        var row_sum = 0.0;
        for (var i: i32 = 0; i < 4; i = i + 1) {
            let w = wx[i];
            row_acc = row_acc + sample_texel(base + vec2<i32>(i - 1, j - 1), max_coord) * w;
            row_sum = row_sum + w;
        }
        acc = acc + row_acc * row_w;
        wsum = wsum + row_sum * row_w;
    }
    return clamp(acc / max(wsum, 1e-5), vec4<f32>(0.0), vec4<f32>(1.0));
}

fn sample_lanczos3(uv: vec2<f32>) -> vec4<f32> {
    let max_coord = vec2<i32>(i32(u_img.tex_size.x) - 1, i32(u_img.tex_size.y) - 1);
    let pos = uv * u_img.tex_size - vec2<f32>(0.5);
    let base = vec2<i32>(floor(pos));
    let frac = pos - vec2<f32>(base);

    // Precompute 1D separable Lanczos3 weights once (12 sin() calls instead of 72 per pixel!)
    var wx: array<f32, 6>;
    var wy: array<f32, 6>;
    for (var k: i32 = 0; k < 6; k = k + 1) {
        let d = f32(k - 2);
        wx[k] = lanczos3_weight(d - frac.x);
        wy[k] = lanczos3_weight(d - frac.y);
    }

    var acc = vec4<f32>(0.0);
    var wsum = 0.0;
    for (var j: i32 = 0; j < 6; j = j + 1) {
        let row_w = wy[j];
        var row_acc = vec4<f32>(0.0);
        var row_sum = 0.0;
        for (var i: i32 = 0; i < 6; i = i + 1) {
            let w = wx[i];
            row_acc = row_acc + sample_texel(base + vec2<i32>(i - 2, j - 2), max_coord) * w;
            row_sum = row_sum + w;
        }
        acc = acc + row_acc * row_w;
        wsum = wsum + row_sum * row_w;
    }
    return clamp(acc / max(wsum, 1e-5), vec4<f32>(0.0), vec4<f32>(1.0));
}

fn linear_to_srgb_channel(c: f32) -> f32 {
    let clamped = clamp(c, 0.0, 1.0);
    if (clamped <= 0.0031308) {
        return clamped * 12.92;
    }
    return 1.055 * pow(clamped, 1.0 / 2.4) - 0.055;
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        linear_to_srgb_channel(rgb.r),
        linear_to_srgb_channel(rgb.g),
        linear_to_srgb_channel(rgb.b),
    );
}

fn srgb_to_linear_channel(c: f32) -> f32 {
    let clamped = clamp(c, 0.0, 1.0);
    if (clamped <= 0.04045) {
        return clamped / 12.92;
    }
    return pow((clamped + 0.055) / 1.055, 2.4);
}

fn srgb_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        srgb_to_linear_channel(rgb.r),
        srgb_to_linear_channel(rgb.g),
        srgb_to_linear_channel(rgb.b),
    );
}

fn apply_color_grade_linear(rgb_lin: vec3<f32>) -> vec3<f32> {
    let exposure = u_img.grade_a.x;
    let contrast = u_img.grade_a.y;
    let saturation = u_img.grade_a.z;
    let temperature = u_img.grade_a.w;
    if (abs(exposure) < 0.002 && abs(contrast) < 0.002 && abs(saturation) < 0.002 && abs(temperature) < 0.002) {
        return rgb_lin;
    }

    let exp_mul = exp2(clamp(exposure, -2.0, 2.0));
    let wb = vec3<f32>(
        max(1.0 + temperature * 0.18, 0.2),
        1.0,
        max(1.0 - temperature * 0.18, 0.2),
    );
    let graded_lin = clamp(rgb_lin * exp_mul * wb, vec3<f32>(0.0), vec3<f32>(4.0));
    var srgb = linear_to_srgb(graded_lin);
    let c_mul = 1.0 + contrast * 0.85;
    srgb = clamp((srgb - vec3<f32>(0.5)) * c_mul + vec3<f32>(0.5), vec3<f32>(0.0), vec3<f32>(1.0));
    let luma = dot(srgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    srgb = clamp(mix(vec3<f32>(luma), srgb, max(1.0 + saturation, 0.0)), vec3<f32>(0.0), vec3<f32>(1.0));
    return srgb_to_linear(srgb);
}

@fragment
fn fs_image(in: ImageVertOut) -> @location(0) vec4<f32> {
    // Both `u_img.filter_mode` and `u_img.screen_scale` are uniform across the draw call,
    // so branching on them preserves WGSL uniform control flow while avoiding redundant taps!
    var texel: vec4<f32>;
    if (u_img.filter_mode == 0u) {
        texel = textureSample(t_image, s_nearest, in.uv);
    } else if (u_img.filter_mode == 1u || u_img.screen_scale < 0.45) {
        // Hardware trilinear mipmaps when minified for alias-free 1-tap performance
        texel = textureSample(t_image, s_linear, in.uv);
    } else if (u_img.filter_mode == 2u) {
        texel = sample_bicubic(in.uv);
    } else {
        texel = sample_lanczos3(in.uv);
    }

    // Subtle real-time unsharp mask when user adjusts sharpness slider
    let sharp = u_img.grade_b.x;
    if (sharp > 0.002) {
        let dx = vec2<f32>(u_img.inv_tex_size.x, 0.0);
        let dy = vec2<f32>(0.0, u_img.inv_tex_size.y);
        let n_avg = (
            textureSample(t_image, s_linear, in.uv - dx).rgb +
            textureSample(t_image, s_linear, in.uv + dx).rgb +
            textureSample(t_image, s_linear, in.uv - dy).rgb +
            textureSample(t_image, s_linear, in.uv + dy).rgb
        ) * 0.25;
        texel = vec4<f32>(
            clamp(texel.rgb + (texel.rgb - n_avg) * (sharp * 1.6), vec3<f32>(0.0), vec3<f32>(1.0)),
            texel.a,
        );
    }

    texel = vec4<f32>(apply_color_grade_linear(texel.rgb), texel.a);

    let show_bounds = (u_img.flip_flags & 4u) != 0u;
    let dx_px = min(in.uv.x, 1.0 - in.uv.x) * u_img.tex_size.x * u_img.screen_scale;
    let dy_px = min(in.uv.y, 1.0 - in.uv.y) * u_img.tex_size.y * u_img.screen_scale;
    let is_border = show_bounds && (min(dx_px, dy_px) <= 1.15);

    // Mode 0: Clean Canvas — transparent PNG/SVG/WebP floats directly over the Neo Glass canvas!
    if (u_img.transparency_mode == 0u) {
        var rgb_srgb = linear_to_srgb(texel.rgb);
        var out_a = texel.a * u_img.opacity;
        if (is_border) {
            let rim_rgb = select(vec3<f32>(0.86, 0.90, 0.96), vec3<f32>(0.16, 0.22, 0.32), u_img.is_light > 0.5);
            let rim_a = 0.22 * u_img.opacity;
            let combined_a = max(out_a, rim_a);
            rgb_srgb = mix(rim_rgb, rgb_srgb, clamp(out_a / max(combined_a, 1e-4), 0.0, 1.0));
            out_a = combined_a;
        }
        return vec4<f32>(rgb_srgb, out_a);
    }

    // Modes 1..4: Configurable Studio Backdrop for transparent images
    var bg_linear = vec3<f32>(0.0);
    if (u_img.transparency_mode == 1u) {
        // Refined low-contrast studio checkerboard
        let cell = max(u_img.checker_cell_px, 6.0);
        let tile_xy = vec2<i32>(floor(in.pos.xy / cell));
        let checker = ((tile_xy.x + tile_xy.y) & 1) == 0;
        let c_dark = select(vec3<f32>(0.0080, 0.0096, 0.0145), vec3<f32>(0.0128, 0.0156, 0.0235), checker);
        let c_light = select(vec3<f32>(0.755, 0.785, 0.840), vec3<f32>(0.865, 0.885, 0.915), checker);
        bg_linear = mix(c_dark, c_light, u_img.is_light);
    } else if (u_img.transparency_mode == 2u) {
        // Clean Studio Light Matte (#f5f7fa)
        bg_linear = vec3<f32>(0.91, 0.93, 0.96);
    } else if (u_img.transparency_mode == 3u) {
        // Deep Studio Dark Matte (#12151c)
        bg_linear = vec3<f32>(0.0055, 0.0068, 0.0105);
    } else {
        // Calibrated Neutral 50% Studio Gray (#7c818a)
        bg_linear = vec3<f32>(0.20, 0.215, 0.24);
    }

    let blended_linear = mix(bg_linear, texel.rgb, texel.a);
    var out_srgb = linear_to_srgb(blended_linear);
    if (is_border) {
        let rim_rgb = select(vec3<f32>(0.82, 0.86, 0.94), vec3<f32>(0.18, 0.24, 0.34), u_img.transparency_mode == 2u || u_img.is_light > 0.5);
        out_srgb = mix(out_srgb, rim_rgb, 0.24);
    }
    return vec4<f32>(out_srgb, u_img.opacity);
}

// ============================================================================
// GPU Mipmap Blit Downsampler
// ============================================================================

@group(0) @binding(0)
var t_mip_src: texture_2d<f32>;
@group(0) @binding(1)
var s_mip_src: sampler;

@fragment
fn fs_mip_blit(in: FullscreenOut) -> @location(0) vec4<f32> {
    return textureSample(t_mip_src, s_mip_src, in.uv);
}

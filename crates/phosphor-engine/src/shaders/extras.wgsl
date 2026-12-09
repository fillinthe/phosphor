// More built-in effects and generators (0.5.42). Each entry uses only common.wgsl's helpers, so "Copy a built-in…" in
// the Shader Editor can lift it out whole.

// Melt: the picture flows like thick liquid. P(0) amount, P(1) scale, P(2) speed, P(3) drip.
@fragment
fn fx_melt(in: VOut) -> @location(0) vec4f {
    var q = centered(in.uv) * P(1u);
    let t = u.time * P(2u);
    for (var i = 1; i < 5; i = i + 1) {
        let f = f32(i);
        q = q + vec2f(sin(q.y * 1.3 + t + f * 1.7), cos(q.x * 1.1 - t * 0.8 + f * 2.3)) / f;
    }
    let flow = vec2f(sin(q.x + q.y), cos(q.x - q.y));
    let drip = vec2f(0.0, -P(3u) * (0.5 + 0.5 * sin(q.x * 2.0)) * value_noise(vec2f(in.uv.x * 12.0, t * 0.2)));
    let uv = in.uv + (flow * P(0u) + drip) / vec2f(aspect(), 1.0);
    return textureSampleLevel(tex0, samp_mirror, uv, 0.0);
}

// Prism: the colors fan out from a point, like light through glass. P(0) spread, P(1) twist, P(2,3) center.
@fragment
fn fx_prism(in: VOut) -> @location(0) vec4f {
    let c = vec2f(P(2u), 1.0 - P(3u));
    var sum = vec3f(0.0);
    var weight = vec3f(0.0);
    for (var i = 0; i < 12; i = i + 1) {
        let f = f32(i) / 11.0;
        let a = (f - 0.5) * P(1u);
        let d = (in.uv - c) * vec2f(aspect(), 1.0);
        let r = vec2f(d.x * cos(a) - d.y * sin(a), d.x * sin(a) + d.y * cos(a)) * (1.0 + (f - 0.5) * P(0u));
        let hue = clamp(vec3f(1.0 - abs(f - 0.0) * 2.2, 1.0 - abs(f - 0.5) * 2.2, 1.0 - abs(f - 1.0) * 2.2), vec3f(0.0), vec3f(1.0));
        sum = sum + textureSampleLevel(tex0, samp_mirror, c + r / vec2f(aspect(), 1.0), 0.0).rgb * hue;
        weight = weight + hue;
    }
    // One sampler for tex0 in the whole shader: OpenGL and Windows' basic driver refuse a picture read two ways.
    return vec4f(sum / max(weight, vec3f(0.001)), textureSampleLevel(tex0, samp_mirror, in.uv, 0.0).a);
}

// Contours: glowing height lines drawn through the picture's brightness. P(0) lines, P(1) width, P(2) drift,
// P(3) hue, P(4) how much of the picture stays underneath.
@fragment
fn fx_contours(in: VOut) -> @location(0) vec4f {
    let c = src(in.uv);
    let t = 1.5 / u.resolution;
    let l = (luma(c.rgb) * 2.0 + luma(src(in.uv + vec2f(t.x, 0.0)).rgb) + luma(src(in.uv - vec2f(t.x, 0.0)).rgb) + luma(src(in.uv + vec2f(0.0, t.y)).rgb) + luma(src(in.uv - vec2f(0.0, t.y)).rgb)) / 6.0;
    let h = l * P(0u) - u.time * P(2u);
    let slope = max(fwidth(l) * P(0u), 0.0005);
    let d = abs(fract(h + 0.5) - 0.5) / slope;
    let flat_ = smoothstep(0.0, 0.002, fwidth(l));
    let line = (1.0 - smoothstep(P(1u) * 0.5, P(1u) * 0.5 + 1.0, d)) * flat_;
    let halo = exp(-d / (P(1u) * 3.0 + 0.5)) * 0.35 * flat_;
    let col = hsv2rgb(vec3f(fract(P(3u) + l * 0.5), 0.8, 1.0));
    return vec4f(clamp(c.rgb * P(4u) + col * (line + halo), vec3f(0.0), vec3f(1.0)), c.a);
}

// Hologram: a projected, tinted, flickering picture. P(0) lines, P(1) hue, P(2) flicker, P(3) split, P(4) amount.
@fragment
fn fx_hologram(in: VOut) -> @location(0) vec4f {
    let row = floor(in.uv.y * 24.0);
    let jump = step(0.985, hash21(vec2f(row, floor(u.time * 9.0)))) * P(2u) * 0.06;
    let uv = in.uv + vec2f(jump, 0.0);
    let s = vec2f(P(3u), 0.0);
    let l = vec3f(luma(src(uv - s).rgb), luma(src(uv).rgb), luma(src(uv + s).rgb));
    let tint = hsv2rgb(vec3f(P(1u), 0.75, 1.0));
    let scan = 0.7 + 0.3 * sin((in.uv.y * P(0u) - u.time * 1.5) * TAU);
    let sweep = exp(-abs(fract(in.uv.y - u.time * 0.15) - 0.5) * 18.0) * 0.4;
    let flick = 1.0 - P(2u) * 0.35 * hash21(vec2f(floor(u.time * 24.0), 3.0));
    let h = (l * 0.75 + vec3f(l.y) * 0.45) * tint * (scan + sweep) * flick;
    let c = src(in.uv);
    return vec4f(mix(c.rgb, clamp(h * 1.3, vec3f(0.0), vec3f(1.0)), P(4u)), c.a);
}

// Glass Tiles: the picture through a wall of beveled glass blocks. P(0) tiles, P(1) bend, P(2) edge, P(3) turn.
@fragment
fn fx_glass_tiles(in: VOut) -> @location(0) vec4f {
    let a = P(3u) * TAU;
    let p = centered(in.uv);
    let r = vec2f(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a)) * P(0u);
    let f = fract(r) - 0.5;
    let bend = f * dot(f, f) * 4.0 * P(1u) / P(0u);
    let back = vec2f(bend.x * cos(a) + bend.y * sin(a), -bend.x * sin(a) + bend.y * cos(a));
    let c = textureSampleLevel(tex0, samp_mirror, in.uv - back / vec2f(aspect(), 1.0), 0.0);
    let e = max(abs(f.x), abs(f.y));
    let rim = smoothstep(0.5 - 0.12, 0.5, e);
    let light = clamp((-f.x - f.y) * 1.6, -1.0, 1.0);
    return vec4f(clamp(c.rgb + vec3f(light * rim * P(2u)), vec3f(0.0), vec3f(1.0)), c.a);
}

// Heat Haze: hot air shimmering, stronger towards the bottom. P(0) amount, P(1) scale, P(2) speed, P(3) rise.
@fragment
fn fx_heat_haze(in: VOut) -> @location(0) vec4f {
    let t = u.time * P(2u);
    let q = vec2f(in.uv.x * aspect(), in.uv.y) * P(1u);
    let n = value_noise(q + vec2f(0.0, t * 2.0)) + 0.5 * value_noise(q * 2.3 + vec2f(4.0, t * 3.1));
    let m = value_noise(q + vec2f(9.0, t * 2.2)) + 0.5 * value_noise(q * 2.3 + vec2f(1.0, t * 2.7));
    let where_ = mix(1.0, smoothstep(0.0, 1.0, in.uv.y), P(3u));
    return textureSampleLevel(tex0, samp_mirror, in.uv + (vec2f(n, m) - 0.75) * P(0u) * where_, 0.0);
}

// Oil Paint: brush strokes, by keeping the calmest of four neighborhoods round each pixel. P(0) brush px, P(1) color.
@fragment
fn fx_oil_paint(in: VOut) -> @location(0) vec4f {
    let t = max(P(0u), 1.0) / 3.0 / u.resolution;
    var best = vec3f(0.0);
    var least = 1.0e9;
    for (var q = 0; q < 4; q = q + 1) {
        let dir = vec2f(select(-1.0, 1.0, (q & 1) == 1), select(-1.0, 1.0, q > 1));
        var sum = vec3f(0.0);
        var sq = vec3f(0.0);
        for (var y = 0; y < 4; y = y + 1) {
            for (var x = 0; x < 4; x = x + 1) {
                let c = src(in.uv + vec2f(f32(x), f32(y)) * dir * t).rgb;
                sum = sum + c;
                sq = sq + c * c;
            }
        }
        let mean = sum / 16.0;
        let v = dot(abs(sq / 16.0 - mean * mean), vec3f(1.0));
        if (v < least) { least = v; best = mean; }
    }
    let g = vec3f(luma(best));
    return vec4f(clamp(mix(g, best, P(1u)), vec3f(0.0), vec3f(1.0)), src(in.uv).a);
}

// Woven: the picture as cloth, threads over and under. P(0) threads, P(1) depth, P(2) gap.
@fragment
fn fx_woven(in: VOut) -> @location(0) vec4f {
    let p = vec2f(in.uv.x * aspect(), in.uv.y) * P(0u);
    let cell = floor(p);
    let f = fract(p) - 0.5;
    let over = ((i32(cell.x) + i32(cell.y)) & 1) == 0;
    let across = select(f.x, f.y, over);
    let along = select(f.y, f.x, over);
    let c = src((cell + 0.5) / P(0u) / vec2f(aspect(), 1.0));
    let round_ = sqrt(max(1.0 - pow(abs(across) * 2.0, 2.0), 0.0));
    let dip = 1.0 - 0.6 * pow(abs(along) * 2.0, 3.0);
    let shade = mix(1.0, round_ * dip * 1.15, P(1u));
    let thread = 1.0 - smoothstep(0.5 - P(2u) * 0.5, 0.5 - P(2u) * 0.5 + 0.06, abs(across));
    return vec4f(clamp(c.rgb * shade * mix(1.0, thread, step(0.001, P(2u))), vec3f(0.0), vec3f(1.0)), c.a);
}

// ---- Generators ----

// Silk: folds of slow colored cloth. P(0) scale, P(1) speed, P(2) folds, P(3) hue, P(4) color spread.
@fragment
fn gen_silk(in: VOut) -> @location(0) vec4f {
    var q = centered(in.uv) * P(0u);
    let t = u.time * P(1u);
    for (var i = 1; i < 7; i = i + 1) {
        let f = f32(i);
        q = q + vec2f(0.7 / f * sin(f * q.y * 1.1 + t + 0.3 * f) + 0.3, 0.7 / f * sin(f * q.x * 1.3 + t * 0.9 + 0.5 * f) - 0.2);
    }
    let fold = 0.5 + 0.5 * sin((q.x + q.y) * P(2u));
    let sheen = pow(fold, 6.0);
    let col = hsv2rgb(vec3f(fract(P(3u) + (sin(q.x) * 0.5 + 0.5) * P(4u)), 0.75, 0.15 + 0.75 * fold));
    return vec4f(clamp(col + vec3f(sheen * 0.35), vec3f(0.0), vec3f(1.0)), 1.0);
}

// Northern Lights: hanging curtains of light. P(0) curtains, P(1) speed, P(2) height, P(3) hue, P(4) brightness.
@fragment
fn gen_northern(in: VOut) -> @location(0) vec4f {
    let t = u.time * P(1u);
    let y = 1.0 - in.uv.y;
    var col = vec3f(0.0);
    let n = clamp(P(0u), 1.0, 6.0);
    for (var i = 0; i < 6; i = i + 1) {
        let f = f32(i);
        if (f >= n) { break; }
        let x = in.uv.x * aspect();
        let base = 0.25 + f * 0.09 + 0.12 * sin(x * (1.3 + f * 0.4) + t * (0.5 + f * 0.13) + f * 2.1) + 0.05 * sin(x * 4.7 - t * 0.9 + f);
        let up = y - base;
        let rays = 0.45 + 0.55 * value_noise(vec2f(x * 14.0 + f * 31.0 + sin(up * 3.0 + t), t * 1.3 + f));
        let body = smoothstep(-0.015, 0.02, up) * exp(-max(up, 0.0) / max(P(2u), 0.02)) * rays;
        col = col + hsv2rgb(vec3f(fract(P(3u) + f * 0.035 + max(up, 0.0) * 0.55), 0.85, 1.0)) * body;
    }
    col = col * P(4u) * 0.6;
    return vec4f(clamp(col / (1.0 + max(max(col.r, col.g), col.b) * 0.25), vec3f(0.0), vec3f(1.0)), 1.0);
}

// Caustics: sunlight on the floor of a pool. P(0) scale, P(1) speed, P(2) sharpness, P(3) hue, P(4) saturation.
@fragment
fn gen_caustics(in: VOut) -> @location(0) vec4f {
    let t = u.time * P(1u) + 11.0;
    let p = centered(in.uv) * P(0u) - vec2f(250.0);
    var q = p;
    var c = 1.0;
    for (var i = 0; i < 5; i = i + 1) {
        let k = t * (1.0 - 3.5 / f32(i + 1));
        q = p + vec2f(cos(k - q.x) + sin(k + q.y), sin(k - q.y) + cos(k + q.x));
        c = c + 1.0 / length(vec2f(p.x / (sin(q.x + k) / 0.005), p.y / (cos(q.y + k) / 0.005)));
    }
    c = 1.17 - pow(c / 5.0, 1.4);
    let v = clamp(pow(abs(c), P(2u)), 0.0, 1.0);
    let water = hsv2rgb(vec3f(P(3u), P(4u), 0.35));
    return vec4f(clamp(water * (0.4 + v) + vec3f(v), vec3f(0.0), vec3f(1.0)), 1.0);
}

// Beam Fan: a fan of moving light beams in haze. P(0) beams, P(1) spread, P(2) speed, P(3) width, P(4) hue, P(5) haze.
@fragment
fn gen_beam_fan(in: VOut) -> @location(0) vec4f {
    let p = vec2f((in.uv.x - 0.5) * aspect(), 1.05 - in.uv.y);
    let ang = atan2(p.x, p.y);
    let dist = length(p);
    var col = vec3f(0.0);
    let n = clamp(floor(P(0u)), 1.0, 24.0);
    for (var i = 0; i < 24; i = i + 1) {
        let f = f32(i);
        if (f >= n) { break; }
        let at = (f + 0.5) / n - 0.5;
        let a = at * P(1u) + sin(u.time * P(2u) + f * 0.9) * P(1u) * 0.22;
        let d = abs(ang - a) * dist;
        let beam = exp(-d * d / (P(3u) * P(3u))) + 0.25 * exp(-d / (P(3u) * 6.0));
        col = col + hsv2rgb(vec3f(fract(P(4u) + at * 0.35), 0.85, 1.0)) * beam / (0.6 + dist * 0.9);
    }
    let haze = mix(1.0, 0.35 + 1.3 * value_noise(p * 4.0 + vec2f(u.time * 0.25, -u.time * 0.1)), P(5u));
    return vec4f(clamp(col * haze, vec3f(0.0), vec3f(1.0)), 1.0);
}

// Horizon Grid: a glowing floor grid running to the horizon under a sun. P(0) speed, P(1) lines, P(2) horizon,
// P(3) hue, P(4) sun, P(5) glow.
@fragment
fn gen_horizon(in: VOut) -> @location(0) vec4f {
    let x = (in.uv.x - 0.5) * aspect();
    let y = in.uv.y - P(2u);
    let hot = hsv2rgb(vec3f(fract(P(3u)), 0.8, 1.0));
    let cool = hsv2rgb(vec3f(fract(P(3u) + 0.3), 0.8, 1.0));
    var col = mix(cool * 0.02, hot * 0.22, exp(-abs(y) * 5.0));
    if (y > 0.0) {
        let z = 0.35 / max(y, 0.002);
        let g = vec2f(x * z, z + u.time * P(0u)) * P(1u);
        let w = max(fwidth(g), vec2f(0.0001));
        let d = abs(fract(g + 0.5) - 0.5) / w;
        let far = exp(-z * 0.12);
        let line = (1.0 - smoothstep(0.6, 1.6, min(d.x, d.y))) * far;
        let glow = (exp(-d.x * 0.12) + exp(-d.y * 0.12)) * P(5u) * 0.35 * far;
        col = col + hot * line + cool * glow;
    } else {
        let s = vec2f(x, y + 0.16);
        let r = length(s);
        let cut = step(0.45, fract((s.y + 0.2) * 22.0 + 0.2)) + step(s.y, -0.02);
        let disc = (1.0 - smoothstep(0.195, 0.2, r)) * clamp(cut, 0.0, 1.0);
        let face = mix(vec3f(1.0, 0.85, 0.3), hot, clamp((s.y + 0.2) * 2.6, 0.0, 1.0));
        col = col + (face * disc + hot * exp(-max(r - 0.2, 0.0) * 7.0) * 0.3 * P(5u)) * P(4u);
    }
    return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)), 1.0);
}

// Lava: soft blobs that meet and part. P(0) blobs, P(1) size, P(2) speed, P(3) hue, P(4) edge.
@fragment
fn gen_lava(in: VOut) -> @location(0) vec4f {
    let p = centered(in.uv);
    let t = u.time * P(2u);
    var f = 0.0;
    var tint = 0.0;
    let n = clamp(floor(P(0u)), 1.0, 16.0);
    for (var i = 0; i < 16; i = i + 1) {
        let k = f32(i);
        if (k >= n) { break; }
        let a = hash21(vec2f(k, 1.0));
        let b = hash21(vec2f(k, 7.0));
        let at = vec2f(sin(t * (0.3 + a * 0.5) + b * TAU) * aspect() * 0.45, sin(t * (0.25 + b * 0.4) + a * TAU) * 0.42);
        let s = P(1u) * (0.6 + 0.8 * a);
        let g = s * s / (dot(p - at, p - at) + 0.0008);
        f = f + g;
        tint = tint + g * b;
    }
    let h = fract(P(3u) + tint / max(f, 0.001) * 0.18);
    let inside = smoothstep(1.0 - P(4u), 1.0 + P(4u), f);
    let deep = clamp((f - 1.0) * 0.22, 0.0, 1.0);
    let body = hsv2rgb(vec3f(h, 0.9 - deep * 0.5, 0.55 + 0.45 * deep));
    let back = hsv2rgb(vec3f(fract(h + 0.45), 0.8, 0.10 + 0.10 * (1.0 - in.uv.y)));
    return vec4f(mix(back + body * clamp(f, 0.0, 1.0) * 0.18, body, inside), 1.0);
}

// Hex Pulse: a wall of hexagons lighting up in waves. P(0) size, P(1) speed, P(2) wave, P(3) hue, P(4) gap, P(5) random.
@fragment
fn gen_hex_pulse(in: VOut) -> @location(0) vec4f {
    let p = centered(in.uv) * P(0u);
    let s = vec2f(1.0, 1.7320508);
    let a = (fract(p / s) - 0.5) * s;
    let b = (fract(p / s + 0.5) - 0.5) * s;
    let g = select(b, a, dot(a, a) < dot(b, b));
    let id = p - g;
    let e = 0.5 - max(abs(g.x), dot(abs(g), vec2f(0.5, 0.8660254)));
    let h = hash21(floor(id * 4.0 + 0.5));
    let wave = length(id) / P(0u) * P(2u) - u.time * P(1u) + h * P(5u);
    let v = pow(0.5 + 0.5 * cos(wave * TAU), 4.0);
    let cell = smoothstep(P(4u) * 0.5, P(4u) * 0.5 + 0.03, e);
    let rim = exp(-e * 14.0) * 0.5 * v;
    let col = hsv2rgb(vec3f(fract(P(3u) + length(id) / P(0u) * 0.25), 0.8, 1.0));
    return vec4f(clamp(col * (cell * (0.05 + v) + rim), vec3f(0.0), vec3f(1.0)), 1.0);
}

// Kaleido Bloom: a folding flower of light. P(0) petals, P(1) speed, P(2) zoom, P(3) detail, P(4) hue.
@fragment
fn gen_kaleido_bloom(in: VOut) -> @location(0) vec4f {
    var p = centered(in.uv) * P(2u);
    let t = u.time * P(1u);
    let start = length(p);
    let seg = TAU / max(floor(P(0u)), 2.0);
    var col = vec3f(0.0);
    let n = clamp(floor(P(3u)), 1.0, 6.0);
    for (var i = 0; i < 6; i = i + 1) {
        let k = f32(i);
        if (k >= n) { break; }
        let r = length(p);
        var a = atan2(p.y, p.x) + t * 0.15 * (1.0 + k * 0.3);
        a = abs(a - seg * floor(a / seg + 0.5));
        p = r * vec2f(cos(a), sin(a)) * 1.45 - vec2f(0.62 + 0.12 * sin(t * 0.4), 0.18);
        var d = length(p) * exp(-start * 0.8);
        d = abs(sin(d * 8.0 + t) / 8.0);
        let glow = pow(0.011 / max(d, 0.0015), 1.25);
        col = col + hsv2rgb(vec3f(fract(P(4u) + start * 0.25 + k * 0.11 + t * 0.03), 0.75, 1.0)) * glow;
    }
    return vec4f(clamp(col / (1.0 + col * 0.4), vec3f(0.0), vec3f(1.0)), 1.0);
}

// Sound Halo: a ring that the live spectrum (tex1, one row low to high) pushes outward. P(0) radius, P(1) height,
// P(2) thickness, P(3) hue, P(4) glow, P(5) spin.
@fragment
fn gen_sound_halo(in: VOut) -> @location(0) vec4f {
    let p = centered(in.uv);
    let a = atan2(p.x, -p.y) / TAU + u.time * P(5u);
    let x = abs(fract(a) * 2.0 - 1.0);
    let level = textureSampleLevel(tex1, samp, vec2f(x * 0.8 + 0.01, 0.5), 0.0).r;
    let r = length(p) - P(0u);
    let top = level * P(1u);
    let d = max(max(r - top, -r), 0.0);
    let body = (1.0 - smoothstep(0.0, P(2u), d)) * (0.5 + 0.5 * smoothstep(0.0, max(top, 0.001), r));
    let glow = exp(-d * 14.0) * P(4u) * (0.25 + level);
    let v = clamp(body + glow, 0.0, 1.0);
    let col = hsv2rgb(vec3f(fract(P(3u) + x * 0.35), 0.8, 1.0));
    return vec4f(col * v, v);
}

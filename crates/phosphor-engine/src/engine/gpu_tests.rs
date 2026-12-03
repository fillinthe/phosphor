//! Tests that render on the GPU (skipped where there is none): `test_engine` + a frame read back.

use super::*;
use crate::{Composition, LayerState, ModInputs, SourceSpec};

/// An engine on the default GPU with the features the app asks for, or None (no GPU here).
pub(crate) fn test_engine() -> Option<Engine> {
    // No GPU backend compiled into this test build (the engine crate leaves that to the app; Metal is added for
    // tests on the Mac only): skip rather than panic.
    if wgpu::Instance::enabled_backend_features().is_empty() {
        return None;
    }
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
    let deep = crate::gpu::deep_colour_usable(&adapter);
    let mut required_features = adapter.features() & (wgpu::Features::TEXTURE_COMPRESSION_BC | wgpu::Features::TEXTURE_FORMAT_16BIT_NORM);
    if deep {
        required_features |= crate::gpu::deep_colour_features();
    }
    crate::gpu::set_deep_colour(deep);
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_features, ..Default::default() })).ok()?;
    Some(Engine::new(device, queue))
}

/// The middle pixel of the program after one frame of `comp`.
fn middle(engine: &mut Engine, comp: &Composition) -> [u8; 4] {
    engine.render(comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_output().expect("output");
    let i = ((h / 2 * w + w / 2) * 4) as usize;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

/// Hap Q Alpha is straight alpha like every other source: gray 80% at alpha 50% over black = 40% gray (it was
/// multiplied by alpha twice: 20%).
#[test]
fn hap_q_alpha_composites_like_straight_alpha() {
    let Some(mut engine) = test_engine() else { return };
    if !engine.compressed_supported() {
        return;
    }
    let mut comp = Composition { width: 16, height: 16, ..Default::default() };
    let mut black = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    black.generator_values = vec![0.0, 0.0, 0.0];
    comp.layers.push(black);
    comp.layers.push(LayerState { id: 2, source: SourceSpec::Movie { name: "q".into(), path: Some("q.mov".into()) }, ..Default::default() });
    // One DXT5 block per 4x4: alpha part = Y (204 = 0.8) everywhere; color part = Co, Cg at 128 (no tint), scale 1.
    let colour = (16u16 << 11) | (32 << 5);
    let mut block = vec![204u8, 204, 0, 0, 0, 0, 0, 0];
    block.extend_from_slice(&colour.to_le_bytes());
    block.extend_from_slice(&colour.to_le_bytes());
    block.extend_from_slice(&[0, 0, 0, 0]);
    let blocks: Vec<u8> = block.iter().copied().cycle().take(16 * 16).collect();
    // BC4 alpha: 128 everywhere.
    let alpha: Vec<u8> = [128u8, 128, 0, 0, 0, 0, 0, 0].iter().copied().cycle().take(16 * 8).collect();
    engine.upload_compressed(2, false, 16, 16, CompressedFormat::Bc3YCoCg, &blocks, Some(&alpha));
    let px = middle(&mut engine, &comp);
    assert!((px[1] as i32 - 102).abs() <= 6, "40% gray expected, got {px:?}");
}

/// A zero-copy AYUV frame (ProRes 4444): TV-range white at alpha 50% over black = 50% gray.
#[test]
fn ayuv_frames_convert_with_their_alpha() {
    let Some(mut engine) = test_engine() else { return };
    if !engine.device().features().contains(wgpu::Features::TEXTURE_FORMAT_16BIT_NORM) {
        return;
    }
    let mut comp = Composition { width: 16, height: 16, ..Default::default() };
    let mut black = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    black.generator_values = vec![0.0, 0.0, 0.0];
    comp.layers.push(black);
    comp.layers.push(LayerState { id: 2, source: SourceSpec::Movie { name: "p".into(), path: Some("p.mov".into()) }, ..Default::default() });
    let texture = engine.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("ayuv"),
        size: wgpu::Extent3d { width: 16, height: 16, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    // A = 50%, Y = 235 (TV white), Cb = Cr = 128, as 16-bit.
    let texel: [u16; 4] = [32768, 235 * 257, 128 * 257, 128 * 257];
    let data: Vec<u8> = texel.iter().flat_map(|v| v.to_le_bytes()).cycle().take(16 * 16 * 8).collect();
    engine.gpu.queue.write_texture(texture.as_image_copy(), &data, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(16 * 8), rows_per_image: None }, texture.size());
    engine.set_layer_ayuv_texture(2, false, texture);
    let px = middle(&mut engine, &comp);
    for c in &px[..3] {
        assert!((*c as i32 - 128).abs() <= 4, "50% gray expected, got {px:?}");
    }
}

/// Every blend mode against its formula: 50% gray over 25% gray (mattes cut the 25% by the top layer's luma/alpha).
#[test]
fn blend_modes_match_their_formulas() {
    use crate::BlendMode as B;
    let Some(mut engine) = test_engine() else { return };
    let solid = |id: u64, v: f32, blend: B| {
        let mut l = LayerState { id, source: SourceSpec::Generator("solid".into()), blend, ..Default::default() };
        l.generator_values = vec![v, v, v];
        l
    };
    let expect = [
        (B::Normal, 0.5),
        (B::Add, 0.75),
        (B::Multiply, 0.125),
        (B::Screen, 0.625),
        (B::Overlay, 0.25),
        (B::Difference, 0.25),
        (B::Lighten, 0.5),
        (B::Darken, 0.25),
        (B::Subtract, 0.0),
        (B::Exclusion, 0.5),
        // At 50% the light modes leave the layer below as it is.
        (B::SoftLight, 0.25),
        (B::HardLight, 0.25),
        (B::VividLight, 0.25),
        (B::LinearLight, 0.25),
        (B::PinLight, 0.25),
        (B::HardMix, 0.0),
        (B::ColorBurn, 0.0),
        (B::ColorDodge, 0.5),
        (B::Divide, 0.5),
        // Grays: hue / saturation / color keep the gray below; luminosity takes the layer's.
        (B::Hue, 0.25),
        (B::Saturation, 0.25),
        (B::Color, 0.25),
        (B::Luminosity, 0.5),
        // Wipes at 100% opacity: fully in.
        (B::WipeRight, 0.5),
        (B::WipeDown, 0.5),
        (B::WipeRadial, 0.5),
        (B::WipeDiamond, 0.5),
        (B::WipeBlocks, 0.5),
        (B::Dissolve, 0.5),
        (B::LumaMask, 0.125),
        (B::InverseLumaMask, 0.125),
        (B::AlphaMask, 0.25),
    ];
    assert_eq!(expect.len(), B::ALL.len(), "a new blend mode needs a line here");
    let mut wrong = Vec::new();
    for (mode, want) in expect {
        let mut comp = Composition { width: 16, height: 16, ..Default::default() };
        comp.layers.push(solid(1, 0.25, B::Normal));
        comp.layers.push(solid(2, 0.5, mode));
        let got = middle(&mut engine, &comp)[0] as f32 / 255.0;
        if (got - want).abs() > 0.02 {
            wrong.push(format!("{mode:?}: {got:.3}, expected {want}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
    // 75% over 25%, where the light modes differ from each other.
    for (mode, want) in [(B::SoftLight, 0.375), (B::HardLight, 0.625), (B::VividLight, 0.5), (B::LinearLight, 0.75), (B::PinLight, 0.5), (B::ColorDodge, 1.0), (B::Divide, 0.333)] {
        let mut comp = Composition { width: 16, height: 16, ..Default::default() };
        comp.layers.push(solid(1, 0.25, B::Normal));
        comp.layers.push(solid(2, 0.75, mode));
        let got = middle(&mut engine, &comp)[0] as f32 / 255.0;
        if (got - want).abs() > 0.02 {
            wrong.push(format!("{mode:?} at 75%: {got:.3}, expected {want}"));
        }
    }
    // Color: red over 50% gray = red at the gray's brightness (1.0, 0.286, 0.286).
    let mut comp = Composition { width: 16, height: 16, ..Default::default() };
    comp.layers.push(solid(1, 0.5, B::Normal));
    let mut red = solid(2, 0.0, B::Color);
    red.generator_values = vec![1.0, 0.0, 0.0];
    comp.layers.push(red);
    let px = middle(&mut engine, &comp);
    if (px[0] as i32 - 255).abs() > 4 || (px[1] as i32 - 73).abs() > 5 || (px[2] as i32 - 73).abs() > 5 {
        wrong.push(format!("Color: red over gray gave {px:?}, expected about [255, 73, 73]"));
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Opacity mixes over what's below, and a group's opacity applies to its members as one picture.
#[test]
fn layer_and_group_opacity() {
    let Some(mut engine) = test_engine() else { return };
    let solid = |id: u64, rgb: [f32; 3]| {
        let mut l = LayerState { id, source: SourceSpec::Generator("solid".into()), ..Default::default() };
        l.generator_values = rgb.to_vec();
        l
    };
    // White at 25% over black: 25% gray.
    let mut comp = Composition { width: 16, height: 16, next_id: 100, ..Default::default() };
    comp.layers.push(solid(1, [0.0, 0.0, 0.0]));
    let mut white = solid(2, [1.0, 1.0, 1.0]);
    white.opacity = 0.25;
    comp.layers.push(white);
    let px = middle(&mut engine, &comp);
    assert!((px[0] as i32 - 64).abs() <= 3, "25% white over black: {px:?}");
    // The same white, fully opaque inside a group at 50%: 50% gray.
    comp.layers[1].opacity = 1.0;
    let g = comp.create_group(&[2]).expect("group");
    comp.groups.iter_mut().find(|x| x.id == g).unwrap().opacity = 0.5;
    let px = middle(&mut engine, &comp);
    assert!((px[0] as i32 - 128).abs() <= 3, "group at 50%: {px:?}");
}

/// An output can be frozen (keeps its picture), held back N frames, and mirrored.
#[test]
fn outputs_freeze_delay_and_flip() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 16, next_id: 100, ..Default::default() };
    let mut grey = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    grey.generator_values = vec![0.2, 0.2, 0.2];
    comp.layers.push(grey);
    let out = comp.add_output();
    // (left quarter, right quarter) red of the output after one frame.
    let frame = |engine: &mut Engine, comp: &Composition, v: f32| {
        let mut c = comp.clone();
        c.layers[0].generator_values = vec![v, v, v];
        engine.render(&c, 0.0, &ModInputs::default());
        let (w, h, px) = engine.read_output_of(out).expect("output");
        let at = |x: u32| px[((h / 2 * w + x) * 4) as usize] as f32 / 255.0;
        (at(w / 4), at(w * 3 / 4))
    };
    let near = |a: f32, b: f32| (a - b).abs() < 0.03;
    assert!(near(frame(&mut engine, &comp, 0.2).0, 0.2));
    comp.outputs[0].frozen = true;
    assert!(near(frame(&mut engine, &comp, 0.8).0, 0.2), "frozen keeps the old picture");
    comp.outputs[0].frozen = false;
    assert!(near(frame(&mut engine, &comp, 0.8).0, 0.8), "live again");
    // Two frames late: the third frame shows the first.
    comp.outputs[0].delay_frames = 2;
    let shown: Vec<f32> = [0.3, 0.5, 0.7, 0.9].iter().map(|v| frame(&mut engine, &comp, *v).0).collect();
    assert!(near(shown[2], 0.3) && near(shown[3], 0.5), "delayed: {shown:?}");
    // Mirrored: a picture on the left only ends up on the right.
    comp.outputs[0].delay_frames = 0;
    comp.layers[0].transform.crop = [0.0, 0.5, 0.0, 0.0];
    let (l, r) = frame(&mut engine, &comp, 1.0);
    assert!(near(l, 1.0) && near(r, 0.0), "cropped: left {l} right {r}");
    comp.outputs[0].flip_x = true;
    let (l, r) = frame(&mut engine, &comp, 1.0);
    assert!(near(l, 0.0) && near(r, 1.0), "flipped: left {l} right {r}");
}

/// The playing clip's own effects run on its layer, then the layer's: one invert = 80%, two = back to 20%.
#[test]
fn a_clips_effects_run_before_the_layers() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, next_id: 100, ..Default::default() };
    let mut grey = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    grey.generator_values = vec![0.2, 0.2, 0.2];
    grey.clip_effects.push(comp.new_effect("invert").unwrap());
    comp.layers.push(grey);
    let once = middle(&mut engine, &comp)[0] as f32 / 255.0;
    let fx = comp.new_effect("invert").unwrap();
    comp.layers[0].effects.push(fx);
    let twice = middle(&mut engine, &comp)[0] as f32 / 255.0;
    assert!((once - 0.8).abs() < 0.03, "the clip's invert: {once}");
    assert!((twice - 0.2).abs() < 0.03, "then the layer's: {twice}");
}

/// A Designer Feedback box closes a loop: a gray picture (20%) mixed half and half with the Mix's own last frame
/// turned over. With the loop closed the picture settles at 40% (v = 0.1 + 0.5 * (1 - v)); without it, 20%.
#[test]
fn a_feedback_box_feeds_the_picture_back() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, next_id: 100, ..Default::default() };
    let cid = comp.add_comp("Designer");
    comp.start_network(cid);
    let mut net = comp.comp(cid).unwrap().network.clone().unwrap();
    let (pic, out) = (net.nodes[0].id, net.nodes[1].id);
    let fx = net.add(crate::NodeKind::Effect, [200.0, 200.0]);
    let mix = net.add(crate::NodeKind::Mix, [400.0, 60.0]);
    let back = net.add(crate::NodeKind::Feedback, [40.0, 200.0]);
    net.node_mut(back).unwrap().target = mix;
    net.disconnect(out, 0);
    assert!(net.connect(back, fx, 0) && net.connect(pic, mix, 0) && net.connect(fx, mix, 1) && net.connect(mix, out, 0));
    comp.comp_mut(cid).unwrap().network = Some(net);
    comp.sync_network(cid);
    let net = comp.comp(cid).unwrap().network.clone().unwrap();
    let part = |n: u32, k: usize| net.node(n).unwrap().parts[k];
    let invert = comp.new_effect("invert").unwrap();
    comp.layer_mut(part(fx, 0)).unwrap().effects = vec![invert];
    let gray = comp.layer_mut(part(pic, 0)).unwrap();
    gray.source = SourceSpec::Generator("solid".into());
    gray.generator_values = vec![0.2, 0.2, 0.2];
    comp.layer_mut(part(mix, 2)).unwrap().opacity = 0.5;
    let frames: Vec<f32> = (0..14).map(|_| middle(&mut engine, &comp)[0] as f32 / 255.0).collect();
    assert!((frames[13] - 0.4).abs() < 0.04, "settles where the loop says: {frames:?}");
    assert!(frames[2] > 0.3, "the second frame already has the first in it: {frames:?}");
}

/// A layer can show another layer's picture before or after that layer's effects.
#[test]
fn feeds_before_and_after_effects() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, next_id: 100, ..Default::default() };
    let mut grey = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    grey.generator_values = vec![0.2, 0.2, 0.2];
    grey.effects.push(comp.new_effect("invert").unwrap());
    comp.layers.push(grey);
    let mut copy = LayerState { id: 2, source: SourceSpec::Feed { id: 1, name: "grey".into(), before_fx: false }, ..Default::default() };
    copy.fit = crate::FitMode::Stretch;
    comp.layers.push(copy);
    let after = middle(&mut engine, &comp)[0] as f32 / 255.0;
    comp.layers[1].source = SourceSpec::Feed { id: 1, name: "grey".into(), before_fx: true };
    middle(&mut engine, &comp);
    let before = middle(&mut engine, &comp)[0] as f32 / 255.0;
    assert!((after - 0.8).abs() < 0.03, "after the invert: {after}");
    assert!((before - 0.2).abs() < 0.03, "before the invert: {before}");
}

/// An effect with a blend mode lands on its own input that way: gray 25% inverted (75%), multiplied = 18.75%.
#[test]
fn effects_blend_onto_their_input() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, next_id: 100, ..Default::default() };
    let mut grey = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    grey.generator_values = vec![0.25, 0.25, 0.25];
    let mut fx = comp.new_effect("invert").unwrap();
    fx.blend = crate::BlendMode::Multiply;
    grey.effects.push(fx);
    comp.layers.push(grey);
    let got = middle(&mut engine, &comp)[0] as f32 / 255.0;
    assert!((got - 0.1875).abs() < 0.02, "{got}");
    comp.layers[0].effects[0].blend = crate::BlendMode::Normal;
    let got = middle(&mut engine, &comp)[0] as f32 / 255.0;
    assert!((got - 0.75).abs() < 0.02, "plain: {got}");
}

/// A wipe at half opacity: in on the left half (left to right), out on the right.
#[test]
fn wipes_follow_the_opacity() {
    use crate::BlendMode as B;
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 16, ..Default::default() };
    let mut black = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    black.generator_values = vec![0.0, 0.0, 0.0];
    let mut white = LayerState { id: 2, source: SourceSpec::Generator("solid".into()), blend: B::WipeRight, opacity: 0.5, ..Default::default() };
    white.generator_values = vec![1.0, 1.0, 1.0];
    comp.layers = vec![black, white];
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_output().expect("output");
    let at = |x: u32| px[((h / 2 * w + x) * 4) as usize];
    assert!(at(w / 8) > 240 && at(w * 7 / 8) < 15, "left {} right {}", at(w / 8), at(w * 7 / 8));
    // Dissolve at 30%: about 30% of the pixels are in.
    comp.layers[1].blend = B::Dissolve;
    comp.layers[1].opacity = 0.3;
    engine.render(&comp, 0.0, &ModInputs::default());
    let (_, _, px) = engine.read_output().expect("output");
    let lit = px.chunks(4).filter(|p| p[0] > 128).count() as f32 / (px.len() / 4) as f32;
    assert!((lit - 0.3).abs() < 0.12, "{lit} of the pixels in");
}

/// A generator at half render size draws a quarter of the pixels and still fills the canvas.
#[test]
fn generators_render_smaller_when_asked() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 64, height: 32, ..Default::default() };
    let mut l = LayerState { id: 7, source: SourceSpec::Generator("solid".into()), render_scale: 0.5, ..Default::default() };
    l.generator_values = vec![0.6, 0.6, 0.6];
    comp.layers.push(l);
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_output().expect("output");
    let corner = px[((h - 2) * w + w - 2) as usize * 4] as f32 / 255.0;
    assert!((corner - 0.6).abs() < 0.03, "fills the canvas: {corner}");
    let g = engine.layers.get(&7).and_then(|r| r.generator.as_ref()).map(|t| (t.width, t.height));
    assert_eq!(g, Some((32, 16)));
}

/// A layer at 10 fps keeps its picture between its frames.
#[test]
fn layers_can_run_at_their_own_frame_rate() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, ..Default::default() };
    let mut l = LayerState { id: 3, source: SourceSpec::Generator("solid".into()), render_fps: 10.0, ..Default::default() };
    l.generator_values = vec![0.2, 0.2, 0.2];
    comp.layers.push(l);
    let at = |engine: &mut Engine, comp: &Composition, t: f32| {
        engine.render(comp, t, &ModInputs::default());
        let (w, h, px) = engine.read_output().expect("output");
        px[((h / 2 * w + w / 2) * 4) as usize] as f32 / 255.0
    };
    assert!((at(&mut engine, &comp, 0.0) - 0.2).abs() < 0.03);
    comp.layers[0].generator_values = vec![0.8, 0.8, 0.8];
    assert!((at(&mut engine, &comp, 0.05) - 0.2).abs() < 0.03, "held between frames");
    assert!((at(&mut engine, &comp, 0.11) - 0.8).abs() < 0.03, "next frame");
}

/// A mapped output's background picture shows where no slice covers it.
#[test]
fn output_backgrounds_show_behind_slices() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, next_id: 100, ..Default::default() };
    let mut l = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    l.generator_values = vec![0.0, 1.0, 0.0];
    comp.layers.push(l);
    let out = comp.add_output();
    let sid = comp.new_id();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    let s = o.mapping.add_surface(sid);
    s.corners = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]];
    o.mapping.enabled = true;
    o.background = "red.png".into();
    o.background_opacity = 0.5;
    let red: Vec<u8> = [255u8, 0, 0, 255].repeat(4 * 4);
    engine.set_output_background(out, Some((4, 4, &red)));
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_output_of(out).expect("output");
    let at = |x: u32, y: u32| { let i = ((y * w + x) * 4) as usize; [px[i], px[i + 1], px[i + 2]] };
    let slice = at(w / 4, h / 4);
    let bg = at(w * 3 / 4, h * 3 / 4);
    assert!(slice[1] > 200 && slice[0] < 30, "the slice: {slice:?}");
    assert!((bg[0] as i32 - 128).abs() < 10 && bg[1] < 20, "half-strength red behind: {bg:?}");
}

/// Slice blends Lighten and Subtract: a green slice over a red backdrop keeps the brighter of each color (yellow);
/// over a yellow one it takes its green away (red).
#[test]
fn slices_lighten_and_subtract() {
    let Some(mut engine) = test_engine() else { return };
    for (blend, backdrop, want) in [(crate::mapping::SliceBlend::Lighten, [255u8, 0, 0, 255], [255u8, 255, 0]), (crate::mapping::SliceBlend::Subtract, [255, 255, 0, 255], [255, 0, 0])] {
        let mut comp = Composition { width: 32, height: 32, next_id: 100, ..Default::default() };
        comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 1.0, 0.0], ..Default::default() });
        let out = comp.add_output();
        let sid = comp.new_id();
        let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
        let s = o.mapping.add_surface(sid);
        s.corners = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]];
        s.blend = blend;
        o.mapping.enabled = true;
        o.background = "back.png".into();
        o.background_opacity = 1.0;
        let back: Vec<u8> = backdrop.repeat(4 * 4);
        engine.set_output_background(out, Some((4, 4, &back)));
        engine.render(&comp, 0.0, &ModInputs::default());
        let (w, h, px) = engine.read_output_of(out).expect("output");
        let at = |x: u32, y: u32| { let i = ((y * w + x) * 4) as usize; [px[i], px[i + 1], px[i + 2]] };
        let got = at(w / 4, h / 4);
        assert!(got.iter().zip(want).all(|(g, w)| (*g as i32 - w as i32).abs() < 12), "{blend:?}: {got:?}, wanted {want:?}");
        let outside = at(w * 3 / 4, h * 3 / 4);
        assert!(outside.iter().zip(backdrop).all(|(g, w)| (*g as i32 - w as i32).abs() < 12), "{blend:?} outside the slice: {outside:?}");
    }
}

/// A mask on a slice cuts that slice only: under a blue slice masked on its left half, the green slice shows there
/// (it was blacked out too); a mask on no slice still blacks out everything.
#[test]
fn a_mask_on_a_slice_cuts_only_that_slice() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, next_id: 100, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 1.0, 0.0], in_mix: false, ..Default::default() });
    comp.layers.push(LayerState { id: 2, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 0.0, 1.0], in_mix: false, ..Default::default() });
    let out = comp.add_output();
    let (a, b, m, loose) = (comp.new_id(), comp.new_id(), comp.new_id(), comp.new_id());
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    let full = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let s = o.mapping.add_surface(a);
    (s.corners, s.layer) = (full, Some(1));
    let s = o.mapping.add_surface(b);
    (s.corners, s.layer) = (full, Some(2));
    o.mapping.add_mask_on(m, b).unwrap().points = vec![[0.0, 0.0], [0.5, 0.0], [0.5, 1.0], [0.0, 1.0]];
    // A mask on no slice, over the bottom quarter.
    o.mapping.masks.push(crate::mapping::Mask { id: loose, points: vec![[0.0, 0.75], [1.0, 0.75], [1.0, 1.0], [0.0, 1.0]], ..Default::default() });
    o.mapping.enabled = true;
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_output_of(out).expect("output");
    let at = |x: u32, y: u32| { let i = ((y * w + x) * 4) as usize; [px[i], px[i + 1], px[i + 2]] };
    let left = at(w / 4, h / 4);
    let right = at(w * 3 / 4, h / 4);
    let bottom = at(w / 2 + 4, h * 7 / 8);
    assert!(left[1] > 200 && left[2] < 30, "the slice under shows where the top one is masked: {left:?}");
    assert!(right[2] > 200 && right[1] < 30, "the top slice where it isn't masked: {right:?}");
    assert!(bottom.iter().all(|c| *c < 20), "a mask on no slice blacks out everything: {bottom:?}");
}

/// Two slices, each with its own inverted mask ("only inside shows"), one inside the other (a user's two hexagons,
/// 2026-12-02): on its slice, each mask cuts that slice alone, so the outer picture shows around the inner one. The
/// same two masks on no slice are two windows on the whole output, joined where one holds the other: every slice
/// shows inside the bigger one, whole (the inner window used to come out with a black wedge through it).
#[test]
fn inverted_masks_on_two_slices_each_cut_their_own() {
    let Some(mut engine) = test_engine() else { return };
    let build = |on_slices: bool| {
        let mut comp = Composition { width: 64, height: 64, next_id: 100, ..Default::default() };
        comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 1.0, 0.0], in_mix: false, ..Default::default() });
        comp.layers.push(LayerState { id: 2, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 0.0, 1.0], in_mix: false, ..Default::default() });
        let out = comp.add_output();
        let (a, b, ma, mb) = (comp.new_id(), comp.new_id(), comp.new_id(), comp.new_id());
        let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
        let s = o.mapping.add_surface(a);
        (s.corners, s.layer) = ([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], Some(1));
        let s = o.mapping.add_surface(b);
        (s.corners, s.layer) = ([[0.3, 0.3], [0.7, 0.3], [0.7, 0.7], [0.3, 0.7]], Some(2));
        // The outer mask: 10% in from the output's edges. The inner one: 25% in from its slice's edges (0.4..0.6).
        let outer = vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]];
        if on_slices {
            let m = o.mapping.add_mask_on(ma, a).unwrap();
            (m.points, m.invert) = (outer, true);
            let m = o.mapping.add_mask_on(mb, b).unwrap();
            (m.points, m.invert) = (vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]], true);
        } else {
            o.mapping.masks.push(crate::mapping::Mask { id: ma, points: outer, invert: true, ..Default::default() });
            o.mapping.masks.push(crate::mapping::Mask { id: mb, points: vec![[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]], invert: true, ..Default::default() });
        }
        o.mapping.enabled = true;
        (comp, out)
    };
    let mut look = |on_slices: bool| {
        let (comp, out) = build(on_slices);
        engine.render(&comp, 0.0, &ModInputs::default());
        let (w, h, px) = engine.read_output_of(out).expect("output");
        let at = |x: f32, y: f32| { let i = (((y * h as f32) as u32 * w + (x * w as f32) as u32) * 4) as usize; [px[i], px[i + 1], px[i + 2]] };
        // Centre, the inner slice outside its mask, the outer slice around the inner one, the output's very edge.
        [at(0.5, 0.5), at(0.34, 0.5), at(0.2, 0.5), at(0.03, 0.5)]
    };
    let [centre, rim, around, edge] = look(true);
    assert!(centre[2] > 200 && centre[1] < 30, "the inner slice inside its mask: {centre:?}");
    assert!(rim[1] > 200 && rim[2] < 30, "the inner slice outside its mask is cut away: the outer one shows there: {rim:?}");
    assert!(around[1] > 200 && around[2] < 30, "the outer slice inside its own mask: {around:?}");
    assert!(edge.iter().all(|c| *c < 20), "the outer slice outside its mask: {edge:?}");
    let [centre, rim, around, edge] = look(false);
    assert!(centre[2] > 200 && rim[2] > 200, "on no slice: the inner slice shows whole inside the bigger window: {centre:?} {rim:?}");
    assert!(around[1] > 200 && around[2] < 30, "on no slice: the outer slice round it: {around:?}");
    assert!(edge.iter().all(|c| *c < 20), "on no slice: dark outside both windows: {edge:?}");
}

/// Blackout: a mapped output, its backdrop included, fades to black over the blackout time and back.
#[test]
fn blackout_takes_every_output_to_black_and_back() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, next_id: 100, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 1.0, 0.0], ..Default::default() });
    let out = comp.add_output();
    let sid = comp.new_id();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    o.mapping.add_surface(sid).corners = [[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]];
    o.mapping.enabled = true;
    o.background = "red.png".into();
    o.background_opacity = 1.0;
    let red: Vec<u8> = [255u8, 0, 0, 255].repeat(4 * 4);
    engine.set_output_background(out, Some((4, 4, &red)));
    let brightest = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (_, _, px) = engine.read_output_of(out).expect("output");
        px.chunks(4).map(|p| p[0].max(p[1]).max(p[2])).max().unwrap_or(0)
    };
    assert!(brightest(&mut engine, &comp) > 240, "lit to start with");
    comp.blackout_secs = 1.0;
    comp.step_blackout(10.0);
    comp.blackout_on = true;
    comp.step_blackout(10.1);
    assert!((comp.blackout - 0.1).abs() < 1e-4, "on its way: {}", comp.blackout);
    for i in 2..20 {
        comp.step_blackout(10.0 + i as f64 * 0.1);
    }
    assert_eq!(comp.blackout, 1.0);
    assert_eq!(brightest(&mut engine, &comp), 0, "slice and backdrop black");
    comp.blackout_on = false;
    comp.blackout_secs = 0.0;
    comp.step_blackout(13.0);
    assert_eq!(comp.blackout, 0.0, "no fade time: straight back");
    assert!(brightest(&mut engine, &comp) > 240, "lit again");
}

/// The particle fountain draws: some pixels lit, most of the picture dark.
#[test]
fn particles_draw_a_fountain() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 128, height: 72, ..Default::default() };
    let desc = crate::shaders::generator("particles").expect("built in");
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("particles".into()), generator_values: desc.defaults(), ..Default::default() });
    for _ in 0..3 {
        engine.render(&comp, 2.0, &ModInputs { time: 2.0, ..Default::default() });
    }
    let (_, _, px) = engine.read_output().expect("output");
    let lit = px.chunks(4).filter(|p| p[0].max(p[1]).max(p[2]) > 60).count() as f32 / (px.len() / 4) as f32;
    assert!(lit > 0.002 && lit < 0.5, "{lit} of the pixels lit");
}

/// Points (points.wgsl): a sphere of points, moved and turned, drawn as dots, lines and a mesh, through a layer
/// feed (16-bit float, so the places survive the trip) and colored from another layer. Each render lights some
/// of the picture and leaves most of it dark; particles born from the sphere draw too.
#[test]
fn points_shapes_travel_as_feeds_and_render() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 160, height: 90, next_id: 100, ..Default::default() };
    let shape = crate::shaders::generator("pts_shape").expect("built in");
    // 1 = the sphere, 2 = a color, 3 = Move on a feed of 1, 4 = the render on a feed of 3 colored by 2.
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("pts_shape".into()), generator_values: shape.defaults(), in_mix: false, ..Default::default() });
    comp.layers.push(LayerState { id: 2, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 0.2, 0.2], in_mix: false, ..Default::default() });
    let mv = comp.new_effect("pts_move").unwrap();
    comp.layers.push(LayerState { id: 3, source: SourceSpec::Feed { id: 1, name: "sphere".into(), before_fx: false }, effects: vec![mv], in_mix: false, ..Default::default() });
    let mut render = comp.new_effect("pts_dots").unwrap();
    render.other = 2;
    // (A few hundred points: thousands of added-up dots on so small a picture go white.)
    render.values[0] = 400.0;
    comp.layers.push(LayerState { id: 4, source: SourceSpec::Feed { id: 3, name: "moved".into(), before_fx: false }, effects: vec![render], ..Default::default() });
    comp.layers[2].effects[0].values[4] = 0.15;
    let lit = |engine: &mut Engine, comp: &Composition| {
        for i in 0..3 {
            engine.render(comp, i as f32 * 0.1, &ModInputs { time: i as f32 * 0.1, ..Default::default() });
        }
        let (_, _, px) = engine.read_output().expect("output");
        let n = (px.len() / 4) as f32;
        let lit = px.chunks(4).filter(|p| p[0].max(p[1]).max(p[2]) > 40).count() as f32 / n;
        // (The feed must carry negative places: the sphere's left half is x < 0.)
        let left = px.chunks(4).enumerate().filter(|(i, p)| i % 160 < 70 && p[0].max(p[1]).max(p[2]) > 40).count();
        let right = px.chunks(4).enumerate().filter(|(i, p)| i % 160 > 90 && p[0].max(p[1]).max(p[2]) > 40).count();
        assert!(left > 20 && right > 20, "both halves drawn: {left} left, {right} right");
        let reddish = px.chunks(4).filter(|p| p[0] > 60 && p[0] as u16 > p[1] as u16 + 20).count() as f32 / n;
        (lit, reddish)
    };
    let (dots, red) = lit(&mut engine, &comp);
    assert!(dots > 0.02 && dots < 0.7, "dots: {dots} lit");
    assert!(red > 0.01, "colored from the other layer: {red}");
    assert!(comp.layers[2].is_data() && comp.layers[3].is_data() && !comp.layers[1].is_data());
    for id in ["pts_lines", "pts_mesh"] {
        let mut fx = comp.new_effect(id).unwrap();
        fx.other = 2;
        fx.values[0] = 400.0;
        comp.layers[3].effects = vec![fx];
        let (frac, _) = lit(&mut engine, &comp);
        assert!(frac > 0.01 && frac < 0.9, "{id}: {frac} lit");
    }
    // Particles from the sphere: alive after a few frames, drawn as dots.
    let particles = comp.new_effect("pts_particles").unwrap();
    comp.layers[2].effects.push(particles);
    let mut dots = comp.new_effect("pts_dots").unwrap();
    dots.values[0] = 400.0;
    comp.layers[3].effects = vec![dots];
    let (frac, _) = lit(&mut engine, &comp);
    assert!(frac > 0.005 && frac < 0.7, "particles: {frac} lit");
    assert!(engine.failed_modules.is_empty(), "shader failures: {:?}", engine.failed_modules.keys().collect::<Vec<_>>());
}

/// Effects after a points render work on the render's picture at the canvas size, not at the size of the points
/// it read (a Model is a few texels: 40 x 3 here): an effect that changes nothing leaves the dots as they were.
#[test]
fn effects_after_a_points_render_run_at_the_canvas_size() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 160, height: 90, next_id: 100, ..Default::default() };
    // A model layer: a ring of 120 points, a texel each, uploaded the way the app's models.rs does.
    let (cols, rows) = (40u32, 3u32);
    let mut bytes = Vec::new();
    for i in 0..cols * rows {
        let a = i as f32 / (cols * rows) as f32 * std::f32::consts::TAU;
        for v in [a.cos() * 0.45, a.sin() * 0.45, 0.0, 1.0] {
            bytes.extend_from_slice(&crate::f16(v).to_le_bytes());
        }
    }
    let texture = engine.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("test model"),
        size: wgpu::Extent3d { width: cols, height: rows, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: crate::gpu::DATA_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    engine.queue().write_texture(
        wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        &bytes,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(cols * 8), rows_per_image: Some(rows) },
        wgpu::Extent3d { width: cols, height: rows, depth_or_array_layers: 1 },
    );
    engine.set_layer_texture(1, texture);
    let mut render = comp.new_effect("pts_dots").unwrap();
    render.values[13] = 1.0;
    let model = SourceSpec::Live { name: "Model".into(), format: crate::shaders::MODEL_POINTS.into(), url: String::new() };
    comp.layers.push(LayerState { id: 1, source: model, effects: vec![render], ..Default::default() });
    let shot = |engine: &mut Engine, comp: &Composition| {
        for _ in 0..2 {
            engine.render(comp, 0.0, &ModInputs::default());
        }
        engine.read_output().expect("output").2
    };
    let plain = shot(&mut engine, &comp);
    let lit = plain.chunks(4).filter(|p| p[0].max(p[1]).max(p[2]) > 40).count();
    assert!(lit > 50, "the ring is drawn: {lit} pixels");
    let mut same = comp.new_effect("invert").unwrap();
    same.values[0] = 0.0;
    comp.layers[0].effects.push(same);
    let after = shot(&mut engine, &comp);
    let diff = plain.iter().zip(&after).map(|(a, b)| (*a as i32 - *b as i32).unsigned_abs() as u64).sum::<u64>() as f64 / plain.len() as f64;
    assert!(diff < 1.0, "an effect that changes nothing changed the dots: {diff:.2} per channel on average");
    assert!(engine.failed_modules.is_empty());
}

/// A Points: Light on a layer of its own lights the render that links to it: a red light turns a white sphere red,
/// and the bright side is the side it comes from. With none, the default light (white) as before.
#[test]
fn a_points_light_box_lights_the_render() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 160, height: 90, next_id: 100, ..Default::default() };
    let shape = crate::shaders::generator("pts_shape").expect("built in");
    let mut mesh = comp.new_effect("pts_mesh").unwrap();
    mesh.values[0] = 2000.0;
    mesh.values[10] = 1.0;
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("pts_shape".into()), generator_values: shape.defaults(), effects: vec![mesh], ..Default::default() });
    let mut light = comp.new_effect(crate::shaders::POINTS_LIGHT).unwrap();
    light.values[2] = 0.0;
    light.values[3] = 1.0;
    comp.layers.push(LayerState { id: 2, source: SourceSpec::None, effects: vec![light], in_mix: false, ..Default::default() });
    let look = |engine: &mut Engine, comp: &Composition| {
        for _ in 0..2 {
            engine.render(comp, 0.0, &ModInputs::default());
        }
        let (_, _, px) = engine.read_output().expect("output");
        let lit: Vec<&[u8]> = px.chunks(4).filter(|p| p[0].max(p[1]).max(p[2]) > 30).collect();
        let red = lit.iter().filter(|p| p[0] as u16 > p[1] as u16 + 40 && p[0] as u16 > p[2] as u16 + 40).count() as f32 / lit.len().max(1) as f32;
        let left: u64 = px.chunks(4).enumerate().filter(|(i, _)| i % 160 < 80).map(|(_, p)| p[0] as u64 + p[1] as u64 + p[2] as u64).sum();
        let right: u64 = px.chunks(4).enumerate().filter(|(i, _)| i % 160 >= 80).map(|(_, p)| p[0] as u64 + p[1] as u64 + p[2] as u64).sum();
        (lit.len(), red, left as f64 / right.max(1) as f64)
    };
    let (n, red, _) = look(&mut engine, &comp);
    assert!(n > 200 && red < 0.05, "the default light is white: {n} lit, {red} red");
    comp.layers[0].effects[0].light = 2;
    let (n, red, from_left) = look(&mut engine, &comp);
    assert!(n > 200 && red > 0.5, "a red light: {n} lit, {red} red");
    comp.layers[1].effects[0].values[0] = 1.0;
    let (_, _, from_right) = look(&mut engine, &comp);
    let rows = |engine: &mut Engine, comp: &Composition| {
        for _ in 0..2 {
            engine.render(comp, 0.0, &ModInputs::default());
        }
        let px = engine.read_output().expect("output").2;
        let top: u64 = px.chunks(4).enumerate().filter(|(i, _)| i / 160 < 45).map(|(_, p)| p[0] as u64).sum();
        let bottom: u64 = px.chunks(4).enumerate().filter(|(i, _)| i / 160 >= 45).map(|(_, p)| p[0] as u64).sum();
        top as f64 / bottom.max(1) as f64
    };
    comp.layers[1].effects[0].values[0] = 0.0;
    comp.layers[1].effects[0].values[1] = 1.0;
    let above = rows(&mut engine, &comp);
    comp.layers[1].effects[0].values[1] = -1.0;
    let below = rows(&mut engine, &comp);
    assert!(from_left > 1.1 && from_right < 0.9, "from the left (the default), then the right: left/right {from_left:.2} then {from_right:.2}");
    assert!(above > 1.1 && below < 0.9, "from above, then below: top/bottom {above:.2} then {below:.2}");

    assert!(engine.failed_modules.is_empty(), "{:?}", engine.failed_modules.keys().collect::<Vec<_>>());
}

/// A look fade: the old picture shows first and gives way to the new one over the fade.
#[test]
fn a_new_look_fades_in() {
    let Some(mut engine) = test_engine() else { return };
    let solid = |v: f32| {
        let mut comp = Composition { width: 32, height: 32, ..Default::default() };
        comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![v, v, v], ..Default::default() });
        comp
    };
    let red = |engine: &mut Engine, comp: &Composition, t: f32| {
        engine.render(comp, t, &ModInputs { time: t, ..Default::default() });
        let (_, _, px) = engine.read_output().expect("output");
        px[0] as f32 / 255.0
    };
    let (white, black) = (solid(1.0), solid(0.0));
    assert!(red(&mut engine, &white, 0.0) > 0.95);
    engine.fade_in_next(2.0);
    assert!(red(&mut engine, &black, 1.0) > 0.95, "starts from the old picture");
    let mid = red(&mut engine, &black, 2.0);
    assert!((0.3..0.7).contains(&mid), "halfway: {mid}");
    assert!(red(&mut engine, &black, 3.5) < 0.05, "done");
}

/// A held monitor keeps its last picture while the layer changes; released, it follows again.
#[test]
fn held_monitors_keep_their_picture() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() });
    let shown = |engine: &mut Engine, comp: &Composition, hold: bool| {
        engine.request_monitors(vec![(1, 16, 16)]);
        engine.hold_monitors(if hold { vec![0] } else { Vec::new() });
        engine.render(comp, 0.0, &ModInputs::default());
        let t = engine.monitor(0).expect("monitor");
        engine.read_target(t).expect("read").2[0]
    };
    assert!(shown(&mut engine, &comp, false) > 240);
    comp.layers[0].generator_values = vec![0.0, 0.0, 0.0];
    assert!(shown(&mut engine, &comp, true) > 240, "held: still white");
    assert!(shown(&mut engine, &comp, false) < 15, "released: black now");
}

/// A layer's thumbnail reads back (a clip's chosen picture comes from it).
#[test]
fn a_layer_thumbnail_reads_back() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 64, height: 36, ..Default::default() };
    comp.layers.push(LayerState { id: 3, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 1.0, 0.0], ..Default::default() });
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_layer_thumbnail(3).expect("thumbnail");
    assert!(w > 0 && h > 0);
    assert!(px[1] > 240 && px[0] < 15, "green: {:?}", &px[..4]);
    assert!(engine.read_layer_thumbnail(99).is_none());
}

/// A user blend mode: `src` is the layer, `below` the stack under it; the layer's opacity mixes the result in.
#[test]
fn a_user_blend_mode_blends() {
    let Some(mut engine) = test_engine() else { return };
    let source = "// @name Difference\n// @kind blend\n\n@fragment\nfn main(in: VOut) -> @location(0) vec4f {\n    return vec4f(abs(src(in.uv).rgb - below(in.uv).rgb), 1.0);\n}\n";
    let desc = engine.compile_custom("customblend:difference", source).expect("compiles");
    assert!(crate::shaders::mixer(desc.id).is_some(), "listed as a mixer");
    let mut comp = Composition { width: 32, height: 32, ..Default::default() };
    let solid = |id: u64, v: f32| LayerState { id, source: SourceSpec::Generator("solid".into()), generator_values: vec![v, v, v], ..Default::default() };
    comp.layers.push(solid(1, 0.8));
    let mut top = solid(2, 0.3);
    top.mixer = Some(desc.id.to_string());
    comp.layers.push(top);
    let red = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        engine.read_output().expect("output").2[0] as f32 / 255.0
    };
    let v = red(&mut engine, &comp);
    assert!((v - 0.5).abs() < 0.03, "|0.3 - 0.8| = {v}");
    comp.layers[1].opacity = 0.5;
    let v = red(&mut engine, &comp);
    assert!((v - 0.65).abs() < 0.03, "half way back to 0.8: {v}");
}

/// 360 View: a panorama whose middle half (in front) is green and the rest red: looking ahead shows green, turned
/// half way round red, and tilted straight up the top row's color.
#[test]
fn view_360_looks_around_a_panorama() {
    let Some(mut engine) = test_engine() else { return };
    // (The output has the panorama's shape: a master effect sees the finished picture, which a square would crop.)
    let mut comp = Composition { width: 64, height: 32, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Image { name: "pano".into(), path: None }, ..Default::default() });
    let (w, h) = (64u32, 32u32);
    let pano: Vec<u8> = (0..w * h).flat_map(|i| if (16..48).contains(&(i % w)) { [0, 255, 0, 255] } else { [255, 0, 0, 255] }).collect();
    engine.upload_rgba(1, w, h, &pano);
    comp.master_effects.push(EffectState { id: 9, effect: "view_360".into(), enabled: true, values: vec![0.0, 0.0, 60.0, 0.0], mix: 1.0, mods: Vec::new(), blend: Default::default(), other: 0, light: 0 });
    let centre = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (w, h, px) = engine.read_output().expect("output");
        let i = (((h / 2) * w + w / 2) * 4) as usize;
        (px[i], px[i + 1])
    };
    let (r, g) = centre(&mut engine, &comp);
    assert!(g > 200 && r < 50, "ahead: green ({r}, {g})");
    comp.master_effects[0].values[0] = 0.5;
    let (r, g) = centre(&mut engine, &comp);
    assert!(r > 200 && g < 50, "turned round: red ({r}, {g})");
}

/// Hide Face (black): the face's spot goes dark, the rest of the picture stays.
#[test]
fn hide_face_covers_only_the_face() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 64, height: 64, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() });
    // Face at the top left quarter (Y counts up), black style.
    let values = vec![0.25, 0.75, 0.3, 1.0, 2.0, 24.0];
    comp.master_effects.push(EffectState { id: 9, effect: "hide_face".into(), enabled: true, values, mix: 1.0, mods: Vec::new(), blend: Default::default(), other: 0, light: 0 });
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, _, px) = engine.read_output().expect("output");
    let at = |x: u32, y: u32| px[((y * w + x) * 4) as usize];
    assert!(at(16, 16) < 10, "face hidden");
    assert!(at(48, 48) > 245, "the rest untouched");
    comp.master_effects[0].values[3] = 0.0;
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, _, px) = engine.read_output().expect("output");
    assert!(px[((16 * w + 16) * 4) as usize] > 245, "no face found: nothing hidden");
}

/// Blur Background: where the matte says "person" (left half) the checkerboard stays sharp, the rest is blurred.
#[test]
fn blur_background_keeps_the_person_sharp() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 128, height: 64, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Generator("checker".into()), ..Default::default() };
    layer.generator_values = crate::shaders::generator("checker").unwrap().defaults();
    layer.generator_values[0] = 40.0;
    if let Some(v) = layer.generator_values.get_mut(1) {
        *v = 0.0;
    }
    layer.effects.push(EffectState { id: 5, effect: "blur_bg".into(), enabled: true, values: vec![1.0, 0.5, 0.05, 0.0], mix: 1.0, mods: Vec::new(), blend: Default::default(), other: 0, light: 0 });
    comp.layers.push(layer);
    let mask: Vec<u8> = (0..32 * 16).map(|i| if i % 32 < 16 { 255 } else { 0 }).collect();
    engine.set_matte(1, 32, 16, &mask);
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_output().expect("output");
    // How far each half's pixels are from mid-gray: sharp squares are far, blur pulls them in.
    let spread = |x0: u32, x1: u32| {
        let mut sum = 0.0;
        let mut n = 0.0;
        for y in 8..h - 8 {
            for x in x0..x1 {
                sum += (px[((y * w + x) * 4) as usize] as f32 / 255.0 - 0.5).abs();
                n += 1.0;
            }
        }
        sum / n
    };
    let (person, background) = (spread(8, 56), spread(72, 120));
    assert!(person > 0.4, "sharp: {person}");
    assert!(background < person - 0.15, "blurred: {background} vs {person}");
}

/// Palette: a dark gray with only black and white to choose from becomes black; a light one white.
#[test]
fn palette_snaps_to_the_nearest_colour() {
    let Some(mut engine) = test_engine() else { return };
    let red_of = |engine: &mut Engine, grey: f32| {
        let mut comp = Composition { width: 16, height: 16, ..Default::default() };
        let mut l = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![grey, grey, grey], ..Default::default() };
        let mut values = crate::shaders::effect("palette").unwrap().defaults();
        values[..6].copy_from_slice(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        values[18] = 2.0;
        l.effects.push(EffectState { id: 2, effect: "palette".into(), enabled: true, values, mix: 1.0, mods: Vec::new(), blend: Default::default(), other: 0, light: 0 });
        comp.layers.push(l);
        engine.render(&comp, 0.0, &ModInputs::default());
        engine.read_output().expect("output").2[0]
    };
    assert!(red_of(&mut engine, 0.3) < 5);
    assert!(red_of(&mut engine, 0.7) > 250);
}

/// Smooth edges: a diamond-shaped slice has in-between pixels along its edges only when the output smooths them.
#[test]
fn smooth_outputs_soften_slice_edges() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 64, height: 64, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() });
    let out = comp.add_output();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    (o.width, o.height) = (64, 64);
    o.mapping.enabled = true;
    o.mapping.add_surface(50).corners = [[0.5, 0.05], [0.95, 0.5], [0.5, 0.95], [0.05, 0.5]];
    let soft = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (_, _, px) = engine.read_output_of(out).expect("output");
        px.chunks(4).filter(|p| p[0] > 30 && p[0] < 225).count()
    };
    let hard = soft(&mut engine, &comp);
    comp.outputs[0].smooth = true;
    let smooth = soft(&mut engine, &comp);
    assert!(smooth > hard + 40, "edges: {hard} in-between pixels sharp, {smooth} smooth");
    let (w, h, _) = engine.read_output_of(out).unwrap();
    assert_eq!((w, h), (64, 64), "the output keeps its size");
}

/// LED pixels that average their cell: 9 samples each go to the GPU and come back, and every pixel gets its color.
#[test]
fn averaged_led_pixels_sample_on_the_gpu() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, ..Default::default() };
    let mut grey = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    grey.generator_values = vec![0.5, 0.25, 1.0];
    comp.layers.push(grey);
    let strip = crate::Fixture { cols: 3, points: [[0.1, 0.5], [0.9, 0.5], [0.0; 2], [0.0; 2]], average: true, gamma: 1.0, ..Default::default() };
    comp.dmx.fixtures.push(strip);
    let points = comp.dmx.sample_points();
    assert_eq!(points.len(), 27);
    engine.set_sample_points(&points);
    let mut colors = None;
    for _ in 0..20 {
        engine.request_samples();
        engine.render(&comp, 0.0, &ModInputs::default());
        if let Some(c) = engine.take_samples() {
            colors = Some(c);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let colors = colors.expect("samples came back");
    assert_eq!(colors.len(), 27);
    let u = comp.dmx.universes(&colors, 0.0);
    let data = u.values().next().unwrap();
    for px in data[..9].chunks(3) {
        assert!(px[0].abs_diff(128) < 3 && px[1].abs_diff(64) < 3 && px[2] > 250, "{px:?}");
    }
}

/// Mesh handles reach the output: bending a mesh point's curve moves the picture between the points (and the
/// cached mesh is rebuilt for it), straightening it puts the picture back.
#[test]
fn mesh_handles_bend_the_output() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 64, height: 64, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() });
    let out = comp.add_output();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    (o.width, o.height) = (64, 64);
    o.mapping.enabled = true;
    let s = o.mapping.add_surface(50);
    s.corners = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]];
    s.mesh = Some(crate::mapping::Mesh::from_corners(&s.corners, 2, 2));
    let lit = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (_, _, px) = engine.read_output_of(out).expect("output");
        px.chunks(4).map(|p| p[0] > 128).collect::<Vec<_>>()
    };
    let flat = lit(&mut engine, &comp);
    // The top edge's middle point: its curve across pulled steeply up and down (an S along the edge).
    fn mesh(comp: &mut Composition) -> &mut crate::mapping::Mesh {
        comp.outputs[0].mapping.surfaces[0].mesh.as_mut().unwrap()
    }
    mesh(&mut comp).set_direction(1, 0, [0.3, 0.4]);
    let bent = lit(&mut engine, &comp);
    let moved = flat.iter().zip(&bent).filter(|(a, b)| a != b).count();
    assert!(moved > 20, "{moved} pixels changed");
    mesh(&mut comp).reset_handles(1);
    assert_eq!(lit(&mut engine, &comp), flat, "straightened: as before");
}

/// Deep color keeps detail 8 bits lose: white under black at 99.8% leaves 0.2% (8-bit rounds that up to 1/255),
/// then three gain effects multiply it 64 times. Deep color shows about 13%, 8-bit about 25%.
#[test]
fn deep_colour_keeps_fine_detail() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() });
    comp.layers.push(LayerState { id: 2, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 0.0, 0.0], opacity: 0.998, ..Default::default() });
    for id in 10..13 {
        comp.master_effects.push(crate::EffectState { id, effect: "color_match".into(), enabled: true, values: vec![4.0, 4.0, 4.0, 0.0, 0.0, 0.0], mix: 1.0, mods: Vec::new(), blend: Default::default(), other: 0, light: 0 });
    }
    if !crate::gpu::deep_colour() {
        return;
    }
    let shallow = middle(&mut engine, &comp)[0];
    comp.deep_color = true;
    let deep = middle(&mut engine, &comp)[0];
    assert!(shallow > 55 && deep < 45 && deep > 20, "8-bit {shallow}, deep {deep}");
}

/// Deep color changes no look: every saved test project renders the same at the same moment with it on and off
/// (only rounding differs).
#[test]
fn deep_colour_keeps_every_look() {
    let Some(mut engine) = test_engine() else { return };
    if !crate::gpu::deep_colour() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/old_projects");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).collect();
    files.sort();
    for path in files {
        let Ok(mut comp) = Composition::from_json(&std::fs::read_to_string(&path).unwrap()) else { continue };
        (comp.width, comp.height) = (160, 90);
        let picture = |engine: &mut Engine, comp: &Composition| {
            for _ in 0..3 {
                engine.render(comp, 1.5, &ModInputs::default());
            }
            engine.read_output().expect("output").2
        };
        comp.deep_color = false;
        let flat = picture(&mut engine, &comp);
        comp.deep_color = true;
        let deep = picture(&mut engine, &comp);
        let diff = flat.iter().zip(&deep).map(|(a, b)| a.abs_diff(*b) as u64).sum::<u64>() as f64 / flat.len().max(1) as f64;
        assert!(diff < 2.0, "{}: mean difference {diff:.2}", path.display());
    }
}

/// A 3D model's light and edges reach the output: shaded, its gray faces come out at different brightnesses;
/// with edges, bright lines appear.
#[test]
fn model_light_and_edges_draw() {
    let Some(mut engine) = test_engine() else { return };
    let cube = "v -1 -1 1\nv 1 -1 1\nv 1 1 1\nv -1 1 1\nv -1 -1 -1\nv 1 -1 -1\nv 1 1 -1\nv -1 1 -1\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n\
f 1/1 2/2 3/3 4/4\nf 6/1 5/2 8/3 7/4\nf 5/1 1/2 4/3 8/4\nf 2/1 6/2 7/3 3/4\nf 4/1 3/2 7/3 8/4\nf 5/1 6/2 2/3 1/4\n";
    let path = std::env::temp_dir().join("phosphor-gpu-lit-cube.obj");
    std::fs::write(&path, cube).unwrap();
    let mut comp = Composition { width: 64, height: 64, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.5, 0.5, 0.5], ..Default::default() });
    let out = comp.add_output();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    (o.width, o.height) = (128, 128);
    o.mapping.enabled = true;
    o.mapping.add_surface(50).model = Some(crate::mapping::Model3d { path: path.to_string_lossy().to_string(), yaw: 0.08, pitch: 0.06, ..Default::default() });
    let levels = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (_, _, px) = engine.read_output_of(out).expect("output");
        let lit: Vec<u8> = px.chunks(4).map(|p| p[0]).filter(|v| *v > 8).collect();
        let mut kinds: Vec<u8> = lit.iter().map(|v| v / 16).collect();
        kinds.sort();
        kinds.dedup();
        (kinds.len(), lit.iter().filter(|v| **v > 200).count())
    };
    let model = |comp: &mut Composition| comp.outputs[0].mapping.surfaces[0].model.as_mut().unwrap().clone();
    let (flat_kinds, flat_bright) = levels(&mut engine, &comp);
    let mut m = model(&mut comp);
    m.shade = 1.0;
    m.light = [0.05, 0.0];
    comp.outputs[0].mapping.surfaces[0].model = Some(m.clone());
    let (lit_kinds, _) = levels(&mut engine, &comp);
    m.edges = 3.0;
    comp.outputs[0].mapping.surfaces[0].model = Some(m);
    let (_, edge_bright) = levels(&mut engine, &comp);
    if let Ok(dump) = std::env::var("PHOSPHOR_DUMP_PPM") {
        let (w, h, px) = engine.read_output_of(out).unwrap();
        let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
        ppm.extend(px.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
        std::fs::write(dump, ppm).unwrap();
    }
    let _ = std::fs::remove_file(&path);
    assert!(lit_kinds >= flat_kinds + 2, "shaded faces: {flat_kinds} brightness bands flat, {lit_kinds} lit");
    assert!(edge_bright > flat_bright + 100, "edges: {flat_bright} bright pixels before, {edge_bright} after");
}

/// Shadows reach the output: a box over a floor under a light from above darkens part of the lit floor. The model
/// has no texture coordinates: Box wrapping spreads the picture over the floor (from the front it gets one row).
#[test]
fn model_shadows_draw() {
    let Some(mut engine) = test_engine() else { return };
    let obj = "v -3 -1 -3\nv -3 -1 3\nv 3 -1 3\nv 3 -1 -3\n\
v -0.5 0 0.5\nv 0.5 0 0.5\nv 0.5 1 0.5\nv -0.5 1 0.5\nv -0.5 0 -0.5\nv 0.5 0 -0.5\nv 0.5 1 -0.5\nv -0.5 1 -0.5\n\
f 1 2 3 4\nf 5 6 7 8\nf 10 9 12 11\nf 9 5 8 12\nf 6 10 11 7\nf 8 7 11 12\nf 9 10 6 5\n";
    let path = std::env::temp_dir().join("phosphor-gpu-shadow.obj");
    std::fs::write(&path, obj).unwrap();
    let mut comp = Composition { width: 64, height: 64, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.8, 0.8, 0.8], ..Default::default() });
    let out = comp.add_output();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    (o.width, o.height) = (160, 160);
    o.mapping.enabled = true;
    let model = crate::mapping::Model3d { path: path.to_string_lossy().to_string(), yaw: 0.05, pitch: 0.08, cull: false, light: [0.03, 0.22], uv_mode: crate::mapping::UvMode::Box, ..Default::default() };
    o.mapping.add_surface(50).model = Some(model.clone());
    let dark = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (_, _, px) = engine.read_output_of(out).expect("output");
        (px.chunks(4).filter(|p| p[0] > 0 && p[0] < 60).count(), px.chunks(4).filter(|p| p[0] > 150).count())
    };
    let (before, _) = dark(&mut engine, &comp);
    comp.outputs[0].mapping.surfaces[0].model = Some(crate::mapping::Model3d { shadows: 0.9, ..model });
    let (after, bright) = dark(&mut engine, &comp);
    if let Ok(dump) = std::env::var("PHOSPHOR_DUMP_PPM") {
        let (w, h, px) = engine.read_output_of(out).unwrap();
        let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
        ppm.extend(px.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
        std::fs::write(dump, ppm).unwrap();
    }
    let _ = std::fs::remove_file(&path);
    assert!(after > before + 100 && bright > after, "dark pixels {before} then {after}, still lit {bright}");
}

/// An output with mapping on and only a mask ("only inside shows"): the picture still shows inside it with a corner
/// dragged past the output's edge, and all of it once the mask is dragged right off (it's left out).
#[test]
fn a_mask_past_the_edge_keeps_the_picture() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, next_id: 100, ..Default::default() };
    let mut l = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    l.generator_values = vec![0.0, 1.0, 0.0];
    comp.layers.push(l);
    let out = comp.add_output();
    let mid = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (w, h, px) = engine.read_output_of(out).expect("output");
        px[((h / 2 * w + w / 2) * 4 + 1) as usize]
    };
    let mask_id = comp.new_id();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    o.mapping.enabled = true;
    let m = o.mapping.add_mask(mask_id);
    m.points = vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]];
    m.invert = true;
    let inside = mid(&mut engine, &comp);
    comp.outputs[0].mapping.masks[0].points[1] = [1.4, 0.1];
    let past = mid(&mut engine, &comp);
    comp.outputs[0].mapping.masks[0].points = vec![[1.2, 0.2], [1.8, 0.2], [1.8, 0.8], [1.2, 0.8]];
    let off = mid(&mut engine, &comp);
    assert!(inside > 200 && past > 200 && off > 200, "inside {inside} past the edge {past} all off {off}");
}

/// A mask's transform moves what it hides on the output (and so can be animated): the hidden square moves right.
#[test]
fn a_mask_transform_moves_it_on_the_output() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, next_id: 100, ..Default::default() };
    let mut l = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    l.generator_values = vec![0.0, 1.0, 0.0];
    comp.layers.push(l);
    let out = comp.add_output();
    let mask_id = comp.new_id();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    o.mapping.enabled = true;
    o.mapping.add_mask(mask_id).points = vec![[0.0, 0.0], [0.5, 0.0], [0.5, 1.0], [0.0, 1.0]];
    let green_at = |engine: &mut Engine, comp: &Composition, x: f32| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (w, h, px) = engine.read_output_of(out).expect("output");
        px[((h / 2 * w + (x * w as f32) as u32) * 4 + 1) as usize]
    };
    assert!(green_at(&mut engine, &comp, 0.25) < 30 && green_at(&mut engine, &comp, 0.75) > 200, "the left half is hidden");
    comp.outputs[0].mapping.masks[0].transform.x = 0.5;
    assert!(green_at(&mut engine, &comp, 0.25) > 200 && green_at(&mut engine, &comp, 0.75) < 30, "moved: the right half is hidden");
}

/// A slice's transform moves its picture on the output (so it can be animated): the slice moves to the right half.
#[test]
fn a_slice_transform_moves_its_picture() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 32, next_id: 100, ..Default::default() };
    let mut l = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    l.generator_values = vec![0.0, 1.0, 0.0];
    comp.layers.push(l);
    let out = comp.add_output();
    let sid = comp.new_id();
    let o = comp.outputs.iter_mut().find(|o| o.id == out).unwrap();
    o.mapping.enabled = true;
    o.mapping.add_surface(sid).corners = [[0.0, 0.0], [0.5, 0.0], [0.5, 1.0], [0.0, 1.0]];
    let green_at = |engine: &mut Engine, comp: &Composition, x: f32| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (w, h, px) = engine.read_output_of(out).expect("output");
        px[((h / 2 * w + (x * w as f32) as u32) * 4 + 1) as usize]
    };
    assert!(green_at(&mut engine, &comp, 0.25) > 200 && green_at(&mut engine, &comp, 0.75) < 30, "on the left");
    comp.outputs[0].mapping.surfaces[0].transform.x = 0.5;
    assert!(green_at(&mut engine, &comp, 0.25) < 30 && green_at(&mut engine, &comp, 0.75) > 200, "moved right");
}

/// The Explorer's picked tile, center stage: a `Stage` preview comes at `STAGE_WIDTH` (a tile's at `PREVIEW_WIDTH`),
/// for the mix and for a selected layer (whose full picture is kept that frame), and a tile beside it keeps its size.
#[test]
fn a_stage_preview_is_drawn_big() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 320, height: 180, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Generator("plasma".into()), ..Default::default() });
    let fx = crate::model::EffectState { id: 9_000_001, effect: "invert".into(), enabled: true, values: Vec::new(), mix: 1.0, mods: Vec::new(), blend: Default::default(), other: 0, light: 0 };
    for source in [MASTER_ID, 1] {
        for _ in 0..3 {
            engine.request_previews(source, vec![
                (PreviewItem::Stage(Box::new(PreviewItem::Effect(fx.clone()))), PreviewRefresh::Live),
                (PreviewItem::Effect(fx.clone()), PreviewRefresh::Live),
                (PreviewItem::Stage(Box::new(PreviewItem::Generator("plasma".into()))), PreviewRefresh::Live),
            ]);
            engine.render(&comp, 0.0, &ModInputs::default());
        }
        let size = |i: usize| engine.preview(i).map(|t| (t.width, t.height));
        assert_eq!(size(0), Some((STAGE_WIDTH, STAGE_WIDTH * 180 / 320)), "effect, source {source}");
        assert_eq!(size(1), Some((PREVIEW_WIDTH, PREVIEW_WIDTH * 180 / 320)), "tile, source {source}");
        assert_eq!(size(2), Some((STAGE_WIDTH, STAGE_WIDTH * 180 / 320)), "generator, source {source}");
    }
    // Nothing big asked for any more: the layer's full picture is no longer kept for it.
    engine.request_previews(1, vec![(PreviewItem::Effect(fx), PreviewRefresh::Live)]);
    assert_eq!(engine.stage_source(), None);
}

/// The alignment grid mirrors itself round the middle of the output: on a 16:9 output the rows of square cells
/// leave the same part row at the top and the bottom (they started at the top: a part row at the bottom only, and
/// the grid looked off center on the projector).
#[test]
fn the_grid_is_centred() {
    let Some(mut engine) = test_engine() else { return };
    let (w, h) = (160u32, 90u32);
    let mut comp = Composition { width: w, height: h, ..Default::default() };
    let mut black = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    black.generator_values = vec![0.0, 0.0, 0.0];
    comp.layers.push(black);
    comp.ensure_outputs();
    let oid = comp.outputs[0].id;
    comp.outputs[0].grid = crate::model::GridOverlay { on: true, cells: 8, crosshair: false, width: 1.0, ..Default::default() };
    engine.render(&comp, 0.0, &ModInputs::default());
    let (ow, oh, px) = engine.read_output_of(oid).expect("output");
    assert_eq!((ow, oh), (w, h));
    // Down a column between two vertical lines (x = 30: lines every 20 px from the center at 80): the rows lit.
    let lit = |y: u32| px[((y * ow + 30) * 4) as usize] > 60;
    let rows: Vec<u32> = (3..oh - 3).filter(|y| lit(*y) && !lit(*y - 1)).collect();
    // Cells of 20 px from the middle (45): lines at 5, 25, 45, 65, 85 → the ones inside the border band.
    assert!(rows.iter().any(|y| (44..=46).contains(y)), "a line through the middle: {rows:?}");
    let above = rows.iter().filter(|y| **y < 44).count();
    let below = rows.iter().filter(|y| **y > 46).count();
    assert_eq!(above, below, "as many lines above the middle as below: {rows:?}");
}

/// A layer placed in 3D (here a hair of depth, as a slider leaves it) keeps its fit: a square picture on a 16:9
/// canvas, Fit, stays square with black either side (it was stretched across the whole canvas).
#[test]
fn depth_keeps_the_fit() {
    let Some(mut engine) = test_engine() else { return };
    let (w, h) = (160u32, 90u32);
    let mut comp = Composition { width: w, height: h, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Movie { name: "sq".into(), path: Some("sq.png".into()) }, fit: crate::FitMode::Fit, ..Default::default() };
    layer.transform.z = -0.003;
    comp.layers.push(layer);
    engine.upload_rgba(1, 8, 8, &[255u8; 8 * 8 * 4]);
    engine.render(&comp, 0.0, &ModInputs::default());
    let (ow, _, px) = engine.read_output().expect("output");
    let at = |x: u32| px[((45 * ow + x) * 4) as usize];
    assert!(at(80) > 200, "the middle is the picture");
    assert!(at(10) < 30 && at(150) < 30, "black beside a square picture: {} {}", at(10), at(150));
}

/// Transform on MASTER moves the whole output: a white picture scaled to half and moved a quarter right leaves the left
/// side see-through (black) and lands right of the middle; at its defaults it changes nothing.
#[test]
fn transform_on_master_moves_the_whole_output() {
    let Some(mut engine) = test_engine() else { return };
    let (w, h) = (160u32, 90u32);
    let mut comp = Composition { width: w, height: h, ..Default::default() };
    let mut white = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    white.generator_values = vec![1.0, 1.0, 1.0];
    comp.layers.push(white);
    let mut fx = comp.new_effect("transform").expect("transform effect");
    let row = |engine: &mut Engine, comp: &Composition| {
        engine.render(comp, 0.0, &ModInputs::default());
        let (ow, _, px) = engine.read_output().expect("output");
        move |x: u32| px[((45 * ow + x) * 4) as usize]
    };
    comp.master_effects.push(fx.clone());
    let at = row(&mut engine, &comp);
    assert!(at(5) > 200 && at(155) > 200, "defaults: the whole picture");
    fx.values = vec![0.25, 0.0, 0.5, 1.0, 1.0, 0.0, 0.0, 0.0];
    comp.master_effects = vec![fx];
    let at = row(&mut engine, &comp);
    assert!(at(30) < 30, "left side empty: {}", at(30));
    assert!(at(120) > 200, "picture right of the middle: {}", at(120));
}

/// Compiling a Shader Editor shader again frees the previous compile's module, pipelines and pass plan (each compile
/// used to leave them behind), and a layer using it keeps drawing; deleting it frees the last one.
#[test]
fn recompiling_a_user_shader_frees_the_old_one() {
    let Some(mut engine) = test_engine() else { return };
    let source = crate::custom::TEMPLATES.iter().find(|t| t.source.contains("// @feedback")).expect("a feedback template").source;
    let id = "custom:recompile_leak_test";
    let first = engine.compile_custom(id, source).expect("compiles").entry;
    assert!(crate::shaders::pass_plan(first).is_some(), "a feedback shader has a plan");
    let mut comp = Composition { width: 16, height: 16, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() };
    layer.effects.push(comp.new_effect(id).expect("listed as an effect"));
    comp.layers.push(layer);
    engine.render(&comp, 0.0, &ModInputs::default());
    let second = engine.compile_custom(id, source).expect("compiles again").entry;
    assert_ne!(first, second);
    assert!(!engine.gpu.keeps(first), "the old module and pipelines are gone");
    assert!(crate::shaders::pass_plan(first).is_none(), "the old pass plan is gone");
    assert!(engine.gpu.keeps(second));
    let px = middle(&mut engine, &comp);
    assert!(px[0] > 200, "still draws after the recompile: {px:?}");
    engine.remove_custom(id);
    assert!(!engine.gpu.keeps(second) && crate::shaders::pass_plan(second).is_none(), "deleted: nothing kept");
    assert!(crate::shaders::effect(id).is_none());
}

/// A removed effect's history (trails) and multi-pass buffers are freed while its layer stays; a switched-off one
/// keeps them.
#[test]
fn a_removed_effects_buffers_are_freed() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() };
    let trails = comp.new_effect("trails").expect("trails");
    let trails_id = trails.id;
    layer.effects.push(trails);
    comp.layers.push(layer);
    engine.render(&comp, 0.0, &ModInputs::default());
    assert!(engine.layers[&1].history.contains_key(&trails_id), "trails keep their last picture");
    comp.layers[0].effects[0].enabled = false;
    engine.render(&comp, 0.0, &ModInputs::default());
    assert!(engine.layers[&1].history.contains_key(&trails_id), "switched off: kept");
    comp.layers[0].effects.clear();
    engine.render(&comp, 0.0, &ModInputs::default());
    assert!(engine.layers[&1].history.is_empty(), "removed: freed");
}

/// Two Rutt-Etra effects in one chain each draw into their own picture (they shared one: the second drew into the
/// picture it was reading, a GPU error every frame; bug report 2026-11-24).
#[test]
fn two_rutt_etras_in_a_chain_dont_share_a_picture() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 64, height: 64, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![1.0, 1.0, 1.0], ..Default::default() };
    for id in ["rutt_etra_points", "rutt_etra"] {
        layer.effects.push(comp.new_effect(id).expect(id));
    }
    comp.layers.push(layer);
    let scope = engine.gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
    for _ in 0..3 {
        engine.render(&comp, 0.0, &ModInputs::default());
        let _ = engine.read_output();
    }
    let error = pollster::block_on(scope.pop());
    assert!(error.is_none(), "{error:?}");
    assert_eq!(engine.layers[&1].rutt.len(), 2);
    comp.layers[0].effects.pop();
    engine.render(&comp, 0.0, &ModInputs::default());
    assert_eq!(engine.layers[&1].rutt.len(), 1, "removed: freed");
}

/// Layers' effect chains draw in one shared set of pictures (one after the other), and each layer still shows its
/// own result: red and blue inverted (cyan and yellow), added together = white; a slice with effects reading the
/// master's chain after it keeps the master's picture (the master's set is never lent out mid-frame).
#[test]
fn effect_chains_share_their_pictures_and_keep_their_own_results() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 16, height: 16, next_id: 100, ..Default::default() };
    for (id, rgb) in [(1, [1.0, 0.0, 0.0]), (2, [0.0, 0.0, 1.0])] {
        let mut l = LayerState { id, source: SourceSpec::Generator("solid".into()), generator_values: rgb.to_vec(), ..Default::default() };
        l.effects.push(comp.new_effect("invert").unwrap());
        if id == 2 {
            l.blend = crate::BlendMode::Add;
        }
        comp.layers.push(l);
    }
    let px = middle(&mut engine, &comp);
    assert!(px[0] > 250 && px[1] > 250 && px[2] > 250, "cyan + yellow = white: {px:?}");
    assert_eq!(engine.chains.set_count(), 1, "two chains of one size, one after the other: one set");
    // Master effects (invert: black), then an output whose one slice runs its own effects on the master.
    let master_fx = comp.new_effect("invert").unwrap();
    comp.master_effects.push(master_fx);
    let mut out = crate::model::OutputConfig { id: 50, enabled: true, ..Default::default() };
    out.mapping.enabled = true;
    let mut slice = crate::mapping::Surface { id: 60, ..Default::default() };
    slice.effects.push(comp.new_effect("invert").unwrap());
    out.mapping.surfaces.push(slice);
    comp.outputs.push(out);
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, px) = engine.read_output_of(50).expect("output 50");
    let i = ((h / 2 * w + w / 2) * 4) as usize;
    assert!(px[i] > 250 && px[i + 1] > 250 && px[i + 2] > 250, "white, inverted by the master, inverted by the slice: {:?}", &px[i..i + 4]);
}

/// A layer nobody sees (faded out) is drawn at its thumbnail's size, its thumbnail still right; faded up, it's drawn
/// at full size that same frame. One with trails keeps its full size (they'd start over).
#[test]
fn a_faded_out_layer_draws_at_thumbnail_size() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 960, height: 540, next_id: 100, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), generator_values: vec![0.0, 1.0, 0.0], opacity: 0.0, ..Default::default() };
    layer.effects.push(comp.new_effect("invert").unwrap());
    comp.layers.push(layer);
    engine.render(&comp, 0.0, &ModInputs::default());
    let small = engine.layers[&1].generator_small.as_ref().map(|t| (t.width, t.height));
    assert_eq!(small, Some((THUMBNAIL_WIDTH, 135)), "drawn at the thumbnail's size");
    assert!(engine.layers[&1].generator.is_none(), "not at full size");
    assert_eq!(engine.chains.sizes(), vec![(THUMBNAIL_WIDTH, 135)], "its effects at that size too");
    let (_, _, px) = engine.read_layer_thumbnail(1).expect("thumbnail");
    assert!(px[0] > 240 && px[1] < 15 && px[2] > 240, "green inverted = magenta: {:?}", &px[..4]);
    // Faded up: full size now, on screen.
    comp.layers[0].opacity = 1.0;
    let px = middle(&mut engine, &comp);
    assert!(px[0] > 240 && px[1] < 15 && px[2] > 240, "magenta on screen: {px:?}");
    assert_eq!(engine.layers[&1].generator.as_ref().map(|t| (t.width, t.height)), Some((960, 540)));
    // Shown on its own somewhere (a preview window): full size even faded out.
    comp.layers[0].opacity = 0.0;
    engine.request_monitors(vec![(1, 64, 36)]);
    engine.layers.get_mut(&1).unwrap().generator = None;
    engine.render(&comp, 0.0, &ModInputs::default());
    assert!(engine.layers[&1].generator.is_some(), "a preview window shows it");
    // Trails keep full size.
    let trails = comp.new_effect("trails").unwrap();
    comp.layers[0].effects.push(trails);
    engine.layers.get_mut(&1).unwrap().generator = None;
    engine.render(&comp, 0.0, &ModInputs::default());
    assert!(engine.layers[&1].generator.is_some(), "trails: full size");
}

/// A picture much bigger than the canvas goes through its effects at the size it shows at, and looks the same.
#[test]
fn a_big_picture_runs_its_effects_at_canvas_size() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 16, next_id: 100, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Image { name: "big".into(), path: Some("big.png".into()) }, ..Default::default() };
    layer.effects.push(comp.new_effect("invert").unwrap());
    comp.layers.push(layer);
    // 128 x 64 of blue: four times the canvas.
    let rgba: Vec<u8> = [0u8, 0, 255, 255].repeat(128 * 64);
    engine.upload_rgba(1, 128, 64, &rgba);
    let px = middle(&mut engine, &comp);
    assert!(px[0] > 240 && px[1] > 240 && px[2] < 15, "blue inverted = yellow: {px:?}");
    assert_eq!(engine.chains.sizes(), vec![(32, 16)], "the chain ran at the canvas's size");
}

/// A chain drawn at the canvas's size keeps the clip's look: a blur of 8 is 8 of the clip's pixels either way (drawn
/// smaller, effects first measured in the smaller picture's pixels: a 4K clip's blur came out twice as soft).
#[test]
fn a_shrunk_chain_keeps_the_clips_look() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 64, height: 32, next_id: 100, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Image { name: "edge".into(), path: Some("edge.png".into()) }, ..Default::default() };
    layer.effects.push(comp.new_effect("blur").unwrap());
    comp.layers.push(layer);
    // 256 x 64 (four times the canvas): black on the left half, white on the right.
    let (w, h) = (256u32, 128u32);
    let rgba: Vec<u8> = (0..w * h).flat_map(|i| if i % w < w / 2 { [0u8, 0, 0, 255] } else { [255, 255, 255, 255] }).collect();
    engine.upload_rgba(1, w, h, &rgba);
    let soft = |engine: &mut Engine, comp: &Composition| -> usize {
        engine.render(comp, 0.0, &ModInputs::default());
        let (ow, oh, px) = engine.read_output().expect("output");
        let row = (oh / 2 * ow) as usize;
        (0..ow as usize).filter(|x| (20..235).contains(&px[(row + x) * 4])).count()
    };
    let shrunk = soft(&mut engine, &comp);
    assert_eq!(engine.chains.sizes(), vec![(64, 32)], "the chain ran at the canvas's size");
    // Nudged a hair, the layer runs its chain at the clip's own size (the old way).
    comp.layers[0].transform.x = 1e-6;
    let full = soft(&mut engine, &comp);
    assert!(full > 0, "the blur softens the edge");
    assert!(shrunk.abs_diff(full) <= 1, "same softness drawn small ({shrunk} px) as at full size ({full} px)");
}

/// An unseen layer's thumbnail is redrawn about ten times a second, nothing drawn for it in between; after two
/// seconds unseen its full-size picture is freed.
#[test]
fn an_unseen_layer_is_drawn_now_and_then() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 960, height: 540, next_id: 100, ..Default::default() };
    let mut layer = LayerState { id: 1, source: SourceSpec::Generator("plasma".into()), ..Default::default() };
    layer.effects.push(comp.new_effect("invert").unwrap());
    comp.layers.push(layer);
    engine.render(&comp, 0.0, &ModInputs::default());
    assert!(engine.layers[&1].generator.is_some());
    comp.layers[0].opacity = 0.0;
    let counts: Vec<usize> = (1..=12).map(|i| engine.render(&comp, i as f32 / 60.0, &ModInputs::default()).passes).collect();
    let most = *counts.iter().max().unwrap();
    assert_eq!(counts.iter().filter(|c| **c == most).count(), 2, "drawn on 2 frames of 12: {counts:?}");
    assert!(engine.layers[&1].generator.is_some(), "kept a while");
    engine.render(&comp, 5.0, &ModInputs::default());
    assert!(engine.layers[&1].generator.is_none(), "freed after two seconds unseen");
    // Back in sight: drawn at full size that frame.
    comp.layers[0].opacity = 1.0;
    engine.render(&comp, 5.1, &ModInputs::default());
    assert!(engine.layers[&1].generator.is_some());
}

/// Zero-copy video comes as a ring of decoder pictures: each one shown again reuses its view and the bind groups
/// that read it (a new view every frame made new groups every frame).
#[test]
fn zero_copy_frames_reuse_their_bind_groups() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 16, ..Default::default() };
    comp.layers.push(LayerState { id: 1, source: SourceSpec::Movie { name: "v".into(), path: Some("v.mov".into()) }, ..Default::default() });
    let plane = |engine: &Engine, w: u32, h: u32, format: wgpu::TextureFormat| {
        engine.device().create_texture(&wgpu::TextureDescriptor {
            label: Some("decoder plane"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    };
    // A ring of four decoder pictures, as the app hands them over (the same texture each time one comes round).
    let ring: Vec<_> = (0..4).map(|_| (plane(&engine, 32, 16, wgpu::TextureFormat::R8Unorm), plane(&engine, 16, 8, wgpu::TextureFormat::Rg8Unorm))).collect();
    let mut made = Vec::new();
    for f in 0..12 {
        let (l, c) = ring[f % 4].clone();
        engine.set_layer_nv12_textures(1, false, l, c, false);
        let before = engine.bind_cache.made;
        engine.render(&comp, f as f32 / 60.0, &ModInputs::default());
        made.push(engine.bind_cache.made - before);
    }
    assert!(made[4..].iter().all(|n| *n == 0), "round the ring again: no new bind groups ({made:?})");
}

/// One-off reads come back without waiting on the GPU: the whole program, and one pixel of it, the same as the
/// blocking read; a missing picture isn't queued.
#[test]
fn one_off_reads_come_back_later_and_match() {
    let Some(mut engine) = test_engine() else { return };
    let mut comp = Composition { width: 32, height: 16, ..Default::default() };
    let mut red = LayerState { id: 1, source: SourceSpec::Generator("solid".into()), ..Default::default() };
    red.generator_values = vec![1.0, 0.0, 0.0];
    comp.layers.push(red);
    engine.render(&comp, 0.0, &ModInputs::default());
    let (w, h, whole) = engine.read_output().expect("output");
    assert!(engine.request_read(ReadSource::Output, 7));
    assert!(engine.request_read(ReadSource::OutputPixel([0.9, 0.1]), 8));
    assert!(!engine.request_read(ReadSource::OutputOf(99), 9), "no such output");
    assert!(!engine.request_read(ReadSource::LayerThumbnail(99), 9), "no such layer");
    let mut got = Vec::new();
    for _ in 0..500 {
        got.extend(engine.take_reads());
        if got.len() == 2 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    got.sort_by_key(|f| f.tag);
    assert_eq!(got.iter().map(|f| (f.tag, f.width, f.height)).collect::<Vec<_>>(), vec![(7, w, h), (8, 1, 1)]);
    assert_eq!(got[0].rgba, whole);
    let (x, y) = ((0.9 * w as f32) as u32, (0.1 * h as f32) as u32);
    let i = ((y * w + x) * 4) as usize;
    assert_eq!(got[1].rgba, whole[i..i + 4].to_vec());
}

/// The generators and effects of extras.wgsl draw something: not one flat color, nothing left out, and generators move.
/// `PHOSPHOR_EXTRAS_SHEET=folder` also writes each as a PPM picture (every ready-made preset too) for looking at.
#[test]
fn the_extra_shaders_draw_something() {
    let Some(mut engine) = test_engine() else { return };
    let sheet = std::env::var("PHOSPHOR_EXTRAS_SHEET").ok();
    let (w, h) = if sheet.is_some() { (480, 270) } else { (160, 90) };
    let mods = ModInputs::default();
    let save = |name: &str, w: u32, h: u32, px: &[u8]| {
        if let Some(dir) = &sheet {
            let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
            out.extend(px.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]));
            std::fs::write(format!("{dir}/{}.ppm", name.replace([' ', '/'], "_")), out).unwrap();
        }
    };
    let spread = |px: &[u8]| {
        let l = |p: &[u8]| p[0].max(p[1]).max(p[2]) as i32;
        let (mut lo, mut hi) = (255, 0);
        for p in px.chunks_exact(4) {
            lo = lo.min(l(p));
            hi = hi.max(l(p));
        }
        hi - lo
    };
    let mut bad = Vec::new();
    for id in ["silk", "northern", "caustics", "beam_fan", "horizon", "lava", "hex_pulse", "kaleido_bloom", "sound_halo"] {
        let d = crate::shaders::generator(id).unwrap();
        let presets = std::iter::once(None).chain(crate::builtin_presets(d).into_iter().map(Some));
        for p in presets.take(if sheet.is_some() { 9 } else { 1 }) {
            let mut comp = Composition { width: w, height: h, ..Default::default() };
            let mut l = LayerState { id: 40, source: SourceSpec::Generator(id.into()), generator_values: d.defaults(), ..Default::default() };
            if let Some(p) = &p {
                p.apply(d, &mut l.generator_values, &mut l.generator_mods, |_| false);
            }
            comp.layers.push(l);
            engine.render(&comp, 2.0, &mods);
            let (_, _, a) = engine.read_output().unwrap();
            engine.render(&comp, 3.1, &mods);
            let (_, _, b) = engine.read_output().unwrap();
            save(&format!("gen_{id}_{}", p.map_or("default".into(), |p| p.name)), w, h, &b);
            if spread(&b) < 60 {
                bad.push(format!("{id}: flat ({})", spread(&b)));
            }
            if id != "sound_halo" && a == b {
                bad.push(format!("{id}: stands still"));
            }
        }
    }
    for id in ["melt", "prism", "contours", "hologram", "glass_tiles", "heat_haze", "oil_paint", "woven"] {
        let d = crate::shaders::effect(id).unwrap();
        for p in std::iter::once(None).chain(crate::builtin_presets(d).into_iter().map(Some)) {
            let mut comp = Composition { width: w, height: h, ..Default::default() };
            let base = crate::shaders::generator("voronoi").unwrap();
            let mut l = LayerState { id: 41, source: SourceSpec::Generator("voronoi".into()), generator_values: base.defaults(), ..Default::default() };
            comp.layers.push(l.clone());
            engine.render(&comp, 2.0, &mods);
            let (_, _, plain) = engine.read_output().unwrap();
            let mut fx = comp.new_effect(id).unwrap();
            if let Some(p) = &p {
                p.apply(d, &mut fx.values, &mut fx.mods, |_| false);
            }
            l.effects.push(fx);
            comp.layers[0] = l;
            engine.render(&comp, 2.0, &mods);
            let (_, _, px) = engine.read_output().unwrap();
            let name = p.map_or("default".to_string(), |p| p.name);
            save(&format!("fx_{id}_{name}"), w, h, &px);
            if spread(&px) < 60 || px == plain {
                bad.push(format!("{id} {name}: flat or changes nothing"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

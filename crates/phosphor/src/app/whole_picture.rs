//! A picture put on a slice shows whole, with its own proportions, by itself (report #310: a tall picture on a 16:9
//! canvas came cut at the top and bottom, and showing all of it took three settings in three places). The picture's
//! size is only known once it has opened, so the slice waits here for a moment.

use eframe::egui;
use phosphor_engine::{FitMode, LayerState};

use super::State;

/// A panel asking for it (`ask`), taken by the app each frame.
const ASKED: &str = "phosphor_whole_picture";
/// How long a slice waits for its picture's size before it's left as it is.
const WAIT_SECS: f64 = 20.0;

/// A slice was just given a picture: show all of it once its size is known.
pub(crate) fn ask(ctx: &egui::Context, slice: u64) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<u64>>(egui::Id::new(ASKED)).push(slice));
}

/// What a slice does with its layer: the fit the layer gets (None = left alone) and whether the input region is the
/// picture's own part of the canvas (else the whole canvas). A layer made for the slice is fitted whole; a layer
/// that's also in the mix keeps its fit and place (changing them would change the show).
pub(crate) fn plan(layer: &LayerState) -> (Option<FitMode>, bool) {
    if !layer.transform.is_identity() {
        return (None, false);
    }
    match (layer.in_mix, layer.fit) {
        (_, FitMode::Fit) => (None, true),
        (false, _) => (Some(FitMode::Fit), true),
        (true, _) => (None, false),
    }
}

impl State {
    pub(crate) fn whole_picture_soon(&mut self, slice: u64, now: f64) {
        self.whole_pending.retain(|(s, _)| *s != slice);
        self.whole_pending.push((slice, now));
    }

    /// Slices waiting for their picture's size: shown whole as soon as it's known.
    pub(crate) fn run_whole_pictures(&mut self, ctx: &egui::Context, now: f64) {
        for slice in ctx.data_mut(|d| d.remove_temp::<Vec<u64>>(egui::Id::new(ASKED))).unwrap_or_default() {
            self.whole_picture_soon(slice, now);
        }
        if self.whole_pending.is_empty() {
            return;
        }
        let canvas = (self.comp.width, self.comp.height);
        let pending = std::mem::take(&mut self.whole_pending);
        for (slice, since) in pending {
            let Some(lid) = self.comp.slice(slice).and_then(|s| s.layer) else { continue };
            // (A group, a comp or another output: canvas-shaped already.)
            let Some(layer) = self.comp.layers.iter_mut().find(|l| l.id == lid) else { continue };
            let Some(picture) = self.picture_sizes.get(&lid).copied() else {
                if now - since < WAIT_SECS {
                    self.whole_pending.push((slice, since));
                }
                continue;
            };
            let (fit, own_region) = plan(layer);
            if let Some(fit) = fit {
                layer.fit = fit;
            }
            let region = if own_region { phosphor_engine::mapping::whole_picture_region(picture, canvas) } else { [0.0, 0.0, 1.0, 1.0] };
            let Some(output) = self.comp.outputs.iter().find(|o| o.mapping.surfaces.iter().any(|s| s.id == slice)).map(|o| o.size(canvas)) else { continue };
            if let Some(s) = self.comp.slice_mut(slice) {
                let reshape = s.is_plain_rectangle();
                s.show_region(region, canvas, output, reshape);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slices_own_layer_is_fitted_whole_and_a_mix_layer_is_left_alone() {
        let own = LayerState { in_mix: false, fit: FitMode::Fill, ..Default::default() };
        assert_eq!(plan(&own), (Some(FitMode::Fit), true));
        let mix = LayerState { in_mix: true, fit: FitMode::Fill, ..Default::default() };
        assert_eq!(plan(&mix), (None, false), "the show's own layer keeps its fit: the slice takes the canvas");
        let fitted = LayerState { in_mix: true, fit: FitMode::Fit, ..Default::default() };
        assert_eq!(plan(&fitted), (None, true));
        let mut moved = own.clone();
        moved.transform.scale = 0.5;
        assert_eq!(plan(&moved), (None, false), "a moved picture isn't where the fit says");
    }
}

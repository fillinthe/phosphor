//! A tool window that lives inside the main window until you pop it out: then it's its own OS window
//! (same as detached panels), with "Dock back" to bring it home. Report a Bug and Update use it.

use eframe::egui;
use egui_phosphor::regular as icon;

/// Draws `body` in a floating egui window, or in a native viewport while `detached` is set.
/// `open` goes false when the user closes it either way.
pub(crate) fn tool_window(ctx: &egui::Context, title: &str, open: &mut bool, detached: &mut bool, width: f32, body: impl FnOnce(&mut egui::Ui)) {
    tool_window_placed(ctx, title, open, detached, width, false, body);
}

/// `tool_window`; `centred` = it's in the middle of the app every time it opens, wherever it was left, and stays there
/// (also when the app's window changes size under it: restored, maximized or sent full screen just after the update
/// window came up, it was left over at the left; owner 2026-12-03) until it's dragged or resized by hand.
pub(crate) fn tool_window_placed(ctx: &egui::Context, title: &str, open: &mut bool, detached: &mut bool, width: f32, centred: bool, body: impl FnOnce(&mut egui::Ui)) {
    // Moved by hand since it opened.
    let moved_id = egui::Id::new(("tool_window_moved", title));
    if !*open {
        ctx.data_mut(|d| d.remove::<bool>(moved_id));
        return;
    }
    let middle = centred && !ctx.data(|d| d.get_temp::<bool>(moved_id).unwrap_or(false));
    let mut body = Some(body);
    if *detached {
        let id = egui::ViewportId::from_hash_of(("phosphor_tool", title));
        let builder = egui::ViewportBuilder::default().with_title(format!("Phosphor · {title}")).with_inner_size([width + 24.0, 420.0]);
        let mut dock_back = false;
        let mut close = false;
        ctx.show_viewport_immediate(id, builder, |ctx, _class| {
            if ctx.input(|i| i.viewport().close_requested()) {
                close = true;
            }
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(title).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::ui::small_command(ui, format!("{} Dock back", icon::ARROW_SQUARE_IN)).clicked() {
                            dock_back = true;
                        }
                    });
                });
                ui.separator();
                if let Some(body) = body.take() {
                    crate::ui::column_scroll(ui).show(ui, body);
                }
            });
        });
        if close {
            *open = false;
            *detached = false;
        }
        if dock_back {
            *detached = false;
        }
        return;
    }
    let mut still_open = true;
    let mut window = crate::ui::dialog(ctx, title).open(&mut still_open).collapsible(false).resizable(true).default_width(width);
    if middle {
        window = window.current_pos(ctx.content_rect().center());
    }
    let shown = window.show(ctx, |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            if crate::ui::small_command(ui, icon::ARROW_SQUARE_OUT).on_hover_text("Open in its own window (drag it to another screen)").clicked() {
                *detached = true;
            }
        });
        if let Some(body) = body.take() {
            body(ui);
        }
    });
    if middle && let Some(w) = shown {
        // (From the press on: a drag moves it by the pointer's steps, so the first ones mustn't be lost.)
        let by_hand = ctx.input(|i| i.pointer.any_down() && i.pointer.press_origin().is_some_and(|p| w.response.rect.expand(6.0).contains(p)));
        if by_hand {
            ctx.data_mut(|d| d.insert_temp(moved_id, true));
        }
    }
    *open = still_open;
}

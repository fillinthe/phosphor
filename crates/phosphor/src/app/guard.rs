//! Show-ending actions ask first. Quitting or closing the output windows while they're showing, and replacing a
//! project that has unsaved edits or is on the outputs (New Project, a template, a project file opened by File ›
//! Open, Open Recent, the Projects window or the Finder, a project from the account), each
//! wait for an "are you sure?" (`ui::ask_confirm_always`): one slip of the hand at a show must never black out the
//! room or lose the night's work. Undo can't bring a replaced project back (`History::start_over`), so the question
//! is the only safety there is. Nothing is asked when nothing would be lost.

use super::*;

/// An action waiting for its answer.
pub(crate) enum Guarded {
    Quit,
    /// Close every output window.
    OutputsOff,
    NewProject,
    /// `phosphor_engine::TEMPLATES[i]`.
    Template(usize),
    /// A project opened from the account: (id, name, the project).
    FromAccount(String, String, Box<Composition>),
    /// A project file (File › Open, Open Recent, the Projects window, the Finder); `true` = from the Projects
    /// window, which comes back when the file couldn't be opened (so another can be picked).
    OpenFile(String, bool),
}

/// A bench (`PHOSPHOR_BENCH_ASK=1`) asks as the app does, so `--keys` can show the questions; otherwise a bench does
/// everything at once (nobody is there to answer).
fn bench_asks() -> bool {
    std::env::var_os("PHOSPHOR_BENCH_ASK").is_some()
}

/// The pop-up's id (one question at a time).
const ASK: &str = "show_guard";
/// Temp data while "Save changes before quitting?" is asked: how many outputs are showing.
const SAVE_ASK: &str = "save_before_quit";

/// What a question says: (title, body, the button that goes ahead). `showing` = outputs open, `edited` = unsaved edits.
fn question(g: &Guarded, showing: usize, edited: bool) -> (String, String, &'static str) {
    let replaced = |title: String, yes| {
        let mut body = Vec::new();
        if edited {
            body.push("The project open now has changes that aren't saved, and Undo can't bring it back.".to_string());
        }
        if showing > 0 {
            body.push(crate::ui::plural(showing, "Its output is showing: it changes at once.", "Its {0} outputs are showing: they change at once."));
        }
        (title, body.join(" "), yes)
    };
    match g {
        Guarded::Quit => (
            "Quit while the outputs are showing?".into(),
            crate::ui::plural(showing, "1 output is on screen: quitting turns it off and its screen goes dark.", "{0} outputs are on screen: quitting turns them off and their screens go dark."),
            "Quit",
        ),
        Guarded::OutputsOff => (
            "Close the output windows?".into(),
            format!("Every screen they fill goes dark. Blackout ({}) fades the show to black instead and keeps the windows where they are.", crate::menu::shortcut_of(crate::menu::Action::Blackout)),
            "Close outputs",
        ),
        Guarded::NewProject => replaced("Start a new project?".into(), "New project"),
        Guarded::Template(k) => replaced(format!("New project from \"{}\"?", phosphor_engine::TEMPLATES.get(*k).map_or("", |t| t.0)), "New project"),
        Guarded::FromAccount(_, name, _) => replaced(format!("Open \"{name}\" from your account?"), "Open"),
        Guarded::OpenFile(path, _) => replaced(format!("Open \"{}\"?", std::path::Path::new(path).file_stem().map_or(path.as_str().into(), |n| n.to_string_lossy())), "Open"),
    }
}

/// Does `g` need asking? (Outputs open, edits not saved.)
fn needs_asking(g: &Guarded, showing: usize, edited: bool) -> bool {
    match g {
        Guarded::Quit => showing > 0 || edited,
        Guarded::OutputsOff => showing > 0,
        Guarded::NewProject | Guarded::Template(_) | Guarded::FromAccount(..) | Guarded::OpenFile(..) => showing > 0 || edited,
    }
}

impl PhosphorApp {
    /// Does `g` now, or asks first when it would end the show or lose edits (it's done once the answer is yes).
    pub(crate) fn guard(&mut self, ctx: &egui::Context, g: Guarded) {
        let showing = self.state.output.lock().map_or(0, |m| m.values().filter(|o| o.open).count());
        let edited = self.state.edited();
        if (self.bench_session && !bench_asks()) || !needs_asking(&g, showing, edited) {
            self.perform(ctx, g);
            return;
        }
        // Quitting with changes not saved: Save / Quit without saving / Cancel (owner, 2026-12-05).
        if matches!(g, Guarded::Quit) && edited {
            log::info!(target: "phosphor::action", "asking first: save changes before quitting?");
            if self.bench.is_some() {
                println!("ASK Save changes before quitting?");
            }
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(SAVE_ASK), showing));
            return;
        }
        let (title, body, yes) = question(&g, showing, edited);
        log::info!(target: "phosphor::action", "asking first: {title}");
        if self.bench.is_some() {
            println!("ASK {title} | {body}");
        }
        crate::ui::ask_confirm_always(ctx, ASK, &title, &body, yes);
        self.guarded = Some(g);
    }

    /// Each frame: the answer to a question `guard` asked (yes = it's done now; no = it's dropped).
    pub(crate) fn guard_answers(&mut self, ctx: &egui::Context) {
        self.save_before_quit(ctx);
        self.unsaved_from_last_time(ctx);
        if self.guarded.is_none() {
            return;
        }
        if crate::ui::confirmed(ctx, ASK) {
            if let Some(g) = self.guarded.take() {
                self.perform(ctx, g);
            }
        } else if !crate::ui::asking(ctx, ASK) {
            self.guarded = None;
        }
    }

    /// The main window asked to close (⌘Q, the red button, the Dock): while outputs are showing it waits for a yes.
    pub(crate) fn guard_close(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) || self.quit_confirmed || (self.bench_session && !bench_asks()) || !(self.state.output_open() || self.state.edited()) {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        // (Quitting is the question now, whatever was being asked before.)
        if !matches!(self.guarded, Some(Guarded::Quit)) {
            self.guard(ctx, Guarded::Quit);
        }
    }

    /// "Save changes before quitting?" while it's asked: Save (and quit), Quit without saving, Cancel. A project with
    /// no file yet: Save… asks where (quit again afterwards).
    fn save_before_quit(&mut self, ctx: &egui::Context) {
        let Some(showing) = ctx.data(|d| d.get_temp::<usize>(egui::Id::new(SAVE_ASK))) else { return };
        let name = self.state.project_path.as_deref().and_then(|p| std::path::Path::new(p).file_stem()).map(|n| n.to_string_lossy().into_owned());
        let (mut save, mut discard, mut cancel) = (false, false, false);
        let modal = egui::Modal::new(egui::Id::new("phosphor_save_before_quit")).show(ctx, |ui| {
            ui.set_width(380.0);
            crate::ui::heading(ui, "Save changes before quitting?");
            let mut body = match &name {
                Some(n) => format!("\"{n}\" has changes that aren't saved."),
                None => "This project has never been saved.".to_string(),
            };
            if showing > 0 {
                body.push_str(&crate::ui::plural(showing, " Its output is on screen and goes dark.", " Its {0} outputs are on screen and go dark."));
            }
            ui.label(body);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                save = crate::ui::action_button(ui, crate::ui::Act::Go, if name.is_some() { "Save and quit" } else { "Save…" }).clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.command);
                discard = crate::ui::danger_button(ui, "Quit without saving").clicked();
                cancel = crate::ui::command(ui, "Cancel").clicked();
            });
        });
        if !(save || discard || cancel || modal.should_close()) {
            ctx.request_repaint();
            return;
        }
        ctx.data_mut(|d| d.remove::<usize>(egui::Id::new(SAVE_ASK)));
        if save {
            if name.is_some() {
                // (The save thread finishes before the process ends: `on_exit` waits for it.)
                self.state.save_project();
                self.quit_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.state.save_project_as();
            }
        } else if discard {
            self.discard_on_quit = true;
            self.quit_confirmed = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// At launch, when the last run ended with changes not saved to its file: keep them, or open the saved file.
    fn unsaved_from_last_time(&mut self, ctx: &egui::Context) {
        let Some(path) = self.unsaved_at_start.clone() else { return };
        let name = std::path::Path::new(&path).file_stem().map_or(path.clone(), |n| n.to_string_lossy().into_owned());
        let (mut keep, mut saved) = (false, false);
        egui::Modal::new(egui::Id::new("phosphor_unsaved_last_time")).show(ctx, |ui| {
            ui.set_width(400.0);
            crate::ui::heading(ui, "Changes from last time weren't saved");
            ui.label(format!("Phosphor closed with changes to \"{name}\" that aren't in its file. Go on with them, or open the file as it was saved?"));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                keep = crate::ui::action_button(ui, crate::ui::Act::Go, "Keep the changes").clicked();
                saved = crate::ui::command(ui, "Open the saved file").clicked();
            });
        });
        if keep {
            self.state.mark_unsaved();
            self.unsaved_at_start = None;
        } else if saved {
            self.state.open_project_file(&path);
            self.unsaved_at_start = None;
        }
    }

    fn perform(&mut self, ctx: &egui::Context, g: Guarded) {
        let st = &mut self.state;
        match g {
            Guarded::Quit => {
                self.quit_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Guarded::OutputsOff => {
                if st.output_open() {
                    st.toggle_output();
                }
            }
            Guarded::NewProject => {
                st.load_composition(Composition::starter());
                st.project_path = None;
                st.cloud_project = None;
                st.notice = Some("New project".into());
            }
            Guarded::Template(k) => {
                let Some((name, _, make)) = phosphor_engine::TEMPLATES.get(k).copied() else { return };
                st.load_composition(make());
                st.project_path = None;
                st.cloud_project = None;
                st.notice = Some(format!("New project from \"{name}\""));
            }
            Guarded::FromAccount(id, name, comp) => {
                st.load_composition(*comp);
                st.project_path = None;
                st.account_ui.name = name.clone();
                st.notice = Some(format!("Opened {name} from your account"));
                st.cloud_project = Some((id, name));
            }
            Guarded::OpenFile(path, from_projects) => {
                if !st.open_project_file(&path) && from_projects {
                    st.projects.open = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asked only when something would be lost: an output showing, or edits not saved.
    #[test]
    fn asks_only_when_the_show_or_edits_are_at_stake() {
        assert!(!needs_asking(&Guarded::OutputsOff, 0, true), "nothing showing: nothing goes dark");
        assert!(needs_asking(&Guarded::OutputsOff, 1, false));
        assert!(needs_asking(&Guarded::Quit, 1, false));
        assert!(needs_asking(&Guarded::Quit, 0, true), "quitting with unsaved changes asks to save (owner, 2026-12-05)");
        assert!(!needs_asking(&Guarded::Quit, 0, false));
        for g in [Guarded::NewProject, Guarded::Template(0), Guarded::OpenFile("/shows/Club.phosphor".into(), false)] {
            assert!(!needs_asking(&g, 0, false), "a saved project with no output open is replaced at once");
            assert!(needs_asking(&g, 0, true), "unsaved edits");
            assert!(needs_asking(&g, 2, false), "on the outputs");
        }
    }

    /// The words never promise an Undo that doesn't exist, and say what's at stake.
    #[test]
    fn questions_say_what_is_lost() {
        let (_, body, yes) = question(&Guarded::NewProject, 0, true);
        assert!(body.contains("aren't saved") && body.contains("can't bring it back"), "{body}");
        assert_eq!(yes, "New project");
        let (_, body, _) = question(&Guarded::Template(0), 2, false);
        assert!(body.contains("2 outputs") && !body.contains("saved"), "{body}");
        let (title, body, yes) = question(&Guarded::OpenFile("/shows/Club night.phosphor".into(), true), 0, true);
        assert_eq!(title, "Open \"Club night\"?");
        assert!(body.contains("aren't saved"), "{body}");
        assert_eq!(yes, "Open");
        let (title, body, _) = question(&Guarded::Quit, 1, false);
        assert!(title.starts_with("Quit") && body.contains("1 output"), "{body}");
    }
}

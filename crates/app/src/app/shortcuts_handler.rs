use super::*;

impl App {
    /// Global keyboard shortcuts when no popup or menu is open.
    /// Returns any command selected by keyboard shortcut.
    pub(super) fn handle_shortcuts(
        &mut self,
        ctx: &egui::Context,
        unfocused: bool,
    ) -> Option<(Cmd, Option<u64>)> {
        // Ctrl+F finds, F3 finds the next match (Downloads menu); Ctrl+N or Ctrl+V adds a download.
        // The full list: Help → Keyboard shortcuts (`shortcuts.rs`).
        let (find, next, add) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::F),
                i.consume_key(egui::Modifiers::NONE, egui::Key::F3),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)
                    || (unfocused && i.consume_key(egui::Modifiers::COMMAND, egui::Key::V)),
            )
        });
        // Ctrl+M as IDM; F2 as renaming in Explorer.
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::COMMAND, egui::Key::M)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::F2)
        }) {
            return Some((Cmd::MoveRename, None));
        }
        if find {
            return Some((Cmd::Find, None));
        } else if next {
            return Some((Cmd::FindNext, None));
        } else if add {
            return Some((Cmd::AddUrl, None));
        }

        // Delete removes the selected downloads, Shift+Delete with their files (both ask first);
        // not while a text box (Find, a filter) has the keys.
        if unfocused {
            // On Windows egui reports Shift+Delete as Cut (Ctrl+X is Cut too, without Shift).
            let (del, shift_del) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Delete) && !i.modifiers.shift,
                    // Windows reports it as Cut; macOS and Linux as the key.
                    i.modifiers.shift
                        && !i.modifiers.command
                        && (i.events.iter().any(|e| matches!(e, egui::Event::Cut))
                            || i.key_pressed(egui::Key::Delete)),
                )
            });
            if shift_del {
                return Some((Cmd::RemoveWithFiles, None));
            } else if del {
                return Some((Cmd::Remove, None));
            }
        }

        None
    }
}

use egui::{Align2, Color32, Context, RichText, Window};

use crate::i18n::{self, Language};
use crate::model::ColorRef;

/// Pending lifecycle action waiting on the "Circuito modificado" Yes/No/Cancel prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAction {
    Nuevo,
    Recuperar,
    Salir,
}

/// Modal dialog state matching `CLONE_SPEC.md` §2.1, §2.3, §9.
#[derive(Debug, Clone)]
pub enum ActiveDialog {
    /// Startup / `Ayuda -> Contacto..` (`DIALOGOAYUDA`)
    About,
    /// `MB_OK` alert with icon category (Error, Warning, Info)
    Message {
        title: String,
        body: String,
        kind: MsgKind,
        /// Optional follow-up alert (preserves double-dialog quirk #20 -> #3/#5/#7/#10/#14)
        follow_up: Option<Box<(String, String, MsgKind)>>,
    },
    /// `MB_YESNOCANCEL | MB_ICONQUESTION`: `"Circuito modificado"` / `"¿Guardar los cambios del circuito?"`
    ConfirmSave { pending: PendingAction },
    /// Wire color picker (`ChooseColorA` equivalent with 16 custom grayscale swatches)
    ColorPicker {
        selected_rgb: [u8; 3],
        selected_custom_slot: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsgKind {
    Error,
    Warning,
    Info,
}

/// Result emitted by modal dialogs back to the app controller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogOutcome {
    None,
    CloseDialog,
    ConfirmYes(PendingAction),
    ConfirmNo(PendingAction),
    ConfirmCancel,
    ColorChosen(ColorRef),
}

/// Default 16-entry grayscale custom palette from `.data` `0x469000`.
pub fn default_custom_colors() -> [ColorRef; 16] {
    let vals: [u32; 16] = [
        0x010101, 0x101010, 0x202020, 0x303030, 0x404040, 0x505050, 0x606060, 0x707070, 0x808080,
        0x909090, 0xA0A0A0, 0xB0B0B0, 0xC0C0C0, 0xD0D0D0, 0xE0E0E0, 0xF0F0F0,
    ];
    let mut out = [ColorRef(0); 16];
    for (i, &v) in vals.iter().enumerate() {
        out[i] = ColorRef(v);
    }
    out
}

/// Standard 48 basic colors for the color picker dialog.
const BASIC_PALETTE: [(u8, u8, u8); 24] = [
    (0, 0, 0),
    (128, 0, 0),
    (0, 128, 0),
    (128, 128, 0),
    (0, 0, 128),
    (128, 0, 128),
    (0, 128, 128),
    (192, 192, 192),
    (128, 128, 128),
    (255, 0, 0),
    (0, 255, 0),
    (255, 255, 0),
    (0, 0, 255),
    (255, 0, 255),
    (0, 255, 255),
    (255, 255, 255),
    (255, 128, 0),
    (128, 64, 0),
    (0, 128, 255),
    (255, 128, 192),
    (128, 255, 0),
    (64, 0, 128),
    (0, 64, 64),
    (255, 192, 0),
];

/// Render the active modal dialog (if any) and return any user action.
pub fn show_dialog(
    ctx: &Context,
    dialog: &mut Option<ActiveDialog>,
    custom_colors: &mut [ColorRef; 16],
    lang: Language,
) -> DialogOutcome {
    let Some(active) = dialog.as_mut() else {
        return DialogOutcome::None;
    };
    let s = i18n::tr(lang);

    // Modal backdrop dimmer
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_backdrop"))
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .interactable(true)
        .show(ctx, |ui| {
            ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_black_alpha(90));
        });

    let mut outcome = DialogOutcome::None;

    match active {
        ActiveDialog::About => {
            let mut open = true;
            Window::new(s.title_info)
                .id(egui::Id::new("dialog_about"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .fixed_size([360.0, 250.0])
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(6.0);
                        ui.label(RichText::new(s.about_line1).strong());
                        ui.label(RichText::new(s.about_line2).strong());
                        ui.label(s.about_line3);
                        ui.add_space(6.0);
                        ui.label(s.about_orig_spec);
                        ui.label("© Arturo Javier Miguel de Priego Paz Soldán");
                        ui.label("www.tourdigital.net");
                        ui.label("arturo@tourdigital.net");
                        ui.label("amiguel@pucp.edu.pe");
                        ui.add_space(8.0);
                        ui.label(RichText::new(s.about_motto).italics());
                        ui.add_space(12.0);
                        if ui.button(s.about_button).clicked() {
                            outcome = DialogOutcome::CloseDialog;
                        }
                    });
                });
            if !open {
                outcome = DialogOutcome::CloseDialog;
            }
        }
        ActiveDialog::Message {
            title, body, kind, ..
        } => {
            let mut open = true;
            let icon = match kind {
                MsgKind::Error => ("✖", Color32::from_rgb(200, 35, 35)),
                MsgKind::Warning => ("⚠", Color32::from_rgb(215, 145, 0)),
                MsgKind::Info => ("ℹ", Color32::from_rgb(35, 110, 200)),
            };
            Window::new(title.clone())
                .id(egui::Id::new("dialog_message"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(icon.0).size(26.0).color(icon.1));
                        ui.add_space(8.0);
                        ui.label(body.as_str());
                    });
                    ui.add_space(12.0);
                    ui.vertical_centered(|ui| {
                        if ui.button(s.btn_ok).clicked() {
                            outcome = DialogOutcome::CloseDialog;
                        }
                    });
                });
            if !open {
                outcome = DialogOutcome::CloseDialog;
            }
        }
        ActiveDialog::ConfirmSave { pending } => {
            let pending_copy = *pending;
            let mut open = true;
            Window::new(s.confirm_modified_title)
                .id(egui::Id::new("dialog_confirm_save"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("?")
                                .size(26.0)
                                .strong()
                                .color(Color32::from_rgb(35, 110, 200)),
                        );
                        ui.add_space(8.0);
                        ui.label(s.confirm_save_body);
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button(s.btn_yes).clicked() {
                            outcome = DialogOutcome::ConfirmYes(pending_copy);
                        }
                        if ui.button(s.btn_no).clicked() {
                            outcome = DialogOutcome::ConfirmNo(pending_copy);
                        }
                        if ui.button(s.btn_cancel).clicked() {
                            outcome = DialogOutcome::ConfirmCancel;
                        }
                    });
                });
            if !open {
                outcome = DialogOutcome::ConfirmCancel;
            }
        }
        ActiveDialog::ColorPicker {
            selected_rgb,
            selected_custom_slot,
        } => {
            let mut open = true;
            Window::new(s.color_title)
                .id(egui::Id::new("dialog_color_picker"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    ui.label(s.color_basic);
                    egui::Grid::new("basic_colors_grid")
                        .spacing([4.0, 4.0])
                        .show(ui, |ui| {
                            for (idx, &(r, g, b)) in BASIC_PALETTE.iter().enumerate() {
                                let c = Color32::from_rgb(r, g, b);
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(22.0, 18.0),
                                    egui::Sense::click(),
                                );
                                ui.painter().rect_filled(rect, 2.0, c);
                                let stroke_col = if *selected_rgb == [r, g, b] {
                                    Color32::WHITE
                                } else {
                                    Color32::DARK_GRAY
                                };
                                ui.painter().rect_stroke(
                                    rect,
                                    2.0,
                                    egui::Stroke::new(1.5_f32, stroke_col),
                                );
                                if resp.clicked() {
                                    *selected_rgb = [r, g, b];
                                }
                                if (idx + 1) % 8 == 0 {
                                    ui.end_row();
                                }
                            }
                        });

                    ui.add_space(8.0);
                    ui.label(s.color_custom);
                    egui::Grid::new("custom_colors_grid")
                        .spacing([4.0, 4.0])
                        .show(ui, |ui| {
                            for (idx, color) in custom_colors.iter().enumerate() {
                                let c = color.to_color32();
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(22.0, 18.0),
                                    egui::Sense::click(),
                                );
                                ui.painter().rect_filled(rect, 2.0, c);
                                let stroke_col = if *selected_custom_slot == idx {
                                    Color32::YELLOW
                                } else {
                                    Color32::DARK_GRAY
                                };
                                ui.painter().rect_stroke(
                                    rect,
                                    2.0,
                                    egui::Stroke::new(1.5_f32, stroke_col),
                                );
                                if resp.clicked() {
                                    *selected_custom_slot = idx;
                                    let (r, g, b) = color.to_rgb();
                                    *selected_rgb = [r, g, b];
                                }
                                if (idx + 1) % 8 == 0 {
                                    ui.end_row();
                                }
                            }
                        });

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(s.color_selector);
                        let mut c32 =
                            Color32::from_rgb(selected_rgb[0], selected_rgb[1], selected_rgb[2]);
                        if ui.color_edit_button_srgba(&mut c32).changed() {
                            *selected_rgb = [c32.r(), c32.g(), c32.b()];
                        }
                        if ui.button(s.color_add_custom).clicked() {
                            custom_colors[*selected_custom_slot] = ColorRef::from_rgb(
                                selected_rgb[0],
                                selected_rgb[1],
                                selected_rgb[2],
                            );
                        }
                    });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button(s.btn_ok).clicked() {
                            outcome = DialogOutcome::ColorChosen(ColorRef::from_rgb(
                                selected_rgb[0],
                                selected_rgb[1],
                                selected_rgb[2],
                            ));
                        }
                        if ui.button(s.btn_cancel).clicked() {
                            outcome = DialogOutcome::CloseDialog;
                        }
                    });
                });
            if !open {
                outcome = DialogOutcome::CloseDialog;
            }
        }
    }

    // Handle chaining follow-up dialogs when dismissing Message
    if outcome == DialogOutcome::CloseDialog {
        if let Some(ActiveDialog::Message {
            follow_up: Some(next),
            ..
        }) = dialog.take()
        {
            let (t, b, k) = *next;
            *dialog = Some(ActiveDialog::Message {
                title: t,
                body: b,
                kind: k,
                follow_up: None,
            });
            return DialogOutcome::None;
        }
        *dialog = None;
    }

    outcome
}

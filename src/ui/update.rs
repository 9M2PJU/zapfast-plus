use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, vec2,
};

use crate::app::App;
use crate::model::Action;
use crate::theme::{self, Icon};
use crate::updates::DownloadState;

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.show_update {
        return;
    }
    let Some(release) = app.update.clone() else {
        app.actions.push(Action::CloseUpdate);
        return;
    };
    let palette = app.palette;
    let screen = ctx.content_rect();
    let mut close = false;

    let native_supported = matches!(app.update_support, Some(Ok(_)));
    let distro_supported = app.update_distro_plan.is_some();
    let can_auto_install = native_supported || distro_supported;
    let platform = crate::updates::platform_label(
        app.update_support.as_ref().and_then(|r| r.as_ref().ok()),
        app.update_distro_plan.as_ref(),
    );

    // Fullscreen blurred backdrop covering the entire window behind the modal.
    egui::Area::new(egui::Id::new("zapfast-update-backdrop"))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().add(super::glass::backdrop(rect));
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 165));
            // Allow clicking outside the modal only while idle/failed.
            if response.clicked()
                && !matches!(
                    app.update_download,
                    DownloadState::Downloading { .. } | DownloadState::Installing
                )
            {
                close = true;
            }
        });

    let frame = Frame::new()
        .fill(palette.overlay)
        .stroke(Stroke::new(1.2, palette.accent))
        .corner_radius(CornerRadius::same(theme::RADIUS + 6))
        .inner_margin(Margin::same(24))
        .shadow(palette.modal_shadow());

    egui::Window::new("New update available")
        .id(egui::Id::new("zapfast-update"))
        .order(egui::Order::Foreground)
        .title_bar(false)
        .resizable(false)
        .auto_sized()
        .frame(frame)
        .default_width(440.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_width(440.0_f32.min((screen.width() - 56.0).max(260.0)));
            ui.horizontal(|ui| {
                let (badge_rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                ui.painter().rect_filled(
                    badge_rect,
                    CornerRadius::same(10),
                    palette.accent.gamma_multiply(0.18),
                );
                ui.painter().rect_stroke(
                    badge_rect,
                    CornerRadius::same(10),
                    Stroke::new(1.0, palette.accent.gamma_multiply(0.6)),
                    egui::StrokeKind::Inside,
                );
                theme::paint_icon(ui, Icon::Download, badge_rect, 18.0, palette.accent);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    theme::text(
                        ui,
                        "New update available",
                        theme::bold(19.0),
                        palette.text,
                    );
                    theme::text(
                        ui,
                        format!("ZapFast Plus v{} -> v{}", env!("CARGO_PKG_VERSION"), release.version),
                        theme::medium(13.0),
                        palette.accent,
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let busy = matches!(
                        app.update_download,
                        DownloadState::Downloading { .. } | DownloadState::Installing
                    );
                    if !busy
                        && theme::icon_button(
                            ui,
                            Icon::X,
                            18.0,
                            palette.secondary,
                            palette.text,
                            "Close update",
                        )
                        .clicked()
                    {
                        close = true;
                    }
                });
            });

            ui.add_space(12.0);
            Frame::new()
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.outline))
                .corner_radius(CornerRadius::same(theme::RADIUS))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    theme::text(
                        ui,
                        format!("Detected system: {platform}"),
                        theme::medium(12.5),
                        palette.text,
                    );
                    ui.add_space(3.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Your login, chats, stickers and settings will be kept automatically after the update.",
                            )
                            .font(theme::regular(12.5))
                            .color(palette.secondary),
                        )
                        .wrap(),
                    );
                });

            ui.add_space(16.0);
            let mut primary_action: Option<(String, Action)> = None;
            let mut release_link = "View release notes".to_owned();

            let distro_ready = app.update_distro_prepared.is_some();
            match &app.update_download {
                DownloadState::Downloading { received, total } => {
                    let checking = *total > 0 && received == total;
                    theme::text(
                        ui,
                        if checking {
                            "Verifying SHA-256 integrity..."
                        } else {
                            "Downloading update automatically..."
                        },
                        theme::medium(14.0),
                        palette.text,
                    );
                    ui.add_space(8.0);
                    if *total > 0 {
                        ui.add(
                            egui::ProgressBar::new((*received as f32 / *total as f32).clamp(0.0, 1.0))
                                .fill(palette.accent)
                                .desired_height(7.0),
                        );
                        ui.add_space(6.0);
                        theme::text(
                            ui,
                            format!(
                                "{:.1} of {:.1} MB",
                                *received as f64 / 1_000_000.0,
                                *total as f64 / 1_000_000.0
                            ),
                            theme::regular(12.0),
                            palette.secondary,
                        );
                    } else {
                        theme::spinner(ui, 16.0, palette.accent);
                    }
                }
                DownloadState::Ready(_) => {
                    theme::text(
                        ui,
                        "Update ready to install",
                        theme::semibold(14.0),
                        palette.text,
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "ZapFast Plus will restart briefly to apply the new version and reconnect automatically.",
                            )
                            .font(theme::regular(13.5))
                            .color(palette.secondary),
                        )
                        .wrap(),
                    );
                    primary_action = Some((
                        "Restart and install".to_owned(),
                        Action::InstallUpdate,
                    ));
                }
                DownloadState::Installing => {
                    ui.horizontal(|ui| {
                        theme::spinner(ui, 16.0, palette.accent);
                        theme::text(
                            ui,
                            "Installing update and restarting...",
                            theme::medium(14.0),
                            palette.text,
                        );
                    });
                }
                DownloadState::Idle | DownloadState::Failed(_) => {
                    if let DownloadState::Failed(error) = &app.update_download {
                        message(ui, error, palette.danger);
                        ui.add_space(8.0);
                    }
                    if distro_ready {
                        theme::text(
                            ui,
                            "Package verified and ready to install.",
                            theme::semibold(14.0),
                            palette.text,
                        );
                        primary_action = Some((
                            "Install and restart".to_owned(),
                            Action::InstallUpdate,
                        ));
                    } else if app.update_support.is_none() && app.update_distro_plan.is_none() {
                        ui.horizontal(|ui| {
                            theme::spinner(ui, 16.0, palette.accent);
                            theme::text(
                                ui,
                                "Detecting operating system and install method...",
                                theme::regular(13.5),
                                palette.secondary,
                            );
                        });
                    } else if can_auto_install {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "Download and install the new version now?",
                                )
                                .font(theme::regular(14.0))
                                .color(palette.text),
                            )
                            .wrap(),
                        );
                        let label = if matches!(app.update_download, DownloadState::Failed(_)) {
                            "Try downloading again"
                        } else {
                            "Download and install"
                        };
                        primary_action = Some((
                            label.to_owned(),
                            Action::DownloadAndInstallUpdate,
                        ));
                    } else {
                        if let Some(Err(reason)) = &app.update_support {
                            message(ui, reason, palette.secondary);
                        }
                        release_link = "Download on GitHub".to_owned();
                    }
                }
            }

            ui.add_space(18.0);
            let busy = matches!(
                app.update_download,
                DownloadState::Downloading { .. } | DownloadState::Installing
            );
            ui.horizontal(|ui| {
                ui.add(egui::Hyperlink::from_label_and_url(
                    RichText::new(release_link)
                        .font(theme::medium(13.0))
                        .color(palette.secondary),
                    &release.url,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some((label, action)) = primary_action
                        && theme::soft_button(ui, &palette, Some(Icon::Download), &label, true)
                            .clicked()
                    {
                        app.actions.push(action);
                    }
                    if !busy {
                        ui.add_space(6.0);
                        if theme::soft_button(ui, &palette, None, "Not now", false).clicked() {
                            close = true;
                        }
                    }
                });
            });
        });

    if close {
        app.actions.push(Action::CloseUpdate);
    }
}

fn message(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    let line = super::widgets::line(
        ui,
        text,
        theme::regular(13.5),
        color,
        ui.available_width(),
        usize::MAX,
    );
    let (rect, _) = ui.allocate_exact_size(line.size(), egui::Sense::hover());
    line.paint(ui, rect.min, color);
}

#[allow(dead_code)]
fn _keep_rect_import(_: Rect) {}

use crate::app::types::ViewerApp;
use eframe::egui;

pub fn rename_warning(app: &mut ViewerApp, ctx: &egui::Context) {
    let suggestion = app.get_rename_suggestion();
    let key = suggestion.as_ref().map(|(current, suggested)| {
        match &app.current_image_path {
            Some(path) => format!("{}|{}", path.display(), suggested),
            None => format!("{}|{}", current, suggested),
        }
    });

    // Warn at most once per image per launch. Leaving an image whose
    // banner is still open counts as shown, so scrolling away and back
    // does not warn again; a different mismatched image warns once.
    if key != app.rename_warning_last_key {
        if let Some(previous) = app.rename_warning_last_key.take() {
            app.rename_warning_shown.insert(previous);
        }
        app.rename_warning_last_key = key.clone();
    }

    let Some((current, suggested)) = suggestion else {
        return;
    };
    let Some(key) = key else {
        return;
    };
    if app.rename_warning_shown.contains(&key) {
        return;
    }

    super::overlay_area(
        "rename_warning",
        egui::Align2::CENTER_TOP,
        egui::vec2(0.0, 42.0),
        ctx,
    )
    .show(ctx, |ui| {
        egui::Frame::new()
            .fill(ctx.global_style().visuals.panel_fill)
            .inner_margin(egui::Margin::symmetric(8, 4))
            .corner_radius(crate::ui_theme::widget_corner_radius(ctx))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("⚠")
                            .color(ui.visuals().error_fg_color)
                            .size(24.0),
                    );

                    ui.label(format!("Detected .{} (current: .{})", suggested, current));

                    let rename_btn = crate::app::ui::button(
                        ui,
                        egui::RichText::new(" Rename ")
                            .color(ui.visuals().hyperlink_color)
                            .size(14.0),
                    );

                    if rename_btn.clicked() {
                        app.apply_rename_suggestion();
                    }

                    let close_btn = crate::app::ui::button(
                        ui,
                        egui::RichText::new(" × ")
                            .color(ui.visuals().weak_text_color())
                            .size(14.0),
                    )
                    .on_hover_text("Dismiss");

                    if close_btn.clicked() {
                        app.rename_warning_shown.insert(key.clone());
                    }
                });
            });
    });
}

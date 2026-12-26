//! The page where the full-screen designs are chosen: a picture of each that
//! moves under the pointer, how long they stay and how they change.
use crate::app::App;
use crate::theme::{self, Icon};
use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

struct Look {
    design: &'static str,
    /// In English and in Spanish.
    names: [&'static str; 2],
    picture: &'static [u8],
}

macro_rules! look {
    ($design:literal, $english:literal, $spanish:literal) => {
        Look {
            design: $design,
            names: [$english, $spanish],
            picture: include_bytes!(concat!("../../assets/visuals/", $design, ".jpg")),
        }
    };
}

impl Look {
    fn name(&self, locale: crate::i18n::Locale) -> &'static str {
        crate::i18n::say(locale, self.names[0], self.names[1])
    }
}

/// In the order of `DESIGNS`. The pictures come from the designs themselves.
const LOOKS: [Look; 26] = [
    look!("plumes", "Plumes", "Plumas"),
    look!("vault", "Caverns", "Cavernas"),
    look!("mirror", "Kaleidoscope", "Caleidoscopio"),
    look!("whirl", "Whirl", "Remolino"),
    look!("storm", "Storm", "Tormenta"),
    look!("ink", "Ink", "Tinta"),
    look!("oil", "Oil", "Aceite"),
    look!("mercury", "Mercury", "Mercurio"),
    look!("marble", "Agate", "Ágata"),
    look!("strata", "Relief", "Relieve"),
    look!("rush", "Rush", "Ráfaga"),
    look!("wind", "Wind", "Viento"),
    look!("ferro", "Ferrofluid", "Ferrofluido"),
    look!("folds", "Satin", "Satén"),
    look!("columns", "Columns", "Columnas"),
    look!("rings", "Rings", "Aros"),
    look!("quill", "Paper", "Papel"),
    look!("scales", "Scales", "Escamas"),
    look!("slices", "Slices", "Láminas"),
    look!("shell", "Shell", "Caracola"),
    look!("origami", "Origami", "Origami"),
    look!("fur", "Fur", "Pelaje"),
    look!("coral", "Coral", "Coral"),
    look!("loom", "Loom", "Telar"),
    look!("shards", "Shards", "Esquirlas"),
    look!("knots", "Cables", "Cables"),
];
/// Seconds: the shortest and the longest stay, and the usual one.
const SHORTEST: u16 = 5;
const LONGEST: u16 = 180;
const USUAL: u16 = 15;

fn chosen(app: &App, design: &str) -> bool {
    !app.settings
        .surco_visuals_off
        .iter()
        .any(|off| off == design)
}

fn choose(app: &mut App, design: &str, on: bool) {
    let off = &mut app.settings.surco_visuals_off;
    off.retain(|name| name != design);
    if !on {
        off.push(design.to_owned());
    }
    app.mark_settings_dirty();
}

/// Takes out the design on screen. The next frame moves on to another.
pub(crate) fn hide_current(app: &mut App) {
    let Some(design) = super::voyage::current(app) else {
        return;
    };
    let left = LOOKS.iter().filter(|look| chosen(app, look.design));
    if left.filter(|look| look.design != design).count() == 0 {
        app.toast(crate::i18n::say(
            app.locale,
            "It is the only design left.",
            "Es el único diseño que queda.",
        ));
        return;
    }
    choose(app, design, false);
    let name = LOOKS.iter().find(|look| look.design == design);
    if let Some(look) = name {
        let name = look.name(app.locale);
        let said = crate::i18n::say(
            app.locale,
            "“{}” was removed. You can bring it back in Settings, Visuals.",
            "Quitaste «{}». Puedes recuperarlo en Ajustes, Visuales.",
        );
        app.toast(said.replace("{}", name));
    }
}

pub(super) fn settings(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let mut changed = false;
    let whole = app.settings.surco_visual_seconds == 0;
    super::widgets::setting_row_sized(
        ui,
        &p,
        crate::i18n::say(app.locale, "Time on each design", "Tiempo en cada diseño"),
        crate::i18n::say(
            app.locale,
            "How long one stays before the next.",
            "Cuánto se queda uno antes de pasar al siguiente.",
        ),
        260.0,
        |ui| {
            ui.spacing_mut().slider_width = 170.0;
            ui.add_enabled_ui(!whole, |ui| {
                let seconds = &mut app.settings.surco_visual_seconds;
                let mut shown = if whole { USUAL } else { *seconds };
                let moved = super::settings::setting_slider(
                    ui,
                    &p,
                    &mut shown,
                    SHORTEST..=LONGEST,
                    |slider| slider.logarithmic(true),
                    |value| value.suffix(" s"),
                );
                if moved.changed() {
                    *seconds = shown;
                    changed = true;
                }
            });
        },
    );
    let mut switch = |ui: &mut Ui, title: &str, about: &str, value: &mut bool| {
        let mut turned = false;
        super::widgets::setting_row(ui, &p, title, about, |ui| {
            turned = super::widgets::switch(ui, &p, title, value).changed();
        });
        changed |= turned;
        turned
    };
    let mut song = whole;
    if switch(
        ui,
        crate::i18n::say(app.locale, "One design per song", "Un diseño por canción"),
        crate::i18n::say(
            app.locale,
            "The same one stays until another song starts.",
            "Se queda el mismo hasta que empieza otra canción.",
        ),
        &mut song,
    ) {
        app.settings.surco_visual_seconds = if song { 0 } else { USUAL };
    }
    if !whole {
        switch(
            ui,
            crate::i18n::say(app.locale, "Change with the music", "Cambiar con la música"),
            crate::i18n::say(
                app.locale,
                "Waits for a strong hit or a change in the song, close to the chosen time. When off, it keeps the exact time.",
                "Espera un golpe fuerte o un cambio en la canción, cerca del tiempo elegido. Apagado, respeta el tiempo exacto.",
            ),
            &mut app.settings.surco_visual_beat,
        );
    }
    switch(
        ui,
        crate::i18n::say(app.locale, "Gentle movement", "Movimiento suave"),
        crate::i18n::say(
            app.locale,
            "The hits of the music move the picture less.",
            "Los golpes de la música mueven menos la imagen.",
        ),
        &mut app.settings.surco_visual_calm,
    );
    super::widgets::setting_row_sized(
        ui,
        &p,
        crate::i18n::say(
            app.locale,
            "From one design to another",
            "Paso de un diseño a otro",
        ),
        "",
        230.0,
        |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (pace, name) in (0..).zip([
                    crate::i18n::say(app.locale, "Quick", "Rápido"),
                    "Normal",
                    crate::i18n::say(app.locale, "Slow", "Lento"),
                ]) {
                    let on = app.settings.surco_visual_pace == pace;
                    if theme::soft_button(ui, &p, None, name, on).clicked() && !on {
                        app.settings.surco_visual_pace = pace;
                        changed = true;
                    }
                }
            });
        },
    );
    if changed {
        app.mark_settings_dirty();
    }
    ui.add_space(6.0);
    designs(app, ui);
}

fn designs(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let count = LOOKS.iter().filter(|look| chosen(app, look.design)).count();
    ui.horizontal(|ui| {
        theme::text(
            ui,
            crate::i18n::say(app.locale, "Designs", "Diseños"),
            theme::bold(16.0),
            p.text,
        );
        let said = format!("{count} / {}", LOOKS.len());
        theme::text(ui, said, theme::regular(13.0), p.secondary);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for (name, on) in [
                (
                    crate::i18n::say(app.locale, "Remove all", "Quitar todos"),
                    false,
                ),
                (
                    crate::i18n::say(app.locale, "Choose all", "Elegir todos"),
                    true,
                ),
            ] {
                let link = theme::link(ui, name, theme::medium(13.0), p.secondary);
                if link.clicked() {
                    app.settings.surco_visuals_off = LOOKS
                        .iter()
                        .filter(|_| !on)
                        .map(|look| look.design.to_owned())
                        .collect();
                    app.mark_settings_dirty();
                }
            }
        });
    });
    let about = if count == 0 {
        crate::i18n::say(
            app.locale,
            "If you choose none, all of them are shown.",
            "Si no eliges ninguno, se muestran todos.",
        )
    } else {
        crate::i18n::say(
            app.locale,
            "Move the mouse over one to see it move. Click to keep it or take it out.",
            "Pasa el mouse por encima para verlo en movimiento. Haz clic para dejarlo o quitarlo.",
        )
    };
    theme::text(ui, about, theme::regular(13.0), p.secondary);
    ui.add_space(8.0);
    const GAP: f32 = 12.0;
    let room = ui.available_width();
    let columns = ((room + GAP) / (200.0 + GAP)).floor().clamp(1.0, 4.0);
    let wide = (room - GAP * (columns - 1.0)) / columns;
    let picture = vec2(wide, wide * 9.0 / 16.0);
    for row in LOOKS.chunks(columns as usize) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for look in row {
                tile(app, ui, look, picture);
            }
        });
        ui.add_space(8.0);
    }
}

fn tile(app: &mut App, ui: &mut Ui, look: &Look, picture: egui::Vec2) {
    const LABEL: f32 = 26.0;
    let p = app.palette;
    let locale = app.locale;
    let on = chosen(app, look.design);
    let (rect, tile) = ui.allocate_exact_size(picture + vec2(0.0, LABEL), Sense::click());
    tile.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            ui.is_enabled(),
            on,
            look.name(app.locale),
        )
    });
    if tile.clicked() {
        choose(app, look.design, !on);
    }
    if !ui.is_rect_visible(rect) {
        return;
    }
    let tile = tile.on_hover_cursor(egui::CursorIcon::PointingHand);
    let live = tile.hovered() || tile.has_focus();
    let art = Rect::from_min_size(rect.min, picture);
    let strength = if on || live { 1.0 } else { 0.28 };
    egui::Image::from_bytes(
        format!("bytes://surco-visual-{}.jpg", look.design),
        look.picture,
    )
    .tint(Color32::WHITE.gamma_multiply(strength))
    .paint_at(ui, art);
    if live {
        super::voyage::preview(app, ui, art, look.design);
    }
    let (edge, colour) = match (tile.has_focus(), on, live) {
        (true, ..) => (2.0, p.text),
        (_, true, _) => (2.0, p.accent),
        (_, _, true) => (1.0, p.secondary),
        _ => (1.0, p.outline),
    };
    ui.painter().rect_stroke(
        art,
        CornerRadius::same(2),
        Stroke::new(edge, colour),
        StrokeKind::Outside,
    );
    let mark = pos2(art.right() - 16.0, art.top() + 16.0);
    if on {
        ui.painter().circle_filled(mark, 10.0, p.accent);
        let around = Rect::from_center_size(mark, egui::Vec2::splat(20.0));
        theme::paint_icon(ui, Icon::Check, around, 13.0, p.window);
    }
    ui.painter().text(
        pos2(art.left(), art.bottom() + 6.0),
        egui::Align2::LEFT_TOP,
        look.name(locale),
        theme::medium(13.0),
        if on { p.text } else { p.secondary },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_design_has_its_picture_and_its_own_name() {
        assert!(super::super::voyage::names().eq(LOOKS.iter().map(|look| look.design)));
        for locale in [crate::i18n::Locale::English, crate::i18n::Locale::Spanish] {
            let mut names: Vec<_> = LOOKS.iter().map(|look| look.name(locale)).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), LOOKS.len());
        }
        assert!(
            LOOKS
                .iter()
                .all(|look| look.picture.starts_with(&[0xFF, 0xD8]))
        );
    }
}

//! Main lyrics view. Keeps the right column independent of the song text.
use super::widgets;
use crate::{
    app::App,
    model::{Action, Loadable},
    theme::{self, Icon},
};
use egui::{Align, Color32, Frame, Margin, Rect, Sense, Ui, pos2, vec2};
use std::time::Duration;

fn backdrop(tint: Option<Color32>) -> Color32 {
    let Some(tint) = tint else {
        return Color32::from_rgb(41, 51, 77);
    };
    let [r, g, b, _] = tint.to_array();
    let peak = f32::from(r.max(g).max(b)).max(1.0);
    let lum = (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / peak;
    let scale = (102.0 - lum * 28.0) / peak;
    let value = |c: u8| (f32::from(c) * scale + 4.0).round() as u8;
    Color32::from_rgb(value(r), value(g), value(b))
}

pub(super) fn show(app: &mut App, ui: &mut Ui) {
    // A song restored at start has never asked for its cover's colour.
    if app.settings.accent_from_art
        && let Some(now) = app.now_playing()
    {
        app.tint_for(now.art_small.or(now.art_url).as_deref());
    }
    let bg = backdrop(app.now_playing_tint());
    let full = app.lyrics_fullscreen.is_some();
    let right = app.show_queue_panel
        || (!full
            && (app.show_friends_panel
                || super::surco::visible(app, ui.ctx().content_rect().width())));
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(bg)
                .corner_radius(if full { 0 } else { 8 })
                .outer_margin(Margin {
                    left: if full { 0 } else { 8 },
                    right: if full || right { 0 } else { 8 },
                    top: 0,
                    bottom: 0,
                }),
        )
        .show(ui, |ui| {
            let rect = ui.max_rect();
            ui.set_clip_rect(rect);
            super::aurora::show(app, ui, rect, if full { 0.0 } else { 8.0 });
            let width = rect.width();
            let size = (width * 0.033).clamp(25., 48.);
            let margin =
                ((width - (width * 0.70).min(1070.)) * 0.5).min((width * 0.33 - 174.).max(20.0));
            let Some(now) = app.now_playing() else {
                widgets::empty_state(
                    ui,
                    &theme::Palette::dark(),
                    Icon::Mic,
                    crate::i18n::say(app.locale, "Lyrics", "Letras"),
                    crate::i18n::say(
                        app.locale,
                        "Play a song to see its lyrics.",
                        "Reproduce una canción para ver la letra.",
                    ),
                );
                controls(app, ui, rect, full, false);
                return;
            };
            let mut sync = false;
            if let Loadable::Loaded(Some(song)) = &app.lyrics
                && !song.instrumental
                && !song.lines.is_empty()
            {
                sync = song.synced;
                let active = song.active_line(now.position_ms);
                let manual = ui.rect_contains_pointer(rect)
                    && ui.input(|i| {
                        i.smooth_scroll_delta.y != 0.
                            || (i.pointer.primary_down() && i.pointer.delta().y.abs() > 0.1)
                    });
                if manual && app.lyrics_following {
                    app.actions.push(Action::PauseLyricsFollow);
                }
                let last = app.lyrics_line_shown;
                let size_key = egui::Id::unique("surco-stage-dimensions");
                let resized = ui.data_mut(|d| {
                    let old = d.get_temp::<egui::Vec2>(size_key);
                    d.insert_temp(size_key, rect.size());
                    old != Some(rect.size())
                });
                let follow =
                    sync && !manual && app.lyrics_following && (last != Some(active) || resized);
                if last != Some(active) {
                    app.actions.push(Action::LyricsLineShown(active));
                }
                let duration = if resized || last.is_none() { 0.0 } else { 0.36 };
                let anim = crate::motion::scroll(ui.ctx(), duration);
                let id = egui::Id::unique(("surco-stage", &now.uri));
                let past = Color32::from_white_alpha(107);
                let future = Color32::from_white_alpha(204);
                let text_width = (width - 2. * margin - 12.).max(90.);
                let gap = size * 0.58;
                let top = if sync {
                    (rect.height() * 0.5 - size * 0.60).max(40.)
                } else {
                    82.
                };
                let mut seek = None;
                ui.spacing_mut().scroll.fade.strength = 0.;
                ui.spacing_mut().item_spacing.y = 0.;
                let scroll = crate::autoscroll::show(
                    ui,
                    id,
                    egui::ScrollArea::vertical().auto_shrink([false, false]),
                    egui::Vec2b::new(false, true),
                    |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.add_space(top);
                        let clip = ui.clip_rect();
                        for (idx, line) in song.lines.iter().enumerate() {
                            let words = if line.text.trim().is_empty() {
                                "♪"
                            } else {
                                line.text.as_str()
                            };
                            // Layout is independent of active line and color. The font atlas
                            // and the line breaks remain stable throughout a transition.
                            let galley = crate::bidi::layout(
                                ui.painter(),
                                words,
                                theme::lyric(size),
                                Color32::WHITE,
                                text_width,
                                usize::MAX,
                                None,
                            );
                            let (row, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), galley.size().y),
                                Sense::hover(),
                            );
                            let text = Rect::from_min_size(
                                row.min + vec2(margin, 0.0),
                                vec2(text_width, row.height()),
                            );
                            let current = Some(idx) == active;
                            if follow && (current || (active.is_none() && idx == 0)) {
                                ui.scroll_to_rect_animation(text, Some(Align::Center), anim);
                            }
                            if row.intersects(clip) {
                                let interactive = sync && line.at_ms.is_some();
                                let resp = ui.interact(
                                    text,
                                    id.with(("row", idx)),
                                    if interactive {
                                        Sense::click()
                                    } else {
                                        Sense::hover()
                                    },
                                );
                                resp.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        if interactive {
                                            egui::Role::Button
                                        } else {
                                            egui::Role::Label
                                        },
                                        true,
                                        words,
                                    )
                                });
                                crate::autoscroll::row(ui, &resp);
                                let hovered = interactive && resp.hovered();
                                if interactive {
                                    if resp.clicked() {
                                        seek = line.at_ms;
                                    }
                                    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                }
                                let lit = ui.ctx().animate_bool_with_time(
                                    id.with(idx),
                                    current || hovered,
                                    crate::motion::seconds(ui.ctx(), 0.19),
                                );
                                let base = if !sync {
                                    Color32::WHITE
                                } else if active.is_some_and(|i| idx < i) {
                                    past
                                } else {
                                    future
                                };
                                ui.painter().galley_with_override_text_color(
                                    crate::bidi::galley_pos(text, &galley),
                                    galley,
                                    base.lerp_to_gamma(Color32::WHITE, lit),
                                );
                            }
                            ui.add_space(gap);
                        }
                        ui.add_space(if sync { rect.height() * 0.5 } else { 74. });
                    },
                );
                crate::autoscroll::lyrics(ui, scroll.id);
                if let Some(at) = seek {
                    app.actions.push(Action::Seek(at));
                    app.actions.push(Action::FollowLyrics);
                }
                if now.playing
                    && sync
                    && let Some(at) = song
                        .lines
                        .get(active.map_or(0, |i| i + 1))
                        .and_then(|line| line.at_ms)
                    && at > now.position_ms
                {
                    ui.ctx()
                        .request_repaint_after(Duration::from_millis(u64::from(
                            at - now.position_ms,
                        )));
                }
            } else {
                let mut body =
                    ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(margin, 76.0))));
                body.add_space((rect.height() * 0.4 - 80.).max(0.));
                let message = match &app.lyrics {
                    Loadable::NotLoaded | Loadable::Loading => {
                        crate::i18n::say(app.locale, "Finding the lyrics…", "Buscando la letra…")
                    }
                    Loadable::Failed(_) => crate::i18n::say(
                        app.locale,
                        "The lyrics could not be loaded.",
                        "No pudimos cargar la letra.",
                    ),
                    Loadable::Loaded(Some(song)) if song.instrumental => "Instrumental",
                    _ => crate::i18n::say(
                        app.locale,
                        "This song has no lyrics yet.",
                        "Esta canción aún no tiene letra disponible.",
                    ),
                };
                theme::text(
                    &mut body,
                    message,
                    theme::bold(size.min(34.)),
                    Color32::WHITE,
                );
                if matches!(app.lyrics, Loadable::Failed(_))
                    && theme::pill_button(
                        &mut body,
                        &theme::Palette::dark(),
                        crate::i18n::say(app.locale, "Try again", "Reintentar"),
                        false,
                    )
                    .clicked()
                {
                    app.actions.push(Action::RetryLyrics);
                }
            }
            controls(app, ui, rect, full, sync);
        });
}
fn controls(app: &mut App, ui: &mut Ui, rect: Rect, full: bool, synced: bool) {
    let shade = Rect::from_min_size(rect.min, vec2(rect.width(), 101.));
    widgets::paint_vertical_gradient(
        ui,
        shade,
        Color32::from_black_alpha(120),
        Color32::TRANSPARENT,
    );
    let row = Rect::from_min_max(
        rect.min + vec2(12., 10.),
        pos2(rect.right() - 14., rect.top() + 50.),
    );
    let mut bar = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(row)
            .layout(egui::Layout::right_to_left(Align::Center)),
    );
    let white = Color32::WHITE;
    let quiet = Color32::from_white_alpha(205);
    if theme::icon_button(
        &mut bar,
        Icon::X,
        18.,
        quiet,
        white,
        crate::i18n::say(app.locale, "Close lyrics", "Cerrar letra"),
    )
    .clicked()
    {
        app.actions.push(Action::ToggleSurcoLyrics);
    }
    if theme::icon_button(
        &mut bar,
        Icon::Expand,
        18.,
        quiet,
        white,
        if full {
            crate::i18n::say(
                app.locale,
                "Leave full screen",
                "Salir de pantalla completa",
            )
        } else {
            crate::i18n::say(app.locale, "Full screen", "Pantalla completa")
        },
    )
    .clicked()
    {
        app.actions.push(Action::SetLyricsFullscreen(!full));
    }
    if synced
        && !app.lyrics_following
        && theme::pill_button(
            &mut bar,
            &theme::Palette::dark(),
            crate::i18n::say(app.locale, "Follow the lyrics", "Seguir la letra"),
            false,
        )
        .clicked()
    {
        app.actions.push(Action::FollowLyrics);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dark_stage_retains_cover_hue() {
        let c = backdrop(Some(Color32::RED));
        assert!(c.r() > 90 && c.b() < 10);
        let white = backdrop(Some(Color32::WHITE));
        assert!(white.g() < 88);
    }
}

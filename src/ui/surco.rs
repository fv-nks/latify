//! Latify's listening column. Reuses the active session, queue and cover loader.
//! This view owns no network requests, polling loops or secondary textures.
use crate::app::{App, NowPlaying};
use crate::i18n::gettext;
use crate::model::{Action, Page};
use crate::theme::{self, Icon};
use egui::{Color32, Frame, Margin, Sense, Ui, Vec2, vec2};

/// How far into a song its artist is looked up.
const ARTIST_AFTER_MS: u32 = 2_000;

pub(super) fn fits(width: f32, sidebar: bool) -> bool {
    // With the library open too, the page keeps room for its titles: three
    // squeezed columns cut names short in all of them.
    let rest = if sidebar {
        520.0 + super::SIDEBAR_MIN_WIDTH
    } else {
        400.0
    };
    width >= rest + theme::SIDE_PANEL_MIN_WIDTH
}

pub(crate) fn visible(app: &App, width: f32) -> bool {
    !app.settings.surco_cover_hidden
        && !app.show_queue_panel
        && !app.show_friends_panel
        && !app.show_lyrics_panel
        && app.lyrics_fullscreen.is_none()
        && fits(width, app.settings.sidebar_visible && !app.surco_stage)
}

pub(super) fn column(app: &mut App, ui: &mut Ui) {
    let palette = app.palette;
    let id = "surco-playing";
    let fit = super::yielding_panel(
        ui,
        id,
        theme::SIDE_PANEL_MIN_WIDTH..=540.0,
        app.settings.queue_width,
        ui.available_width() - 400.0,
    );
    let response = egui::Panel::right(id)
        .resizable(true)
        .default_size(app.settings.queue_width)
        .size_range(fit.range.clone())
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(palette.panel)
                .corner_radius(8)
                .outer_margin(Margin {
                    left: 8,
                    right: 8,
                    top: 0,
                    bottom: 0,
                })
                .inner_margin(Margin::symmetric(16, 12)),
        )
        .show(ui, |ui| {
            let now = app.now_playing();
            let source = app.playing_from();
            let mut dismiss = false;
            let mut open_source = false;
            let locale = app.locale;
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    let heading = source
                        .as_ref()
                        .map(|from| from.name.as_str())
                        .or_else(|| now.as_ref().map(|n| n.album_name.as_str()))
                        .filter(|s| !s.is_empty())
                        .unwrap_or(crate::i18n::say(locale, "Now playing", "Sonando"));
                    if now.is_some() {
                        open_source =
                            theme::link(ui, heading, theme::bold(16.0), palette.text).clicked();
                    } else {
                        theme::text(ui, heading, theme::bold(16.0), palette.text);
                    }
                },
                |ui| {
                    dismiss = theme::icon_button(
                        ui,
                        Icon::X,
                        18.0,
                        palette.secondary,
                        palette.text,
                        &gettext(locale, "Close"),
                    )
                    .clicked();
                    if now.is_some() {
                        let more = theme::icon_button(
                            ui,
                            Icon::Ellipsis,
                            18.0,
                            palette.secondary,
                            palette.text,
                            &gettext(locale, "More"),
                        );
                        fastframe_ui::Menu::new().show(&more, |ui| {
                            if let Some(item) = app.now_playing_item() {
                                super::widgets::item_menu(ui, app, &item, None, None);
                            }
                        });
                    }
                },
            );
            if open_source {
                if let Some(page) = source.and_then(|from| from.page) {
                    app.actions.push(Action::Open(page));
                } else if let Some(item) = now.as_ref() {
                    open_album(app, item);
                }
            }
            if dismiss {
                app.actions.push(Action::ToggleSurcoCover);
            }
            ui.add_space(10.0);
            egui::ScrollArea::vertical()
                .id_salt("surco-now")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if let Some(item) = now.as_ref() {
                        details(app, ui, item);
                    } else {
                        let side = ui.available_width();
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
                        super::widgets::paint_cover(
                            ui,
                            &palette,
                            None,
                            rect,
                            8.0,
                            Icon::Music,
                            None,
                        );
                        ui.add_space(14.0);
                        theme::text(
                            ui,
                            gettext(app.locale, "Nothing playing"),
                            theme::bold(21.0),
                            palette.text,
                        );
                        if theme::soft_button(
                            ui,
                            &palette,
                            Some(Icon::Search),
                            &gettext(app.locale, "Search"),
                            false,
                        )
                        .clicked()
                        {
                            app.actions.push(Action::FocusSearch);
                        }
                    }
                });
        });
    let width = response.response.rect.width();
    if super::panel_dragged(ui, id) && (width - app.settings.queue_width).abs() > 1.0 {
        app.settings.queue_width = width;
        app.actions.push(Action::SettingsChanged);
    }
}

fn open_album(app: &mut App, now: &NowPlaying) {
    if let Some(id) = &now.album_id {
        app.actions.push(Action::Open(Page::Album(id.clone())));
    } else if let Some(id) = &now.show_id {
        app.actions.push(Action::Open(Page::Show(id.clone())));
    }
}

fn details(app: &mut App, ui: &mut Ui, now: &NowPlaying) {
    let p = app.palette;
    let side = ui.available_width();
    let (rect, cover) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    cover.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &now.album_name));
    if ui.is_rect_visible(rect) {
        super::widgets::playing_cover(
            ui,
            &p,
            app.backend.art(),
            "surco-large",
            now.art_url.as_deref().or(now.art_small.as_deref()),
            rect,
            8.0,
        );
    }
    fastframe_ui::Menu::new().show_context(&cover, |ui| {
        if let Some(item) = app.now_playing_item() {
            super::widgets::item_menu(ui, app, &item, None, None);
        }
    });
    if cover
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        open_album(app, now);
    }
    ui.add_space(15.0);
    let mut save = None;
    let saved = !now.is_episode && app.is_saved(&now.uri).unwrap_or(false);
    let locale = app.locale;
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            // Track names are often several words. Keep the words visible,
            // including when the add button consumes the end of the row.
            let title = super::widgets::ellipsized(
                ui,
                &now.title,
                theme::bold(23.0),
                p.text,
                ui.available_width().max(32.0),
                3,
            );
            let hit = ui.add(
                egui::Label::new(title)
                    .selectable(false)
                    .sense(Sense::click()),
            );
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &now.title));
            if hit
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(&now.title)
                .clicked()
            {
                open_album(app, now);
            }
        },
        |ui| {
            if !now.is_episode {
                save = Some(theme::icon_button(
                    ui,
                    if saved {
                        Icon::SavedDisc
                    } else {
                        Icon::CirclePlus
                    },
                    23.0,
                    if saved { p.accent } else { p.secondary },
                    if saved { p.accent_hover } else { p.text },
                    if saved {
                        crate::i18n::say(
                            locale,
                            "Edit this song's playlists",
                            "Editar playlists de esta canción",
                        )
                    } else {
                        crate::i18n::say(
                            locale,
                            "Save to Liked Songs",
                            "Guardar en Canciones favoritas",
                        )
                    },
                ));
            }
        },
    );
    if let Some(response) = save {
        let item = if saved { app.now_playing_item() } else { None };
        super::player_bar::save_menu(
            ui,
            app,
            now,
            response,
            egui::Id::unique("surco-cover-playlists"),
            item.as_ref(),
        );
    }
    if now.artists.is_empty() {
        theme::text(ui, &now.subtitle, theme::medium(15.0), p.secondary);
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 3.0);
            for (i, artist) in now.artists.iter().enumerate() {
                if i > 0 {
                    theme::text(ui, ", ", theme::medium(15.0), p.secondary);
                }
                if theme::link(ui, &artist.name, theme::medium(15.0), p.secondary).clicked()
                    && let Some(id) = &artist.id
                {
                    app.actions.push(Action::Open(Page::Artist(id.clone())));
                }
            }
        });
    }
    ui.add_space(15.0);
    if let Some(stream) = app.soloist_stream(&now.uri) {
        let tone = if stream.lossless() {
            p.accent
        } else {
            p.secondary
        };
        ui.horizontal(|ui| {
            theme::icon(ui, Icon::AudioLines, 18.0, tone);
            theme::text(ui, stream.label(), theme::semibold(13.0), tone).on_hover_text(
                super::player_bar::stream_detail(
                    app.locale,
                    stream,
                    app.settings.soloist_normalize,
                ),
            );
        });
        if let Some((note, why)) = super::soloist::below_asked(app, stream) {
            theme::text(ui, note, theme::regular(12.0), p.secondary).on_hover_text(why);
        }
        ui.add_space(9.0);
    }
    // Reuse the same queue as the full panel. The currently playing
    // song must match before an answer can be displayed under it.
    let queue = app.queue.get().filter(|queue| {
        queue
            .currently_playing
            .as_ref()
            .is_none_or(|item| item.uri() == now.uri)
    });
    if !app.offline && !now.resuming && !now.loading && app.is_connected() && app.network_reachable
    {
        let key = egui::Id::unique("surco-queue-preview");
        let track = egui::Id::unique((&now.uri, &now.device_name));
        let fresh = ui.data(|data| data.get_temp::<egui::Id>(key)) != Some(track);
        if fresh {
            ui.data_mut(|data| data.insert_temp(key, track));
            if queue.is_none() && !app.queue.is_loading() {
                app.actions.push(Action::PreviewSurcoQueue);
            }
        }
    }
    // Who is playing, read once per artist, and only for a song that stays:
    // skipping through a list asks for nothing.
    if !app.offline
        && app.network_reachable
        && app.is_connected()
        && now.position_ms >= ARTIST_AFTER_MS
        && let Some(id) = now.artists.first().and_then(|artist| artist.id.as_ref())
        && app.known_artist(id).is_none()
        && !app.artist_pages.contains_key(id)
    {
        app.actions.push(Action::PreviewSurcoArtist(id.clone()));
    }
    let author = now
        .artists
        .first()
        .and_then(|artist| Some((artist.id.clone()?, artist.name.clone())));
    if let Some((id, _)) = &author
        && !app.offline
        && now.position_ms >= ARTIST_AFTER_MS
    {
        app.actions
            .push(Action::RequestPlayCounts(format!("spotify:artist:{id}")));
    }
    let mut queue_clicked = false;
    Frame::new()
        .corner_radius(8)
        .fill(p.surface)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    theme::text(
                        ui,
                        crate::i18n::say(app.locale, "Up next", "A continuación"),
                        theme::bold(15.0),
                        p.text,
                    );
                },
                |ui| {
                    if theme::link(
                        ui,
                        crate::i18n::say(app.locale, "Open queue", "Abrir cola"),
                        theme::semibold(12.5),
                        p.secondary,
                    )
                    .clicked()
                    {
                        queue_clicked = true;
                    }
                },
            );
            if let Some(next) = queue.and_then(|queue| queue.queue.first()) {
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    let (area, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    let url = app.item_image(next, app.art_px(44.0));
                    super::widgets::paint_cover(
                        ui,
                        &p,
                        url.as_deref(),
                        area,
                        4.0,
                        Icon::Music,
                        Some(app.backend.art()),
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        if theme::link(ui, next.name(), theme::medium(14.0), p.text).clicked() {
                            queue_clicked = true;
                        }
                        theme::text(ui, next.subtitle(), theme::regular(12.5), p.secondary);
                    });
                });
            } else {
                ui.add_space(4.0);
                theme::text(
                    ui,
                    if app.queue.is_loading() {
                        crate::i18n::say(app.locale, "Loading the queue…", "Cargando la cola…")
                    } else if queue.is_some() {
                        crate::i18n::say(
                            app.locale,
                            "No more songs in the queue",
                            "No hay más canciones en la cola",
                        )
                    } else {
                        crate::i18n::say(
                            app.locale,
                            "Open the queue to see what's next",
                            "Abre la cola para ver qué sigue",
                        )
                    },
                    theme::regular(13.0),
                    p.secondary,
                );
            }
        });
    if queue_clicked {
        app.actions.push(Action::ToggleQueuePanel);
    }
    let introduced = author.is_some_and(|(id, name)| {
        ui.add_space(12.0);
        super::surco_artist::panel(app, ui, &format!("spotify:artist:{id}"), &id, &name)
    });
    if !introduced
        && let Some(author) = now.artists.first()
        && let Some(id) = &author.id
        && let Some(artist) = app
            .artist_pages
            .get(id)
            .and_then(|page| page.artist.get())
            .or_else(|| app.known_artist(id))
        && let Some(url) = crate::api::models::pick_image(&artist.images, app.art_px(60.0))
    {
        let mut artist_clicked = false;
        Frame::new()
            .corner_radius(8)
            .fill(p.surface)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                theme::text(
                    ui,
                    crate::i18n::say(app.locale, "About the artist", "Sobre el artista"),
                    theme::bold(15.0),
                    p.text,
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let (r, response) = ui.allocate_exact_size(Vec2::splat(60.0), Sense::click());
                    if ui.is_rect_visible(r) {
                        super::widgets::paint_cover(
                            ui,
                            &p,
                            Some(url),
                            r,
                            30.0,
                            Icon::User,
                            Some(app.backend.art()),
                        );
                    }
                    artist_clicked = response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked();
                    ui.vertical(|ui| {
                        artist_clicked |=
                            theme::link(ui, &artist.name, theme::bold(15.0), p.text).clicked();
                        if let Some(count) = artist.followers.as_ref().filter(|f| f.total > 0) {
                            theme::text(
                                ui,
                                format!(
                                    "{} {}",
                                    crate::util::format_count(app.locale, count.total),
                                    crate::i18n::say(app.locale, "followers", "seguidores")
                                ),
                                theme::regular(12.5),
                                p.secondary,
                            );
                        } else if theme::link(
                            ui,
                            crate::i18n::say(app.locale, "View profile", "Ver perfil"),
                            theme::medium(12.5),
                            p.secondary,
                        )
                        .clicked()
                        {
                            artist_clicked = true;
                        }
                    });
                });
            });
        if artist_clicked {
            app.actions.push(Action::Open(Page::Artist(id.clone())));
        }
    }
    ui.add_space(12.0);
    let is_remote = !now.local && !app.targets_own_soloist();
    let device = if is_remote {
        now.device_name.as_deref().unwrap_or("Spotify Connect")
    } else {
        crate::i18n::say(app.locale, "This computer", "Este equipo")
    };
    ui.horizontal(|ui| {
        let color = if is_remote { p.accent } else { p.secondary };
        theme::icon(ui, Icon::Connect, 18.0, color);
        if theme::link(ui, device, theme::medium(13.0), color).clicked() {
            app.actions.push(Action::ToggleDevicesPopup);
        }
    });
}

pub(super) fn colours(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    theme::text(
        ui,
        crate::i18n::say(app.locale, "Latify background", "Fondo de Latify"),
        theme::bold(16.0),
        p.text,
    );
    ui.add_space(6.0);
    let choices = [
        (crate::i18n::say(app.locale, "Graphite", "Grafito"), None),
        (
            crate::i18n::say(app.locale, "Midnight", "Medianoche"),
            Some([16, 26, 44]),
        ),
        (
            crate::i18n::say(app.locale, "Forest", "Bosque"),
            Some([12, 37, 30]),
        ),
        (
            crate::i18n::say(app.locale, "Plum", "Ciruela"),
            Some([40, 23, 49]),
        ),
        (
            crate::i18n::say(app.locale, "Terracotta", "Terracota"),
            Some([50, 28, 24]),
        ),
        (
            crate::i18n::say(app.locale, "Black", "Negro"),
            Some([0, 0, 0]),
        ),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        for (name, rgb) in choices {
            let selected = app.settings.surco_background == rgb
                && p.dark
                && app.settings.custom_theme.is_none();
            let (rect, r) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
            let [red, green, blue] = rgb.unwrap_or([18; 3]);
            ui.painter()
                .circle_filled(rect.center(), 14.0, Color32::from_rgb(red, green, blue));
            ui.painter().circle_stroke(
                rect.center(),
                14.0,
                egui::Stroke::new(
                    if selected { 2.0 } else { 1.0 },
                    if selected { p.accent } else { p.secondary },
                ),
            );
            if selected {
                theme::paint_icon(ui, Icon::Check, rect, 15.0, Color32::WHITE);
            }
            if r.on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(name)
                .clicked()
            {
                app.actions.push(Action::SetSurcoBackground(rgb));
            }
        }
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 9.0;
        let mut custom = app.settings.surco_background.unwrap_or([18; 3]);
        if ui
            .color_edit_button_srgb(&mut custom)
            .on_hover_text(crate::i18n::say(
                app.locale,
                "Pick another background colour",
                "Elegir otro color de fondo",
            ))
            .changed()
        {
            let high = *custom.iter().max().unwrap_or(&0);
            if high > 72 {
                custom = custom.map(|c| ((u16::from(c) * 72) / u16::from(high)) as u8);
            }
            app.actions.push(Action::SetSurcoBackground(Some(custom)));
        }
        theme::text(
            ui,
            crate::i18n::say(app.locale, "Custom", "Personalizado"),
            theme::medium(13.0),
            p.text,
        );
        let [r, g, b] = custom;
        theme::text(
            ui,
            format!("#{r:02X}{g:02X}{b:02X}"),
            theme::medium(12.5),
            p.secondary,
        );
    });
    ui.add_space(3.0);
    theme::text(
        ui,
        crate::i18n::say(
            app.locale,
            "The shade is darkened to keep the contrast.",
            "El tono se oscurece para mantener el contraste.",
        ),
        theme::regular(12.5),
        p.secondary,
    );
    ui.add_space(10.);
    theme::text(
        ui,
        crate::i18n::say(app.locale, "Accent colour", "Color de acento"),
        theme::semibold(14.),
        p.text,
    );
    ui.horizontal_wrapped(|ui| {
        for (name, rgb) in [
            (
                crate::i18n::say(app.locale, "Green", "Verde"),
                [30, 215, 96],
            ),
            (
                crate::i18n::say(app.locale, "Sky", "Cielo"),
                [101, 198, 255],
            ),
            (
                crate::i18n::say(app.locale, "Lilac", "Lila"),
                [197, 158, 255],
            ),
            ("Coral", [255, 146, 136]),
            (
                crate::i18n::say(app.locale, "Honey", "Miel"),
                [255, 205, 91],
            ),
            (
                crate::i18n::say(app.locale, "White", "Blanco"),
                [240, 240, 240],
            ),
        ] {
            let (rect, r) = ui.allocate_exact_size(Vec2::splat(29.), Sense::click());
            let selected = app.settings.surco_accent.unwrap_or([30, 215, 96]) == rgb;
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
            ui.painter().circle_filled(
                rect.center(),
                12.,
                Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
            );
            if selected {
                theme::paint_icon(ui, Icon::Check, rect, 14., Color32::BLACK);
            }
            if r.on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(name)
                .clicked()
            {
                app.actions
                    .push(Action::SurcoAccent((rgb != [30, 215, 96]).then_some(rgb)));
            }
        }
    });
    ui.add_space(8.);
    theme::text(
        ui,
        crate::i18n::say(app.locale, "Mouse wheel", "Rueda del mouse"),
        theme::semibold(14.),
        p.text,
    );
    ui.horizontal_wrapped(|ui| {
        for (i, name) in [
            (0, "Original"),
            (1, crate::i18n::say(app.locale, "Smooth", "Suave")),
            (2, crate::i18n::say(app.locale, "Quick", "Ágil")),
        ] {
            if theme::soft_button(ui, &p, None, name, app.settings.surco_wheel == i).clicked() {
                app.actions.push(Action::SurcoWheel(i));
            }
        }
    });
    ui.add_space(6.);
    if theme::link(
        ui,
        crate::i18n::say(
            app.locale,
            "Reset appearance and scrolling",
            "Restaurar aspecto y desplazamiento",
        ),
        theme::medium(13.),
        p.secondary,
    )
    .clicked()
    {
        app.actions.extend([
            Action::SetSurcoBackground(None),
            Action::SurcoAccent(None),
            Action::SurcoWheel(1),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cover_yields_before_the_library_or_page_is_squeezed() {
        assert!(fits(1240.0, true));
        assert!(!fits(760.0, true));
        assert!(!fits(1000.0, true));
        assert!(fits(760.0, false));
    }
    #[test]
    fn custom_panel_colour_is_bounded() {
        let p = theme::Palette::surco(Some([250, 16, 23]));
        assert_eq!(p.panel, Color32::from_rgb(72, 16, 23));
        assert_eq!(p.chrome(), Color32::BLACK);
        assert_eq!(theme::Palette::surco(None).window, Color32::from_gray(18));
    }
}

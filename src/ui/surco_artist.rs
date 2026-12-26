//! Who an artist is: the picture across the top of their page, the card that
//! introduces them, the window with everything, and the panel's short version.

use std::sync::Arc;

use egui::{Color32, CornerRadius, Frame, Id, Rect, Response, Sense, Ui, Vec2, pos2, vec2};

use crate::api::models::Image;
use crate::app::App;
use crate::model::{Action, Dialog};
use crate::surco_artist::ArtistAbout;
use crate::theme::{self, Icon, Palette};
use crate::util::format_count;

use super::widgets;

/// How much of a page's top its picture covers.
const BANNER: f32 = 400.0;
/// The side of the picture that introduces an artist. Most of Spotify's are
/// square, and a band may stand anywhere in one, so it is not cut.
const PORTRAIT: f32 = 300.0;

fn about(app: &App, uri: &str) -> Option<Arc<ArtistAbout>> {
    app.artist_about.get(uri).cloned()
}

fn listeners(app: &App, count: u64) -> String {
    let unit = if count == 1 {
        crate::i18n::say(app.locale, "monthly listener", "oyente mensual")
    } else {
        crate::i18n::say(app.locale, "monthly listeners", "oyentes mensuales")
    };
    format!("{} {unit}", format_count(app.locale, count))
}

/// Words on at most `rows` lines, the last one cut short.
fn excerpt(ui: &mut Ui, text: &str, rows: usize, font: egui::FontId, color: Color32) -> Response {
    let mut job = egui::text::LayoutJob::simple(
        text.split_whitespace().collect::<Vec<_>>().join(" "),
        font,
        color,
        ui.available_width(),
    );
    job.wrap.max_rows = rows;
    job.wrap.overflow_character = Some('…');
    let galley = ui.painter().layout_job(job);
    ui.add(
        egui::Label::new(galley)
            .selectable(false)
            .sense(Sense::click()),
    )
}

/// How strongly the page covers its picture at `down` and `across`, each from
/// 0 to 1: more towards the words and all of it where the picture ends.
fn veil(down: f32, across: f32) -> f32 {
    let t = ((down - 0.12) / 0.80).clamp(0.0, 1.0);
    let ends = t * t * (3.0 - 2.0 * t);
    let words = 0.42 * (1.0 - across).powi(2);
    1.0 - (1.0 - ends) * (1.0 - words) * 0.92
}

fn veiled(ui: &Ui, rect: Rect, color: Color32) {
    const ROWS: usize = 20;
    const COLUMNS: usize = 8;
    let mut mesh = egui::Mesh::default();
    for row in 0..=ROWS {
        for column in 0..=COLUMNS {
            let (down, across) = (row as f32 / ROWS as f32, column as f32 / COLUMNS as f32);
            mesh.colored_vertex(
                rect.lerp_inside(vec2(across, down)),
                color.gamma_multiply(veil(down, across)),
            );
            if row > 0 && column > 0 {
                let at = (row * (COLUMNS + 1) + column) as u32;
                let above = at - (COLUMNS as u32 + 1);
                mesh.add_triangle(above - 1, above, at);
                mesh.add_triangle(above - 1, at, at - 1);
            }
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// The artist's wide picture with the name over it, in the room the usual
/// header takes, so nothing below moves when it arrives. False until the
/// picture is here, and for an artist without one.
pub(super) fn banner(
    app: &mut App,
    ui: &mut Ui,
    uri: &str,
    name: &str,
    byline: &str,
    height: f32,
) -> bool {
    let Some(about) = about(app, uri).filter(|about| !about.header.is_empty()) else {
        return false;
    };
    let palette = app.palette;
    let page = ui.available_rect_before_wrap();
    let rect = Rect::from_min_size(
        pos2(page.left() - widgets::PAGE_PADDING, page.top() - 16.0),
        vec2(page.width() + 2.0 * widgets::PAGE_PADDING, BANNER),
    );
    let seen = Id::unique(("artist-banner", uri));
    let painted = widgets::paint_photo(ui, &about.header, rect, 8.0, 0.22, app.backend.art());
    let ready = painted || ui.data(|data| data.get_temp::<bool>(seen)).unwrap_or(false);
    if !ready {
        return false;
    }
    ui.data_mut(|data| data.insert_temp(seen, true));
    if painted {
        veiled(ui, rect, palette.window);
    }
    let width = page.width();
    let mut size = if width > 720.0 { 88.0 } else { 56.0 };
    let title = loop {
        let galley = ui
            .painter()
            .layout_no_wrap(name.to_string(), theme::bold(size), palette.text);
        if galley.size().x <= width || size <= 24.0 {
            break galley;
        }
        size -= 4.0;
    };
    let words = title.size().y + if about.verified { 26.0 } else { 0.0 } + 26.0;
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add_space((height - words - 16.0).max(0.0));
        if about.verified {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                theme::icon(ui, Icon::BadgeCheck, 20.0, Color32::from_rgb(76, 179, 255));
                theme::text(
                    ui,
                    crate::i18n::say(app.locale, "Verified artist", "Artista verificado"),
                    theme::medium(13.0),
                    palette.text,
                );
            });
        }
        theme::text(ui, name, theme::bold(size), palette.text);
        theme::text(ui, byline, theme::medium(14.5), palette.text);
    });
    let used = ui.min_rect().bottom() - page.top();
    ui.add_space((height - used).max(8.0));
    true
}

/// "About": a picture, the first lines of the biography and the rest of
/// the pictures. Anything clicked opens the window with everything.
pub(super) fn section(app: &mut App, ui: &mut Ui, uri: &str, name: &str) {
    let Some(about) = about(app, uri) else {
        return;
    };
    let palette = app.palette;
    let mut open = None;
    theme::section_title(
        ui,
        &palette,
        crate::i18n::say(app.locale, "About", "Acerca de"),
    );
    ui.add_space(6.0);
    let wide = ui.available_width() > 620.0;
    Frame::new()
        .corner_radius(10)
        .fill(palette.surface)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let side = if wide { PORTRAIT } else { ui.available_width() };
            let picture = |app: &App, ui: &mut Ui, open: &mut Option<usize>| {
                let Some(photo) = about.photos.first() else {
                    return;
                };
                let (rect, response) =
                    ui.allocate_exact_size(vec2(side, side.min(PORTRAIT)), Sense::click());
                if photo_button(
                    app,
                    ui,
                    photo,
                    rect,
                    10.0,
                    &response,
                    crate::i18n::say(app.locale, "View photos", "Ver fotos"),
                ) {
                    *open = Some(0);
                }
                if let Some(rank) = about.world_rank {
                    ranked(app, ui, rect, rank);
                }
            };
            let words = |app: &App, ui: &mut Ui, open: &mut Option<usize>| {
                Frame::new().inner_margin(22).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 8.0;
                    if let Some(count) = about.monthly_listeners {
                        theme::text(ui, listeners(app, count), theme::bold(18.0), palette.text);
                    }
                    if !about.biography.is_empty() {
                        let text = excerpt(
                            ui,
                            &about.biography,
                            if wide { 7 } else { 5 },
                            theme::regular(14.0),
                            palette.secondary,
                        );
                        if text
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            *open = Some(0);
                        }
                    } else if let Some(city) = about.cities.first() {
                        theme::text(
                            ui,
                            format!(
                                "{}: {}",
                                crate::i18n::say(
                                    app.locale,
                                    "Where people listen most",
                                    "Donde más se escucha"
                                ),
                                city.name
                            ),
                            theme::regular(14.0),
                            palette.secondary,
                        );
                    }
                    ui.add_space(4.0);
                    if theme::pill_button(
                        ui,
                        &palette,
                        crate::i18n::say(app.locale, "See more", "Ver más"),
                        false,
                    )
                    .clicked()
                    {
                        *open = Some(0);
                    }
                });
            };
            if wide {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    picture(app, ui, &mut open);
                    ui.vertical(|ui| words(app, ui, &mut open));
                });
            } else {
                picture(app, ui, &mut open);
                words(app, ui, &mut open);
            }
        });
    if about.photos.len() > 1 {
        ui.add_space(10.0);
        if let Some(photo) = strip(app, ui, &about, 104.0, None) {
            open = Some(photo);
        }
    }
    if let Some(photo) = open {
        app.actions.push(open_about(uri, name, photo));
    }
    ui.add_space(28.0);
}

fn open_about(uri: &str, name: &str, photo: usize) -> Action {
    Action::ShowDialog(Dialog::ArtistAbout {
        uri: uri.to_string(),
        name: name.to_string(),
        photo,
    })
}

/// The artist's place in the world, on a corner of their picture.
fn ranked(app: &App, ui: &Ui, picture: Rect, rank: u64) {
    let center = picture.left_top() + Vec2::splat(46.0);
    let painter = ui.painter();
    painter.circle_filled(center, 32.0, Color32::from_rgb(26, 92, 230));
    let line = |dy: f32, text: String, font| {
        painter.text(
            center + vec2(0.0, dy),
            egui::Align2::CENTER_CENTER,
            text,
            font,
            Color32::WHITE,
        );
    };
    line(
        -6.0,
        format!("#{}", format_count(app.locale, rank)),
        theme::bold(16.0),
    );
    line(
        10.0,
        crate::i18n::say(app.locale, "in the world", "del mundo").into(),
        theme::regular(10.0),
    );
}

/// A picture that opens something. Says whether it was clicked.
fn photo_button(
    app: &App,
    ui: &Ui,
    photo: &[Image],
    rect: Rect,
    radius: f32,
    response: &Response,
    label: &str,
) -> bool {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    theme::focus_ring(ui, response);
    if !ui.is_rect_visible(rect) {
        // A screen reader can press what is scrolled away.
        return response.clicked();
    }
    let corner = CornerRadius::same(radius as u8);
    if !widgets::paint_photo(ui, photo, rect, radius, 0.4, app.backend.art()) {
        ui.painter()
            .rect_filled(rect, corner, app.palette.surface_hover);
    }
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, corner, Color32::from_white_alpha(14));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

/// The pictures in a row that scrolls sideways. Returns the one clicked.
fn strip(
    app: &App,
    ui: &mut Ui,
    about: &ArtistAbout,
    side: f32,
    shown: Option<usize>,
) -> Option<usize> {
    let mut clicked = None;
    egui::ScrollArea::horizontal()
        .id_salt("artist-photos")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for (at, photo) in about.photos.iter().enumerate() {
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::splat(side), Sense::click());
                    let label = format!(
                        "{} {} / {}",
                        crate::i18n::say(app.locale, "Photo", "Foto"),
                        at + 1,
                        about.photos.len()
                    );
                    if photo_button(app, ui, photo, rect, 8.0, &response, &label) {
                        clicked = Some(at);
                    }
                    if shown == Some(at) {
                        ui.painter().rect_stroke(
                            rect,
                            8,
                            egui::Stroke::new(2.0, app.palette.text),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            });
        });
    clicked
}

/// The short version for the panel beside the page. False when Spotify gave
/// nothing about this artist, so the plain one can be shown.
pub(super) fn panel(app: &mut App, ui: &mut Ui, uri: &str, id: &str, name: &str) -> bool {
    let Some(about) = about(app, uri) else {
        return false;
    };
    let palette = app.palette;
    let (mut open, mut profile) = (false, false);
    Frame::new()
        .corner_radius(8)
        .fill(palette.surface)
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(photo) = about.photos.first() {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(width), Sense::click());
                open |= photo_button(
                    app,
                    ui,
                    photo,
                    rect,
                    8.0,
                    &response,
                    crate::i18n::say(app.locale, "About the artist", "Sobre el artista"),
                );
                let shade = Rect::from_min_size(rect.min, vec2(width, 64.0));
                ui.painter().add(egui::Shape::mesh(shaded(shade)));
                ui.painter().text(
                    rect.left_top() + vec2(14.0, 13.0),
                    egui::Align2::LEFT_TOP,
                    crate::i18n::say(app.locale, "About the artist", "Sobre el artista"),
                    theme::bold(15.0),
                    Color32::WHITE,
                );
            }
            Frame::new().inner_margin(14).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;
                if about.photos.is_empty() {
                    theme::text(
                        ui,
                        crate::i18n::say(app.locale, "About the artist", "Sobre el artista"),
                        theme::bold(15.0),
                        palette.text,
                    );
                }
                profile = theme::link(ui, name, theme::bold(16.0), palette.text).clicked();
                if let Some(count) = about.monthly_listeners {
                    theme::text(
                        ui,
                        listeners(app, count),
                        theme::medium(13.0),
                        palette.secondary,
                    );
                }
                if !about.biography.is_empty() {
                    open |= excerpt(
                        ui,
                        &about.biography,
                        3,
                        theme::regular(13.0),
                        palette.secondary,
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked();
                }
            });
        });
    if profile {
        app.actions
            .push(Action::Open(crate::model::Page::Artist(id.to_string())));
    } else if open {
        app.actions.push(open_about(uri, name, 0));
    }
    true
}

/// Dark at the top, for words over a picture whose corners are round.
fn shaded(rect: Rect) -> egui::Mesh {
    const ROUND: f32 = 8.0;
    const STEPS: u32 = 8;
    let arc = |centre: egui::Pos2, from: f32| {
        (0..=STEPS).map(move |step| {
            let turn = from + std::f32::consts::FRAC_PI_2 * step as f32 / STEPS as f32;
            centre + ROUND * vec2(turn.cos(), turn.sin())
        })
    };
    let left = rect.left_top() + Vec2::splat(ROUND);
    let right = rect.right_top() + vec2(-ROUND, ROUND);
    let outline = [rect.left_bottom()]
        .into_iter()
        .chain(arc(left, std::f32::consts::PI))
        .chain(arc(right, 1.5 * std::f32::consts::PI))
        .chain([rect.right_bottom()]);
    let mut mesh = egui::Mesh::default();
    for (at, point) in outline.enumerate() {
        let dark = 170.0 * (rect.bottom() - point.y) / rect.height().max(1.0);
        mesh.colored_vertex(
            point,
            Color32::from_black_alpha(dark.clamp(0.0, 255.0) as u8),
        );
        if at > 1 {
            mesh.add_triangle(0, at as u32 - 1, at as u32);
        }
    }
    mesh
}

/// Where a picture of `size` sits whole inside `room`.
fn whole((width, height): (u32, u32), room: Rect) -> Rect {
    let size = vec2(width.max(1) as f32, height.max(1) as f32);
    let scale = (room.width() / size.x).min(room.height() / size.y);
    Rect::from_center_size(room.center(), size * scale)
}

/// The window with everything about an artist.
pub(super) fn dialog(app: &mut App, ctx: &egui::Context, uri: &str, name: &str, photo: usize) {
    let Some(about) = about(app, uri) else {
        app.actions.push(Action::CloseDialog);
        return;
    };
    let palette = app.palette;
    let window = ctx.content_rect().size();
    let size = vec2(
        (window.x - 64.0).clamp(280.0, 940.0),
        (window.y - 64.0).clamp(240.0, 800.0),
    );
    let count = about.photos.len();
    let mut at = photo.min(count.saturating_sub(1));
    let mut close = false;
    if count > 1 {
        let step = ctx.input_mut(|input| {
            let next = input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight);
            let last = input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft);
            usize::from(next) + (count - 1) * usize::from(last)
        });
        at = (at + step) % count;
    }
    let response =
        egui::Modal::new(Id::unique("artist-about"))
            .frame(Frame::new().fill(palette.window).corner_radius(12).shadow(
                egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 40,
                    spread: 0,
                    color: palette.shadow,
                },
            ))
            .backdrop_color(Color32::from_black_alpha(190))
            .show(ctx, |ui| {
                ui.set_width(size.x);
                egui::ScrollArea::vertical()
                    .max_height(size.y)
                    .min_scrolled_height(size.y)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if count > 0 {
                            viewer(app, ui, &about, &mut at, size);
                        }
                        Frame::new().inner_margin(28).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            everything(app, ui, &about, name, &mut at);
                        });
                    });
                let corner = Rect::from_center_size(
                    pos2(
                        ui.max_rect().left() + size.x - 32.0,
                        ui.min_rect().top() + 32.0,
                    ),
                    Vec2::splat(36.0),
                );
                close = round_button(
                    ui,
                    corner,
                    Icon::X,
                    crate::i18n::say(app.locale, "Close", "Cerrar"),
                );
            });
    app.dialog_rect = Some(response.response.rect);
    if close || response.should_close() {
        app.actions.push(Action::CloseDialog);
    } else if at != photo {
        app.dialog = Some(Dialog::ArtistAbout {
            uri: uri.to_string(),
            name: name.to_string(),
            photo: at,
        });
    }
}

/// A round button over a picture.
fn round_button(ui: &Ui, rect: Rect, icon: Icon, label: &str) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(label), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let dark = if response.hovered() { 210 } else { 150 };
    ui.painter().circle_filled(
        rect.center(),
        rect.width() / 2.0,
        Color32::from_black_alpha(dark),
    );
    theme::paint_icon(ui, icon, rect, 18.0, Color32::WHITE);
    theme::focus_ring(ui, &response);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label)
        .clicked()
}

/// One picture whole, over itself darkened, with a way to the others.
fn viewer(app: &App, ui: &mut Ui, about: &ArtistAbout, at: &mut usize, size: Vec2) {
    let photo = &about.photos[*at];
    let (rect, _) = ui.allocate_exact_size(
        vec2(size.x, (size.y * 0.56).clamp(160.0, 460.0)),
        Sense::hover(),
    );
    let art = app.backend.art();
    if widgets::paint_photo(ui, photo, rect, 12.0, 0.3, art) {
        ui.painter()
            .rect_filled(rect, 12, app.palette.window.gamma_multiply(0.80));
    }
    // Without its measures it waits for the picture behind it to tell them.
    if let Some(size) = widgets::photo_size(photo, art) {
        widgets::paint_photo(ui, photo, whole(size, rect), 0.0, 0.5, art);
    }
    let count = about.photos.len();
    if count < 2 {
        return;
    }
    let button = |x: f32| Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(44.0));
    if round_button(
        ui,
        button(rect.left() + 38.0),
        Icon::ChevronLeft,
        crate::i18n::say(app.locale, "Previous photo", "Foto anterior"),
    ) {
        *at = (*at + count - 1) % count;
    }
    if round_button(
        ui,
        button(rect.right() - 38.0),
        Icon::ChevronRight,
        crate::i18n::say(app.locale, "Next photo", "Foto siguiente"),
    ) {
        *at = (*at + 1) % count;
    }
}

fn everything(app: &mut App, ui: &mut Ui, about: &ArtistAbout, name: &str, at: &mut usize) {
    let palette = app.palette;
    if about.photos.len() > 1 {
        if let Some(photo) = strip(app, ui, about, 64.0, Some(*at)) {
            *at = photo;
        }
        ui.add_space(20.0);
    }
    theme::text(ui, name, theme::bold(30.0), palette.text);
    ui.add_space(16.0);
    let locale = app.locale;
    let words = |ui: &mut Ui| {
        if about.biography.is_empty() {
            theme::text(
                ui,
                crate::i18n::say(
                    locale,
                    "Spotify has no biography of this artist.",
                    "Spotify no tiene una biografía de este artista.",
                ),
                theme::regular(14.0),
                palette.secondary,
            );
        } else {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&about.biography)
                        .font(theme::regular(14.5))
                        .color(palette.secondary),
                )
                .wrap(),
            );
        }
    };
    if ui.available_width() > 620.0 {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 32.0;
            ui.vertical(|ui| {
                ui.set_width(210.0);
                numbers(app, ui, &palette, about);
            });
            ui.vertical(words);
        });
    } else {
        words(ui);
        ui.add_space(20.0);
        numbers(app, ui, &palette, about);
    }
}

fn numbers(app: &mut App, ui: &mut Ui, palette: &Palette, about: &ArtistAbout) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let number = |ui: &mut Ui, value: String, what: &str| {
        theme::text(ui, value, theme::bold(24.0), palette.text);
        theme::text(ui, what, theme::regular(13.0), palette.secondary);
        ui.add_space(14.0);
    };
    let locale = app.locale;
    if let Some(rank) = about.world_rank {
        number(
            ui,
            format!("#{}", format_count(locale, rank)),
            crate::i18n::say(app.locale, "In the world", "En el mundo"),
        );
    }
    if let Some(followers) = about.followers {
        number(
            ui,
            format_count(locale, followers),
            crate::i18n::say(app.locale, "Followers", "Seguidores"),
        );
    }
    if let Some(count) = about.monthly_listeners {
        number(
            ui,
            format_count(locale, count),
            crate::i18n::say(app.locale, "Monthly listeners", "Oyentes mensuales"),
        );
    }
    if !about.cities.is_empty() {
        theme::text(
            ui,
            crate::i18n::say(app.locale, "Where people listen", "Donde más se escucha"),
            theme::bold(14.0),
            palette.text,
        );
        ui.add_space(6.0);
        for city in &about.cities {
            theme::text(ui, &city.name, theme::medium(13.5), palette.text);
            theme::text(
                ui,
                format!(
                    "{} {}",
                    format_count(locale, city.listeners),
                    crate::i18n::say(locale, "listeners", "oyentes")
                ),
                theme::regular(12.5),
                palette.secondary,
            );
            ui.add_space(7.0);
        }
        ui.add_space(8.0);
    }
    for link in &about.links {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            theme::icon(ui, Icon::ExternalLink, 15.0, palette.secondary);
            if theme::link(ui, &link.name, theme::medium(13.5), palette.text)
                .on_hover_text(&link.url)
                .clicked()
            {
                app.actions.push(Action::OpenUrl(link.url.clone()));
            }
        });
        ui.add_space(5.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_gives_way_to_the_words_and_ends_with_the_page() {
        assert!(veil(0.0, 1.0) < 0.1, "faces stay clear");
        assert!(
            veil(0.5, 0.0) > 0.6,
            "white words read over a white picture"
        );
        for across in [0.0, 0.5, 1.0] {
            assert_eq!(veil(1.0, across), 1.0, "no edge where it ends");
            for row in 1..=20 {
                let [above, below] = [row - 1, row].map(|row| veil(row as f32 / 20.0, across));
                assert!(above <= below);
            }
        }
    }

    #[test]
    fn a_picture_is_shown_whole() {
        let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 450.0));
        assert_eq!(whole((2660, 1330), room), room);
        assert_eq!(whole((300, 600), room).size(), vec2(225.0, 450.0));
        assert_eq!(whole((64, 64), room).size(), vec2(450.0, 450.0));
    }
}

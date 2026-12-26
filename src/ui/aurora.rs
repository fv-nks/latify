//! The moving gradient behind the lyrics: soft patches of the cover's colours
//! that drift slowly and swell with the music. A page's header wears a
//! dimmer one, with slow trails, that melts into the page.
use egui::{Color32, Mesh, Painter, Rect, Shape, epaint::Vertex, pos2};

const PATCHES: usize = 5;
const COLUMNS: usize = 28;
const ROWS: usize = 18;

/// For each patch: how fast it goes around each way, where it starts, and its
/// radius as a share of the view's height.
const PATHS: [[f32; 5]; PATCHES] = [
    [0.90, 0.70, 0.0, 1.3, 0.95],
    [-0.62, 0.83, 2.1, 0.2, 0.80],
    [0.47, -0.58, 4.0, 3.4, 1.05],
    [-0.78, -0.41, 5.2, 5.0, 0.70],
    [0.33, 0.95, 1.1, 2.6, 0.60],
];

/// Follows the loudness whatever the volume is set to.
#[derive(Clone, Copy, Debug, Default)]
struct Ear {
    loudest: f32,
    average: f32,
    /// How much louder than of late it sounds, from 0 to 1.
    pulse: f32,
    /// The overall energy, from 0 to 1.
    energy: f32,
}

impl Ear {
    fn hear(&mut self, level: f32, dt: f32) {
        let ease = |seconds: f32| 1.0 - (-dt / seconds).exp();
        self.loudest = (self.loudest * (-dt / 12.0).exp()).max(level).max(0.02);
        self.average += (level - self.average) * ease(0.7);
        let target = ((level - self.average) / self.loudest * 2.2).clamp(0.0, 1.0);
        // Rises over a few frames rather than at once: a pulse, not a flash.
        let time = if target > self.pulse { 0.06 } else { 0.38 };
        self.pulse += (target - self.pulse) * ease(time);
        self.energy += (self.average / self.loudest - self.energy) * ease(1.5);
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Aurora {
    phase: f32,
    speed: f32,
    colors: Option<[[f32; 3]; PATCHES + 1]>,
    ear: Ear,
    seen: Option<f64>,
}

fn rgb(color: Color32) -> [f32; 3] {
    [color.r(), color.g(), color.b()].map(f32::from)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// `color` richer, and just as light as `luma` whatever the cover was, so that
/// white words read over it. Greys stay grey.
fn tone(color: Color32, luma: f32, turn: f32) -> [f32; 3] {
    let mut hsv = egui::ecolor::HsvaGamma::from(color);
    hsv.h = (hsv.h + turn).rem_euclid(1.0);
    hsv.s = if hsv.s < 0.10 {
        hsv.s * 0.6
    } else {
        (hsv.s * 1.35 + 0.14).min(0.88)
    };
    hsv.v = 1.0;
    let [r, g, b] = rgb(Color32::from(hsv));
    let light = (0.2126 * r + 0.7152 * g + 0.0722 * b).max(1.0);
    let scale = (luma / light).min(175.0 / r.max(g).max(b).max(1.0));
    [r, g, b].map(|c| c * scale)
}

/// The ground and the patches, from the cover's colours.
fn colors(tint: Option<Color32>, palette: &[Color32]) -> [[f32; 3]; PATCHES + 1] {
    let main = tint.unwrap_or(Color32::from_rgb(70, 92, 160));
    // A cover with any colour leaves its greys out.
    let hue = |c: &Color32| crate::images::has_hue([c.r(), c.g(), c.b()]);
    let mut sources: Vec<Color32> = palette.iter().copied().filter(hue).collect();
    if sources.is_empty() {
        sources.push(main);
    }
    let mut out = [tone(sources[0], 20.0, 0.0); PATCHES + 1];
    for (i, out) in out.iter_mut().skip(1).enumerate() {
        // Neighbouring hues, so that a cover of one colour still has depth.
        let turn = [0.0, 0.04, -0.05, 0.07, -0.03][i];
        let luma = [86.0, 70.0, 78.0, 58.0, 92.0][i];
        *out = tone(sources[i % sources.len()], luma, turn);
    }
    out
}

impl Aurora {
    /// Moves on to `now`. Returns whether it is still moving.
    pub(super) fn step(
        &mut self,
        now: f64,
        target: [[f32; 3]; PATCHES + 1],
        level: Option<f32>,
        playing: bool,
    ) -> bool {
        // A long pause, as when the view was closed, is not caught up on.
        let dt = self.seen.map_or(0.0, |seen| (now - seen).clamp(0.0, 0.1)) as f32;
        self.seen = Some(now);
        let mut changing = false;
        let colors = self.colors.get_or_insert(target);
        for (color, target) in colors.iter_mut().zip(target) {
            *color = mix(*color, target, 1.0 - (-dt / 0.6).exp());
            changing |= color.iter().zip(target).any(|(a, b)| (a - b).abs() > 0.6);
        }
        self.ear.hear(level.unwrap_or(0.0), dt);
        let speed = if playing {
            0.16 + 0.22 * self.ear.energy
        } else {
            0.0
        };
        self.speed += (speed - self.speed) * (1.0 - (-dt / 0.8).exp());
        self.phase += dt * (self.speed + if playing { 0.5 * self.ear.pulse } else { 0.0 });
        playing || changing || self.speed > 0.01 || self.ear.pulse > 0.01
    }

    pub(super) fn paint(&self, painter: &Painter, rect: Rect, corner: f32) {
        let Some(colors) = &self.colors else {
            return;
        };
        if rect.width() < 2.0 * corner + 1.0 || rect.height() < 2.0 * corner + 1.0 {
            return;
        }
        painter.add(Shape::mesh(self.mesh(rect, corner, colors)));
    }

    fn mesh(&self, rect: Rect, corner: f32, colors: &[[f32; 3]; PATCHES + 1]) -> Mesh {
        let pulse = self.ear.pulse;
        let aspect = rect.width() / rect.height();
        let patches: [[f32; 3]; PATCHES] = std::array::from_fn(|i| {
            let [x, y, from_x, from_y, radius] = PATHS[i];
            let radius = radius * (0.60 + 0.14 * pulse);
            [
                aspect * (0.5 + 0.46 * (self.phase * x + from_x).sin()),
                0.5 + 0.44 * (self.phase * y + from_y).cos(),
                1.0 / (radius * radius),
            ]
        });
        // Extra rows by the top and bottom edges follow the rounded corners.
        let mut rows: Vec<f32> = (0..=ROWS)
            .map(|row| corner + (rect.height() - 2.0 * corner) * row as f32 / ROWS as f32)
            .collect();
        if corner > 0.0 {
            for step in [0.0, 0.1, 0.3, 0.6] {
                rows.push(corner * step);
                rows.push(rect.height() - corner * step);
            }
            rows.sort_by(f32::total_cmp);
        }
        let mut mesh = Mesh::default();
        mesh.reserve_vertices(rows.len() * (COLUMNS + 1));
        mesh.reserve_triangles(rows.len() * COLUMNS * 2);
        for (row, y) in rows.iter().enumerate() {
            let into = (corner - y.min(rect.height() - y)).max(0.0);
            let inset = corner - (corner * corner - into * into).max(0.0).sqrt();
            for column in 0..=COLUMNS {
                let x = inset + (rect.width() - 2.0 * inset) * column as f32 / COLUMNS as f32;
                let (u, v) = (x / rect.height(), y / rect.height());
                let mut color = colors[0];
                for (i, [cx, cy, sharp]) in patches.iter().enumerate() {
                    let far = ((u - cx).powi(2) + (v - cy).powi(2)) * sharp;
                    color = mix(color, colors[i + 1], 0.88 * (-far).exp());
                }
                let light = 1.0 + 0.15 * pulse;
                let [r, g, b] = color.map(|c| (c * light).round().clamp(0.0, 255.0) as u8);
                mesh.vertices.push(Vertex {
                    pos: pos2(rect.left() + x, rect.top() + y),
                    uv: egui::epaint::WHITE_UV,
                    color: Color32::from_rgb(r, g, b),
                });
                if row > 0 && column > 0 {
                    let at = (row * (COLUMNS + 1) + column) as u32;
                    let above = at - (COLUMNS as u32 + 1);
                    mesh.add_triangle(above - 1, above, at);
                    mesh.add_triangle(above - 1, at, at - 1);
                }
            }
        }
        mesh
    }
}

/// Paints the gradient over `rect` and asks for its next frame while it moves.
pub(super) fn show(app: &mut crate::app::App, ui: &egui::Ui, rect: Rect, corner: f32) {
    let ctx = ui.ctx();
    let playing = app.now_playing().is_some_and(|now| now.playing);
    let palette: Vec<Color32> = app
        .now_playing_palette()
        .unwrap_or_default()
        .iter()
        .map(|&[r, g, b]| Color32::from_rgb(r, g, b))
        .collect();
    let target = colors(app.now_playing_tint(), &palette);
    let id = egui::Id::unique("surco-aurora");
    let mut aurora = ctx.data(|d| d.get_temp::<Aurora>(id)).unwrap_or_default();
    if crate::motion::reduced(ctx) {
        // A still gradient, with the new song's colours at once.
        aurora = Aurora {
            colors: Some(target),
            phase: aurora.phase,
            ..Aurora::default()
        };
    } else {
        // Only this computer's player has a meter to read here.
        let level = (playing && app.targets_own_soloist()).then(|| app.surco_level.level());
        let moving = aurora.step(ctx.input(|i| i.time), target, level, playing);
        if moving {
            // It drifts slowly: half of a fast monitor's rate looks the same.
            let most = if app.screen_hz >= 100 {
                app.screen_hz / 2
            } else {
                60
            };
            let rate = app
                .visualiser_fps()
                .map(|fps| if fps == 0 { most } else { fps.min(most) });
            crate::theme::visualiser_frame(ctx, rate);
        }
    }
    aurora.paint(ui.painter(), rect, corner);
    ctx.data_mut(|d| d.insert_temp(id, aurora));
}

const HEADER_COLUMNS: usize = 48;
const HEADER_ROWS: usize = 26;

/// How long a header keeps moving after its page opens with nothing playing.
const GREETING: f64 = 8.0;

#[derive(Clone, Debug, Default)]
struct Header {
    aurora: Aurora,
    page: String,
    opened: f64,
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `color` eased down as it nears the brightest that grey words still read on.
fn dimmed(color: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = color;
    // The grey with as much light. Averaging the channels as they are stored
    // would take a vivid red for much darker than it shows.
    let grey = (0.2126 * r * r + 0.7152 * g * g + 0.0722 * b * b).sqrt();
    let scale = (1.0 + (grey / 66.0).powi(4)).powf(-0.25);
    color.map(|c| c * scale)
}

/// The patches bent by slow waves into trails, melting into `ground`.
fn header_mesh(aurora: &Aurora, rect: Rect, ground: Color32) -> Option<Mesh> {
    let colors = aurora.colors?;
    let ground = rgb(ground);
    let pulse = aurora.ear.pulse;
    // A header is wide and low, so its patches travel further to show it.
    let time = aurora.phase * 1.5;
    let aspect = rect.width() / rect.height();
    let patches: [[f32; 3]; PATCHES] = std::array::from_fn(|i| {
        let [x, y, from_x, from_y, radius] = PATHS[i];
        let radius = radius * (0.72 + 0.06 * pulse);
        [
            // Spread along the width, each around its own place.
            aspect * ((i as f32 + 0.5) / PATCHES as f32 + 0.20 * (time * x + from_x).sin()),
            0.34 + 0.36 * (time * y + from_y).cos(),
            1.0 / (radius * radius),
        ]
    });
    let mut mesh = Mesh::default();
    mesh.reserve_vertices((HEADER_ROWS + 1) * (HEADER_COLUMNS + 1));
    mesh.reserve_triangles(HEADER_ROWS * HEADER_COLUMNS * 2);
    for row in 0..=HEADER_ROWS {
        let v = row as f32 / HEADER_ROWS as f32;
        for column in 0..=HEADER_COLUMNS {
            let across = column as f32 / HEADER_COLUMNS as f32;
            let u = across * aspect;
            let bent_u = u + 0.22 * (v * 4.2 + time * 0.8).sin();
            let bent_v = v
                + 0.13 * (u * 2.3 - time * 0.9).sin()
                + 0.06 * (u * 4.9 + v * 2.0 + time * 0.6).sin();
            let mut color = colors[0];
            for (i, [cx, cy, sharp]) in patches.iter().enumerate() {
                let far = ((bent_u - cx).powi(2) + 1.5 * (bent_v - cy).powi(2)) * sharp;
                color = mix(color, colors[i + 1], 0.85 * (-far).exp());
            }
            // One broad trail of light crosses it, no edge anywhere.
            let trail = bent_v - 0.42 + 0.16 * (u * 1.4 + time * 0.7).sin();
            let light = 0.74 + 0.42 * (-trail * trail * 38.0).exp() + 0.08 * pulse;
            let fade = smooth((v - 0.40 - 0.06 * (u * 2.0 + time * 0.8).sin()) / 0.54);
            let color = mix(dimmed(color.map(|c| c * light)), ground, fade);
            let [r, g, b] = color.map(|c| c.round().clamp(0.0, 255.0) as u8);
            mesh.vertices.push(Vertex {
                pos: pos2(
                    rect.left() + across * rect.width(),
                    rect.top() + v * rect.height(),
                ),
                uv: egui::epaint::WHITE_UV,
                color: Color32::from_rgb(r, g, b),
            });
            if row > 0 && column > 0 {
                let at = (row * (HEADER_COLUMNS + 1) + column) as u32;
                let above = at - (HEADER_COLUMNS as u32 + 1);
                mesh.add_triangle(above - 1, above, at);
                mesh.add_triangle(above - 1, at, at - 1);
            }
        }
    }
    Some(mesh)
}

/// Paints the open page's header over `rect` and asks for its next frame
/// while it moves and shows inside `panel`.
pub(super) fn header(
    app: &crate::app::App,
    ui: &egui::Ui,
    rect: Rect,
    panel: Rect,
    tint: Color32,
    image: Option<&str>,
) {
    if !rect.is_positive() || !rect.intersects(panel) {
        return;
    }
    let ctx = ui.ctx();
    let palette: Vec<Color32> = image
        .and_then(|url| app.palette_for(url))
        .unwrap_or_default()
        .iter()
        .map(|&[r, g, b]| Color32::from_rgb(r, g, b))
        .collect();
    let target = colors(Some(tint), &palette);
    let id = egui::Id::unique("surco-header");
    let mut header = ctx.data(|d| d.get_temp::<Header>(id)).unwrap_or_default();
    let now = ctx.input(|i| i.time);
    let page = app.page().encode();
    if header.page != page {
        header.page = page;
        header.opened = now;
    }
    if crate::motion::reduced(ctx) {
        header.aurora = Aurora {
            colors: Some(target),
            phase: header.aurora.phase,
            ..Aurora::default()
        };
    } else {
        let playing = app.now_playing().is_some_and(|now| now.playing);
        let level = (playing && app.targets_own_soloist()).then(|| app.surco_level.level());
        let moves = playing || now - header.opened < GREETING;
        if header.aurora.step(now, target, level, moves) {
            // The whole page is drawn again with it, so no more than smooth.
            let most = if app.screen_hz >= 100 {
                app.screen_hz / 2
            } else {
                60
            };
            let rate = app
                .visualiser_fps()
                .map(|fps| if fps == 0 { most } else { fps.min(most) });
            crate::theme::visualiser_frame(ctx, rate);
        }
    }
    if let Some(mesh) = header_mesh(&header.aurora, rect, app.palette.window) {
        ui.painter().add(Shape::mesh(mesh));
    }
    ctx.data_mut(|d| d.insert_temp(id, header));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the volume, a beat stands out, and steady sound calms down.
    #[test]
    fn beats_show_at_any_volume_and_steady_sound_rests() {
        for volume in [1.0, 0.05] {
            let mut ear = Ear::default();
            for _ in 0..400 {
                ear.hear(0.3 * volume, 1.0 / 72.0);
            }
            assert!(ear.pulse < 0.05, "{ear:?}");
            for _ in 0..8 {
                ear.hear(0.9 * volume, 1.0 / 72.0);
            }
            assert!(ear.pulse > 0.5, "{ear:?}");
        }
    }

    /// Paused music lets it come to rest, so an idle window draws nothing.
    #[test]
    fn it_comes_to_rest_when_paused() {
        let target = colors(None, &[]);
        let mut aurora = Aurora::default();
        for frame in 0..100 {
            assert!(aurora.step(f64::from(frame) / 72.0, target, Some(0.5), true));
        }
        let moving = (100..1_200)
            .filter(|frame| aurora.step(f64::from(*frame) / 72.0, target, None, false))
            .count();
        assert!(moving < 500, "{moving}");
    }

    /// Words are white: no cover, however pale or vivid, gets too light.
    #[test]
    fn white_words_read_over_every_point() {
        for cover in [
            Color32::WHITE,
            Color32::YELLOW,
            Color32::RED,
            Color32::BLUE,
            Color32::from_rgb(250, 240, 200),
            Color32::BLACK,
        ] {
            let target = colors(Some(cover), &[cover]);
            let aurora = Aurora {
                ear: Ear {
                    pulse: 1.0,
                    ..Ear::default()
                },
                ..Aurora::default()
            };
            let rect = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1474.0, 824.0));
            let mesh = aurora.mesh(rect, 8.0, &target);
            assert!(mesh.is_valid());
            for vertex in &mesh.vertices {
                assert!(rect.contains(vertex.pos));
                let linear = egui::Rgba::from(vertex.color);
                let light = 0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b();
                assert!(1.05 / (light + 0.05) > 4.5, "{cover:?}: {:?}", vertex.color);
            }
        }
    }

    /// The header's grey details read over it at any moment, and its last
    /// row is the page itself, so no line shows where it ends.
    #[test]
    fn a_header_keeps_its_details_readable_and_melts_into_the_page() {
        let light = |color: Color32| {
            let linear = egui::Rgba::from(color);
            0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
        };
        let ground = Color32::from_rgb(18, 18, 18);
        let details = light(Color32::from_gray(179)) + 0.05;
        let rect = Rect::from_min_size(pos2(250.0, 60.0), egui::vec2(1160.0, 340.0));
        for cover in [
            Color32::WHITE,
            Color32::YELLOW,
            Color32::RED,
            Color32::BLUE,
            Color32::GRAY,
            Color32::BLACK,
        ] {
            for phase in 0..60 {
                let aurora = Aurora {
                    phase: phase as f32 * 0.7,
                    colors: Some(colors(Some(cover), &[cover])),
                    ear: Ear {
                        pulse: 1.0,
                        ..Ear::default()
                    },
                    ..Aurora::default()
                };
                let mesh = header_mesh(&aurora, rect, ground).unwrap();
                assert!(mesh.is_valid());
                for vertex in &mesh.vertices {
                    assert!(rect.contains(vertex.pos));
                    let contrast = details / (light(vertex.color) + 0.05);
                    assert!(contrast > 4.5, "{cover:?}: {contrast}");
                    if vertex.pos.y == rect.bottom() {
                        assert_eq!(vertex.color, ground);
                    }
                }
            }
        }
    }
}

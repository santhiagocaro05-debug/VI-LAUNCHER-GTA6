//! Componentes visuales: fondo con brillos, vidrio, píldoras y pasos.

use eframe::egui::{self, Color32, CornerRadius, Margin, Response, RichText, Stroke, Ui};

use crate::theme::{
    self, white, ACCENT, ACCENT_DOWN, ACCENT_EDGE, ACCENT_HOVER, ACCENT_TINT, BG, DIM, FAIL, FAINT,
    FOCUS, GLASS, HAIRLINE, OK, ON_ACCENT, RADIUS, STROKE, TEXT, TOP_EDGE, WARN,
};

// ------------------------------------------------------------------ fondo

/// Estado que reflejan los brillos del fondo.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    /// Sin carpeta del juego.
    Idle,
    /// Hay juego pero falta instalar el port.
    Pending,
    /// Un trabajo en marcha; `progress` va de 0 a 1.
    Busy { progress: f32 },
    /// Todo listo para jugar.
    Ready,
    /// El último trabajo falló.
    Error,
}

/// Mancha de luz elíptica con caída suave hacia transparente.
fn blob(painter: &egui::Painter, center: egui::Pos2, radius: egui::Vec2, color: Color32) {
    const STOPS: [(f32, f32); 6] = [
        (0.0, 1.0),
        (0.2, 0.82),
        (0.45, 0.45),
        (0.68, 0.18),
        (0.86, 0.05),
        (1.0, 0.0),
    ];
    const STEPS: u32 = 72;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    for &(t, a) in &STOPS[1..] {
        let c = color.gamma_multiply(a);
        for i in 0..STEPS {
            let ang = i as f32 / STEPS as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(
                center + egui::vec2(ang.cos() * radius.x * t, ang.sin() * radius.y * t),
                c,
            );
        }
    }
    for i in 0..STEPS {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % STEPS);
    }
    for ring in 0..(STOPS.len() as u32 - 2) {
        let a0 = 1 + ring * STEPS;
        let b0 = a0 + STEPS;
        for i in 0..STEPS {
            let j = (i + 1) % STEPS;
            mesh.add_triangle(a0 + i, b0 + i, b0 + j);
            mesh.add_triangle(a0 + i, b0 + j, a0 + j);
        }
    }
    painter.add(mesh);
}

/// Fondo de la ventana: ciruela oscura con brillos rosa y azul difuminados.
/// Su intensidad y color siguen el estado del port; solo
/// se mueve mientras hay un trabajo.
pub fn backdrop(painter: &egui::Painter, rect: egui::Rect, mood: Mood, time: f64) {
    painter.rect_filled(rect, CornerRadius::ZERO, BG);
    let span = rect.width().max(rect.height());
    let top_left = rect.left_top() + egui::vec2(rect.width() * 0.04, 0.0);
    let bottom_right = rect.right_bottom();
    let circle = |r: f32| egui::vec2(span * r, span * r);

    // El azul cielo y el rosa pétalo se mezclan detrás de las superficies de
    // vidrio; el brillo rosa sigue el trabajo en curso.
    let bottom_left = rect.left_bottom() + egui::vec2(rect.width() * 0.25, 0.0);
    match mood {
        Mood::Idle => {
            blob(
                painter,
                top_left,
                circle(0.46),
                theme::OCEAN.gamma_multiply(0.28),
            );
            blob(
                painter,
                bottom_right,
                circle(0.38),
                theme::SUNSET.gamma_multiply(0.08),
            );
        }
        Mood::Pending => {
            blob(
                painter,
                top_left,
                circle(0.50),
                theme::OCEAN.gamma_multiply(0.30),
            );
            blob(
                painter,
                top_left + egui::vec2(span * 0.12, span * 0.04),
                circle(0.34),
                theme::VIOLET.gamma_multiply(0.30),
            );
            blob(
                painter,
                bottom_right,
                circle(0.42),
                theme::SUNSET.gamma_multiply(0.16),
            );
        }
        Mood::Ready => {
            blob(
                painter,
                top_left,
                circle(0.50),
                theme::OCEAN.gamma_multiply(0.36),
            );
            blob(
                painter,
                top_left + egui::vec2(span * 0.14, span * 0.05),
                circle(0.36),
                theme::VIOLET.gamma_multiply(0.34),
            );
            blob(
                painter,
                bottom_right,
                circle(0.46),
                theme::SUNSET.gamma_multiply(0.24),
            );
            blob(
                painter,
                bottom_left,
                circle(0.30),
                theme::CORAL.gamma_multiply(0.07),
            );
        }
        Mood::Busy { progress } => {
            let p = progress.clamp(0.0, 1.0);
            let drift = (time * 0.7).sin() as f32;
            blob(
                painter,
                top_left,
                circle(0.48),
                theme::OCEAN.gamma_multiply(0.30),
            );
            blob(
                painter,
                top_left + egui::vec2(span * 0.12, span * 0.04),
                circle(0.34),
                theme::VIOLET.gamma_multiply(0.28),
            );
            // Lo hecho enciende el atardecer; el magenta recorre la parte de
            // arriba al ritmo del avance.
            blob(
                painter,
                bottom_right,
                circle(0.34 + 0.12 * p),
                theme::SUNSET.gamma_multiply(0.08 + 0.20 * p),
            );
            blob(
                painter,
                rect.left_top()
                    + egui::vec2(
                        rect.width() * (0.12 + 0.76 * p),
                        rect.height() * 0.02 * drift,
                    ),
                circle(0.26),
                theme::MAGENTA.gamma_multiply(0.24),
            );
        }
        Mood::Error => {
            blob(
                painter,
                top_left,
                circle(0.44),
                theme::CORAL.gamma_multiply(0.24),
            );
            blob(
                painter,
                bottom_right,
                circle(0.46),
                theme::AMBER.gamma_multiply(0.24),
            );
        }
    }
    draw_stars(painter, rect, time);
}

fn draw_stars(painter: &egui::Painter, rect: egui::Rect, time: f64) {
    let width = rect.width().max(1.0);
    let height = rect.height().max(1.0);
    let time = time as f32;
    for index in 0..36_u32 {
        let seed = index as f32 + 1.0;
        let phase = seed * 2.17;
        let x = ((seed * 0.754_877_7).fract() * width
            + (time * 0.16 + phase).sin() * 8.0
            + time * (0.25 + (seed * 0.37).fract()) * 4.0)
            .rem_euclid(width);
        let speed = 0.3 + (seed * 0.618_034).fract() * 0.75;
        let y = ((seed * 0.569_840_3 + 0.31).fract() * height + (time * 0.35 + phase).sin() * 6.0
            - time * speed * 7.0)
            .rem_euclid(height);
        let twinkle = (time * (0.8 + (seed * 0.29).fract() * 1.6) + phase).sin() * 0.5 + 0.5;
        let radius = 0.65 + (seed * 0.414_214).fract() * 1.1;
        let alpha = 0.08 + twinkle * 0.28;
        let tint = match index % 3 {
            0 => theme::OCEAN,
            1 => theme::CORAL,
            _ => Color32::WHITE,
        }
        .gamma_multiply(alpha);
        let center = rect.min + egui::vec2(x, y);
        painter.circle_filled(center, radius, tint);
        if index % 6 == 0 {
            painter.line_segment(
                [
                    center - egui::vec2(radius * 2.3, 0.0),
                    center + egui::vec2(radius * 2.3, 0.0),
                ],
                Stroke::new(0.65_f32, tint),
            );
            painter.line_segment(
                [
                    center - egui::vec2(0.0, radius * 2.3),
                    center + egui::vec2(0.0, radius * 2.3),
                ],
                Stroke::new(0.65_f32, tint),
            );
        }
    }
}

// --------------------------------------------------------------- vidrio

fn glass_frame(fill: Color32, edge: Color32, pad: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, edge))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::same(pad))
        .shadow(theme::shadow(4, 20, 70))
}

/// Brillo fino en el borde superior del vidrio.
fn top_edge(ui: &Ui, rect: egui::Rect) {
    let r = RADIUS as f32;
    ui.painter().hline(
        (rect.left() + r)..=(rect.right() - r),
        rect.top() + 1.0,
        Stroke::new(1.0_f32, TOP_EDGE),
    );
    ui.painter().hline(
        (rect.left() + r + 8.0)..=(rect.left() + rect.width() * 0.38),
        rect.top() + 1.0,
        Stroke::new(1.0_f32, white(0x9a)),
    );
}

/// Panel de vidrio: tinte claro sobre el fondo, borde fino y un borde
/// superior más brillante.
pub fn glass<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    glass_with(ui, GLASS, STROKE, 24, add)
}

/// Panel de vidrio con tinte y borde propios (p. ej. rojo para un fallo).
pub fn glass_with<R>(
    ui: &mut Ui,
    fill: Color32,
    edge: Color32,
    pad: i8,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let out = glass_frame(fill, edge, pad).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add(ui)
    });
    top_edge(ui, out.response.rect);
    out.inner
}

/// Marco de vidrio sin el borde superior brillante, para paneles que llenan
/// el alto (registro).
pub fn sheet_frame() -> egui::Frame {
    glass_frame(GLASS, STROKE, 20)
}

/// Nota pequeña y atenuada.
pub fn nota(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(theme::NOTE + 0.5).color(DIM)).wrap());
}

/// Título de sección y su panel. Más aire encima del título que debajo.
pub fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    let progress =
        ui.ctx()
            .animate_bool_with_time(ui.id().with(("section-heading", title)), true, 0.24);
    ui.add_space(12.0 + (1.0 - progress) * 4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(
            theme::icon(theme::ICON_DOT, 10.0)
                .color(ACCENT_HOVER.gamma_multiply(0.45 + progress * 0.55)),
        );
        ui.label(
            theme::strong(title, theme::SECTION).color(TEXT.gamma_multiply(0.78 + progress * 0.22)),
        );
    });
    ui.add_space(5.0);
    glass(ui, add);
}

/// Cabecera de pantalla: título y una frase.
pub fn page_header(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.add_space(10.0);
    ui.label(theme::strong(title, theme::TITLE).color(TEXT));
    if !subtitle.is_empty() {
        ui.add(egui::Label::new(RichText::new(subtitle).size(theme::BODY).color(DIM)).wrap());
    }
    ui.add_space(12.0);
}

/// Línea fina horizontal a todo el ancho disponible.
pub fn hairline(ui: &mut Ui) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, HAIRLINE),
    );
}

/// Columna centrada de ancho máximo `max`, como el contenido del recomp.
pub fn centered<R>(ui: &mut Ui, max: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let avail = ui.available_width();
    let width = max.min(avail - 48.0).max(320.0);
    let pad = ((avail - width) / 2.0).max(0.0);
    ui.horizontal_top(|ui| {
        ui.add_space(pad);
        ui.allocate_ui_with_layout(
            egui::vec2(width, ui.available_height()),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(width);
                add(ui)
            },
        )
        .inner
    })
    .inner
}

// ------------------------------------------------------------------- estados

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ok,
    Warn,
    Fail,
    Info,
    /// Lo que está en marcha ahora mismo.
    Active,
}

impl Kind {
    pub fn color(self) -> Color32 {
        match self {
            Kind::Ok => OK,
            Kind::Warn => WARN,
            Kind::Fail => FAIL,
            Kind::Info => DIM,
            Kind::Active => ACCENT_HOVER,
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Kind::Ok => theme::ICON_CHECK,
            Kind::Warn => theme::ICON_WARN,
            Kind::Fail => theme::ICON_ERROR,
            Kind::Info => theme::ICON_INFO,
            Kind::Active => theme::ICON_LOADER,
        }
    }
}

/// Etiqueta compacta de estado, en forma de píldora.
pub fn chip(ui: &mut Ui, kind: Kind, text: &str) {
    let color = kind.color();
    egui::Frame::new()
        .fill(color.gamma_multiply(0.14))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(11, 4))
        .show(ui, |ui| {
            ui.label(theme::mid(text, theme::NOTE).color(color));
        });
}

/// Estado de un paso de la instalación.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Done,
    Running,
    Failed,
    Pending,
}

/// Pastilla de paso: hecho en verde, el actual en lavanda, el resto tenue.
pub fn step_chip(ui: &mut Ui, state: StepState, label: &str) {
    let (fill, edge, icon, icon_color, text_color) = match state {
        StepState::Done => (
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
            theme::ICON_CHECK,
            OK,
            TEXT,
        ),
        StepState::Running => (
            ACCENT_TINT,
            ACCENT_EDGE,
            theme::ICON_LOADER,
            ACCENT_HOVER,
            TEXT,
        ),
        StepState::Failed => (
            FAIL.gamma_multiply(0.12),
            FAIL.gamma_multiply(0.5),
            theme::ICON_ERROR,
            FAIL,
            TEXT,
        ),
        StepState::Pending => (
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
            theme::ICON_DOT,
            FAINT,
            FAINT,
        ),
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, edge))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(11, 5))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.horizontal(|ui| {
                let size = if state == StepState::Pending {
                    8.0
                } else {
                    15.0
                };
                ui.label(theme::icon(icon, size).color(icon_color));
                let text = if state == StepState::Running {
                    theme::strong(label, theme::NOTE)
                } else {
                    theme::mid(label, theme::NOTE)
                };
                ui.label(text.color(text_color));
            });
        });
}

/// Barra de progreso: pista de vidrio y relleno de color.
pub fn progress_bar(ui: &mut Ui, fraction: f32, color: Color32) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 10.0), egui::Sense::hover());
    let r = CornerRadius::same(5);
    ui.painter().rect_filled(rect, r, white(0x1a));
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let w = (rect.width() * f).max(rect.height());
        let fill = egui::Rect::from_min_size(rect.min, egui::vec2(w, rect.height()));
        ui.painter().rect_filled(fill, r, color);
    }
}

/// Aviso en línea: icono + texto, en el color de su gravedad.
pub fn notice(ui: &mut Ui, kind: Kind, text: &str) {
    let color = kind.color();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(theme::icon(kind.icon(), 16.0).color(color));
        ui.add(egui::Label::new(RichText::new(text).size(theme::NOTE + 0.5).color(color)).wrap());
    });
}

/// Insignia redonda del estado (en lugar de una mascota): un círculo tintado
/// con el icono de lo que toca hacer, o un arco girando si hay trabajo.
pub fn status_badge(ui: &mut Ui, size: f32, mood: Mood) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let (tint, icon) = match mood {
        Mood::Idle => (ACCENT, theme::ICON_FOLDER),
        Mood::Pending => (ACCENT, theme::ICON_DOWNLOAD),
        Mood::Ready => (ACCENT, theme::ICON_PLAY),
        Mood::Busy { .. } => (ACCENT, ""),
        Mood::Error => (FAIL, theme::ICON_WARN),
    };
    let painter = ui.painter();
    painter.circle(
        rect.center(),
        size / 2.0,
        tint.gamma_multiply(0.16),
        Stroke::new(1.0_f32, tint.gamma_multiply(0.5)),
    );
    if icon.is_empty() {
        let t = ui.input(|i| i.time) as f32;
        let r = size * 0.24;
        let start = t * 4.0;
        let points: Vec<egui::Pos2> = (0..=24)
            .map(|i| {
                let a = start + i as f32 / 24.0 * std::f32::consts::PI * 1.4;
                rect.center() + r * egui::vec2(a.cos(), a.sin())
            })
            .collect();
        painter.add(egui::Shape::line(
            points,
            Stroke::new(4.0_f32, ACCENT_HOVER),
        ));
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon,
            egui::FontId::proportional(size * 0.42),
            tint,
        );
    }
}

// ------------------------------------------------------------------- datos

/// Fila de cifras separadas por líneas finas.
pub fn stats_row(ui: &mut Ui, items: &[(String, &str, String)]) {
    let avail = ui.available_width();
    let cols = if avail >= 520.0 {
        items.len().max(1)
    } else {
        2
    };
    let gap = 20.0;
    let width = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
    for row in items.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, (value, label, hint)) in row.iter().enumerate() {
                if i > 0 {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(gap, 62.0), egui::Sense::hover());
                    ui.painter().vline(
                        rect.center().x - gap / 2.0 + 0.5,
                        rect.y_range(),
                        Stroke::new(1.0_f32, HAIRLINE),
                    );
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 62.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let accent =
                                [theme::OCEAN, theme::VIOLET, theme::CORAL, theme::OK][i % 4];
                            ui.label(theme::icon(theme::ICON_DOT, 9.0).color(accent));
                            ui.add(
                                egui::Label::new(theme::mid(*label, theme::NOTE).color(FAINT))
                                    .truncate(),
                            );
                        });
                        ui.add(
                            egui::Label::new(theme::strong(value.as_str(), 22.0).color(TEXT))
                                .truncate(),
                        );
                        if !hint.is_empty() {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(hint.as_str()).size(theme::NOTE).color(FAINT),
                                )
                                .truncate(),
                            );
                        }
                    },
                );
            }
        });
    }
}

/// Fila de estado: clave a la izquierda, contenido a la derecha y línea fina.
pub fn info_row(ui: &mut Ui, label: &str, right: impl FnOnce(&mut Ui)) {
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.set_min_height(34.0);
        ui.label(RichText::new(label).size(theme::BODY).color(DIM));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
    });
    ui.add_space(2.0);
    hairline(ui);
}

/// Barra de cabecera: contenido a la izquierda y acciones a la derecha (se
/// añaden de derecha a izquierda). Si no caben en una fila, las acciones bajan
/// a una segunda fila en vez de pisar lo de la izquierda. Los anchos se miden
/// al pintar y se usan en el fotograma siguiente.
pub fn toolbar(
    ui: &mut Ui,
    id_salt: &str,
    left: impl FnOnce(&mut Ui),
    actions: impl FnOnce(&mut Ui),
) {
    const GAP: f32 = 16.0;
    let id = ui.id().with(("toolbar", id_salt));
    let (left_w, actions_w): (f32, f32) = ui.data(|d| d.get_temp(id)).unwrap_or((0.0, 0.0));
    let fits = left_w + GAP + actions_w <= ui.available_width();
    let right = egui::Layout::right_to_left(egui::Align::Center);

    let (left_now, actions_now) = if fits {
        ui.horizontal(|ui| {
            let left_now = ui.horizontal(left).response.rect.width();
            let actions_now = ui.with_layout(right, actions).response.rect.width();
            (left_now, actions_now)
        })
        .inner
    } else {
        let left_now = ui.horizontal_wrapped(left).response.rect.width();
        ui.add_space(4.0);
        let actions_now = ui
            .horizontal(|ui| ui.with_layout(right, actions).response.rect.width())
            .inner;
        (left_now, actions_now)
    };

    if (left_now - left_w).abs() > 0.5 || (actions_now - actions_w).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, (left_now, actions_now)));
        ui.ctx().request_repaint();
    }
}

/// Registro en monoespaciada que solo pinta las filas visibles. La altura de
/// fila y el espacio entre filas son los mismos al medir y al pintar; si no,
/// el desplazamiento cree que hay más contenido del que se dibuja y queda un
/// hueco al final.
pub fn mono_log<S: AsRef<str>>(
    ui: &mut Ui,
    area: egui::ScrollArea,
    lines: &[S],
    color: impl Fn(&str) -> Color32,
) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let row_h = ui.text_style_height(&egui::TextStyle::Monospace);
        area.show_rows(ui, row_h, lines.len(), |ui, range| {
            for line in &lines[range] {
                let line = line.as_ref();
                ui.add(
                    egui::Label::new(
                        RichText::new(line)
                            .monospace()
                            .size(theme::MONO)
                            .color(color(line)),
                    )
                    .extend(),
                );
            }
        });
    });
}

/// Fila de acción: título y explicación a la izquierda, controles a la derecha.
pub fn action_row(ui: &mut Ui, title: &str, note: &str, controls: impl FnOnce(&mut Ui)) {
    ui.add_space(12.0);
    ui.horizontal_top(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            controls(ui);
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(theme::strong(title, theme::BODY).color(TEXT));
                if !note.is_empty() {
                    ui.add(
                        egui::Label::new(RichText::new(note).size(theme::NOTE).color(DIM)).wrap(),
                    );
                }
            });
        });
    });
    ui.add_space(12.0);
}

/// Fila de ajuste: etiqueta y ayuda a la izquierda, control a la derecha.
pub fn setting_row<R>(ui: &mut Ui, label: &str, help: &str, control: impl FnOnce(&mut Ui) -> R) {
    ui.add_space(6.0);
    ui.horizontal_top(|ui| {
        let label_w = (ui.available_width() * 0.42).clamp(180.0, 260.0);
        ui.allocate_ui_with_layout(
            egui::vec2(label_w, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_width(label_w);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(theme::mid(label, theme::BODY).color(TEXT));
                if !help.is_empty() {
                    ui.add(
                        egui::Label::new(RichText::new(help).size(theme::NOTE).color(FAINT)).wrap(),
                    );
                }
            },
        );
        ui.add_space(12.0);
        ui.vertical(|ui| {
            control(ui);
        });
    });
    ui.add_space(6.0);
}

// ------------------------------------------------------------------ botones

fn focus_ring(ui: &Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(4.0),
            CornerRadius::same(255),
            Stroke::new(2.0_f32, FOCUS),
            egui::StrokeKind::Outside,
        );
    }
}

fn animated_glow(ui: &Ui, response: &Response, color: Color32, radius: CornerRadius) {
    let hover =
        ui.ctx()
            .animate_bool_with_time(response.id.with("soft-glow"), response.hovered(), 0.18);
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("press-glow"),
        response.is_pointer_button_down_on(),
        0.10,
    );
    let strength = hover.max(press * 0.75);
    if strength <= 0.01 {
        return;
    }
    let painter = ui.painter();
    for (spread, alpha) in [(7.0, 0.045), (4.0, 0.09), (2.0, 0.16)] {
        painter.rect_stroke(
            response.rect.expand(spread * strength),
            radius,
            Stroke::new(1.0_f32, color.gamma_multiply(alpha * strength)),
            egui::StrokeKind::Outside,
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PillKind {
    Primary,
    Quiet,
    Danger,
}

fn pill(ui: &mut Ui, text: &str, big: bool, kind: PillKind) -> Response {
    let enabled = ui.is_enabled();
    let id = ui.next_auto_id();
    let state = ui.ctx().read_response(id);
    let hovered = state.as_ref().is_some_and(|r| r.hovered());
    let down = state
        .as_ref()
        .is_some_and(|r| r.is_pointer_button_down_on());
    let (fill, ink, edge) = if !enabled {
        (white(0x1a), FAINT, Stroke::NONE)
    } else {
        match kind {
            PillKind::Primary => (
                if down {
                    ACCENT_DOWN
                } else if hovered {
                    ACCENT_HOVER
                } else {
                    ACCENT
                },
                ON_ACCENT,
                Stroke::NONE,
            ),
            PillKind::Danger => (
                FAIL.gamma_multiply(if hovered { 0.16 } else { 0.10 }),
                FAIL,
                Stroke::new(1.0_f32, FAIL.gamma_multiply(0.45)),
            ),
            PillKind::Quiet => (
                white(if down {
                    0x2e
                } else if hovered {
                    0x24
                } else {
                    0x14
                }),
                TEXT,
                Stroke::new(1.0_f32, STROKE),
            ),
        }
    };
    let size = if big { 17.0 } else { 14.5 };
    let label = if kind == PillKind::Primary {
        theme::strong(text, size)
    } else {
        theme::mid(text, size)
    };
    let response = ui.add(
        egui::Button::new(label.color(ink))
            .fill(fill)
            .stroke(edge)
            .corner_radius(CornerRadius::same(255))
            .min_size(egui::vec2(0.0, if big { 54.0 } else { 40.0 })),
    );
    animated_glow(
        ui,
        &response,
        if kind == PillKind::Danger {
            FAIL
        } else {
            ACCENT_HOVER
        },
        CornerRadius::same(255),
    );
    focus_ring(ui, &response);
    response
}

/// Píldora principal (lavanda): una por pantalla.
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    pill(ui, text, false, PillKind::Primary)
}

/// Píldora principal grande, para Jugar / Instalar.
pub fn primary_big(ui: &mut Ui, text: &str) -> Response {
    let pad = ui.spacing().button_padding;
    ui.spacing_mut().button_padding = egui::vec2(30.0, pad.y);
    let r = pill(ui, text, true, PillKind::Primary);
    ui.spacing_mut().button_padding = pad;
    r
}

/// Píldora discreta de vidrio.
pub fn secondary(ui: &mut Ui, text: &str) -> Response {
    pill(ui, text, false, PillKind::Quiet)
}

/// Píldora de acción destructiva.
pub fn danger(ui: &mut Ui, text: &str) -> Response {
    pill(ui, text, false, PillKind::Danger)
}

/// Enlace de texto discreto (subrayado al pasar el puntero).
pub fn text_link(ui: &mut Ui, text: &str) -> Response {
    let id = ui.next_auto_id();
    let hovered = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
    let mut rich = theme::mid(text, theme::NOTE + 0.5).color(if hovered { TEXT } else { DIM });
    if hovered {
        rich = rich.underline();
    }
    let response = ui.add(egui::Label::new(rich).sense(egui::Sense::click()));
    focus_ring(ui, &response);
    response
}

/// Interruptor en vez de casilla, como en el recomp. La respuesta lleva
/// `changed()` cuando cambia.
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let size = egui::vec2(40.0, 22.0);
    let enabled = ui.is_enabled();
    let response = ui
        .horizontal(|ui| {
            let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
            if response.clicked() {
                *on = !*on;
                response.mark_changed();
            }
            if !label.is_empty() {
                let text = ui.add(
                    egui::Label::new(RichText::new(label).size(theme::BODY).color(if enabled {
                        TEXT
                    } else {
                        FAINT
                    }))
                    .sense(egui::Sense::click()),
                );
                if text.clicked() {
                    *on = !*on;
                    response.mark_changed();
                }
            }
            let t = ui.ctx().animate_bool_with_time(response.id, *on, 0.12);
            let track = if !enabled {
                white(0x14)
            } else if *on {
                ACCENT
            } else {
                white(0x24)
            };
            let painter = ui.painter();
            painter.rect(
                rect,
                CornerRadius::same(255),
                track,
                Stroke::new(1.0_f32, if *on { Color32::TRANSPARENT } else { STROKE }),
                egui::StrokeKind::Inside,
            );
            let x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
            painter.circle_filled(
                egui::pos2(x, rect.center().y),
                8.0,
                if *on { ON_ACCENT } else { DIM },
            );
            if response.has_focus() {
                painter.rect_stroke(
                    rect.expand(3.0),
                    CornerRadius::same(255),
                    Stroke::new(2.0_f32, FOCUS),
                    egui::StrokeKind::Outside,
                );
            }
            response
        })
        .inner;
    let value = *on;
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, value, label)
    });
    response
}

// ---------------------------------------------------------------- navegación

/// Fondo de los paneles fijos (cabecera y barra de estado).
pub fn panel_frame(fill: Color32, margin: Margin) -> egui::Frame {
    egui::Frame::new().fill(fill).inner_margin(margin)
}

/// Botón de navegación de la barra lateral.
pub fn sidebar_button(ui: &mut Ui, selected: bool, icon: &str, label: &str) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::click());
    let active = ui
        .ctx()
        .animate_bool_with_time(response.id.with("active"), selected, 0.20);
    let painter = ui.painter();
    animated_glow(ui, &response, ACCENT_HOVER, CornerRadius::same(14));
    let fill = ACCENT_TINT.gamma_multiply(active.max(response.hovered() as u8 as f32 * 0.18));
    painter.rect_filled(rect, CornerRadius::same(11), fill);
    if active > 0.01 {
        painter.rect_filled(
            egui::Rect::from_min_max(
                rect.left_top() + egui::vec2(1.0, 9.0),
                rect.left_bottom() + egui::vec2(4.0, -9.0),
            ),
            CornerRadius::same(2),
            ACCENT.gamma_multiply(active),
        );
    }
    let color = if selected || response.hovered() {
        TEXT
    } else {
        DIM
    };
    let icon_pos = egui::pos2(rect.left() + 18.0, rect.center().y);
    painter.text(
        icon_pos,
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(16.0),
        if selected { ACCENT_HOVER } else { FAINT },
    );
    if !label.is_empty() {
        painter.text(
            egui::pos2(rect.left() + 36.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::new(
                13.5,
                if selected {
                    theme::semibold()
                } else {
                    theme::medium()
                },
            ),
            color,
        );
    }
    focus_ring(ui, &response);
    response
}

/// Marca: «VIctory» en SemiBold y «xmem» en Medium atenuado.
pub fn wordmark(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.label(theme::strong("VI LAUNCHER", 17.0).color(TEXT));
        ui.label(theme::mid("Nexus Studios", 12.0).color(DIM));
    });
}

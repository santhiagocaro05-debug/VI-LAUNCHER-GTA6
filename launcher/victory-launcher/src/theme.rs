//! Paleta, tipografía, iconos y estilos globales.
//!
//! Mismo lenguaje que el instalador del recompilador (fondo negro con dos
//! brillos, paneles de vidrio, botones píldora), con los colores propios de
//! VIctory: brillo violeta arriba, turquesa abajo y acción en lavanda. Los
//! brillos reflejan el estado del port.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle,
};
use std::sync::Arc;

/// Blanco con transparencia (premultiplicado), para el vidrio.
pub const fn white(alpha: u8) -> Color32 {
    Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha)
}

// Fondo y vidrio.
pub const BG: Color32 = Color32::from_rgb(0x16, 0x12, 0x1d);
pub const GLASS: Color32 = Color32::from_rgba_premultiplied(0x35, 0x30, 0x45, 0x55);
pub const STROKE: Color32 = white(0x3a);
pub const TOP_EDGE: Color32 = white(0x70);
pub const HAIRLINE: Color32 = white(0x25);
/// Cuerpo opaco de menús y listas desplegables.
pub const POPUP: Color32 = Color32::from_rgb(0x24, 0x1d, 0x2e);

// Texto (blanco cálido).
pub const TEXT: Color32 = Color32::from_rgb(0xf7, 0xf0, 0xf4);
pub const DIM: Color32 = Color32::from_rgb(0xcc, 0xbf, 0xcc);
pub const FAINT: Color32 = Color32::from_rgb(0xab, 0x9f, 0xb0);

// Paleta rosa pétalo y azul cielo.
pub const OCEAN: Color32 = Color32::from_rgb(0x9c, 0xd9, 0xff);
pub const VIOLET: Color32 = Color32::from_rgb(0xbc, 0xb0, 0xff);
pub const MAGENTA: Color32 = Color32::from_rgb(0xf2, 0x95, 0xc8);
pub const CORAL: Color32 = Color32::from_rgb(0xff, 0x88, 0xb5);
pub const SUNSET: Color32 = Color32::from_rgb(0xff, 0xb6, 0xc6);
pub const AMBER: Color32 = Color32::from_rgb(0xff, 0xa9, 0x48);

// Acción: rosa pétalo (una sola píldora principal por pantalla).
pub const ACCENT: Color32 = CORAL;
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xff, 0xad, 0xd0);
pub const ACCENT_DOWN: Color32 = Color32::from_rgb(0xe6, 0x67, 0x9a);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x31, 0x13, 0x22);
pub const ACCENT_TINT: Color32 = Color32::from_rgba_premultiplied(0x40, 0x19, 0x2f, 0x66);
pub const ACCENT_EDGE: Color32 = Color32::from_rgba_premultiplied(0x99, 0x54, 0x78, 0xb0);

// Significados (fijos).
pub const OK: Color32 = Color32::from_rgb(0x7f, 0xe3, 0xc4);
pub const WARN: Color32 = AMBER;
pub const FAIL: Color32 = Color32::from_rgb(0xff, 0x5a, 0x4e);
pub const FOCUS: Color32 = Color32::WHITE;

pub const RADIUS: u8 = 22;
pub const RADIUS_SM: u8 = 12;

pub const DISPLAY: f32 = 28.0;
pub const TITLE: f32 = 26.0;
pub const SECTION: f32 = 17.0;
pub const BODY: f32 = 15.0;
pub const MONO: f32 = 12.5;
pub const NOTE: f32 = 13.0;

// Iconos (Remix Icon, ver assets/REMIXICON-LICENSE).
pub const ICON_HOME: &str = "\u{ee1d}";
pub const ICON_SAVES: &str = "\u{ed54}";
pub const ICON_TOOLS: &str = "\u{f21b}";
pub const ICON_LOGS: &str = "\u{ecef}";
pub const ICON_SETTINGS: &str = "\u{f0e6}";
pub const ICON_PLAY: &str = "\u{f00a}";
pub const ICON_FOLDER: &str = "\u{ed70}";
pub const ICON_REFRESH: &str = "\u{f064}";
pub const ICON_CHECK: &str = "\u{eb81}";
pub const ICON_WARN: &str = "\u{eca1}";
pub const ICON_ERROR: &str = "\u{eb97}";
pub const ICON_INFO: &str = "\u{ee59}";
pub const ICON_LOADER: &str = "\u{eec5}";
pub const ICON_DOT: &str = "\u{eb7c}";
pub const ICON_COPY: &str = "\u{ecd5}";
pub const ICON_SEARCH: &str = "\u{f0d1}";
pub const ICON_STOP: &str = "\u{f19f}";
pub const ICON_DOWNLOAD: &str = "\u{ec54}";
pub const ICON_DOWN: &str = "\u{ea4e}";

const MEDIUM: &str = "geist-medium";
const SEMIBOLD: &str = "geist-semibold";

/// Geist Medium (etiquetas, pestañas, botones secundarios).
pub fn medium() -> FontFamily {
    FontFamily::Name(MEDIUM.into())
}

/// Geist SemiBold (títulos, cifras y botones principales).
pub fn semibold() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}

/// Aplica el tema y las fuentes al arrancar.
pub fn apply(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        &mut fonts,
        "geist",
        include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    );
    add(
        &mut fonts,
        MEDIUM,
        include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    );
    add(
        &mut fonts,
        SEMIBOLD,
        include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    );
    add(
        &mut fonts,
        "geist-mono",
        include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    );
    add(
        &mut fonts,
        "remix",
        include_bytes!("../assets/remixicon.ttf"),
    );

    // Cada familia: su Geist, luego iconos y, como último recurso, las fuentes
    // de egui (Hack cubre símbolos que Geist no trae).
    let fallback = |first: &str| {
        vec![
            first.to_owned(),
            "remix".to_owned(),
            "Ubuntu-Light".to_owned(),
            "Hack".to_owned(),
            "NotoEmoji-Regular".to_owned(),
            "emoji-icon-font".to_owned(),
        ]
    };
    fonts
        .families
        .insert(FontFamily::Proportional, fallback("geist"));
    fonts
        .families
        .insert(FontFamily::Monospace, fallback("geist-mono"));
    fonts.families.insert(medium(), fallback(MEDIUM));
    fonts.families.insert(semibold(), fallback(SEMIBOLD));
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();

    let r = CornerRadius::same(RADIUS_SM);
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = POPUP;
    v.extreme_bg_color = white(0x0f);
    v.code_bg_color = GLASS;
    v.faint_bg_color = GLASS;
    v.hyperlink_color = ACCENT_HOVER;
    v.warn_fg_color = WARN;
    v.error_fg_color = FAIL;
    v.window_stroke = Stroke::new(1.0_f32, STROKE);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(14);
    v.window_shadow = shadow(10, 28, 160);
    v.popup_shadow = shadow(8, 22, 150);
    v.selection.bg_fill = ACCENT.gamma_multiply(0.4);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT_HOVER);
    v.text_cursor.stroke = Stroke::new(2.0_f32, ACCENT_HOVER);
    v.striped = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);

    v.widgets.noninteractive.bg_fill = GLASS;
    v.widgets.noninteractive.weak_bg_fill = GLASS;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.corner_radius = r;

    // Controles en reposo: vidrio con borde fino, como los «quiet» del recomp.
    v.widgets.inactive.bg_fill = GLASS;
    v.widgets.inactive.weak_bg_fill = GLASS;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, STROKE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = r;
    v.widgets.inactive.expansion = 0.0;

    v.widgets.hovered.bg_fill = white(0x24);
    v.widgets.hovered.weak_bg_fill = white(0x24);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, white(0x40));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.corner_radius = r;
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = white(0x2e);
    v.widgets.active.weak_bg_fill = white(0x2e);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, FOCUS);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.corner_radius = r;
    v.widgets.active.expansion = 0.0;

    v.widgets.open.bg_fill = white(0x24);
    v.widgets.open.weak_bg_fill = white(0x24);
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT_EDGE);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.corner_radius = r;

    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(16.0, 8.0);
    style.spacing.interact_size.y = 34.0;
    style.spacing.icon_width = 18.0;
    style.spacing.icon_width_inner = 10.0;
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.indent = 18.0;
    style.spacing.combo_width = 180.0;
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(TITLE, semibold())),
        (TextStyle::Body, FontId::new(BODY, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(BODY, medium())),
        (
            TextStyle::Small,
            FontId::new(NOTE, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(MONO, FontFamily::Monospace),
        ),
    ]
    .into();

    ctx.set_style(style);
}

/// Sombra con desplazamiento y desenfoque suave.
pub fn shadow(offset: i8, blur: u8, alpha: u8) -> egui::Shadow {
    egui::Shadow {
        offset: [0, offset],
        blur,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    }
}

/// Texto con la fuente de iconos.
pub fn icon(text: &str, size: f32) -> egui::RichText {
    egui::RichText::new(text)
        .family(FontFamily::Proportional)
        .size(size)
}

/// Texto en Geist SemiBold.
pub fn strong(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).family(semibold()).size(size)
}

/// Texto en Geist Medium.
pub fn mid(text: impl Into<String>, size: f32) -> egui::RichText {
    egui::RichText::new(text).family(medium()).size(size)
}

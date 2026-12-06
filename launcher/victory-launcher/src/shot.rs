//! Hook de prueba: con `VICTORY_LAUNCHER_SHOT=/ruta.ppm` la ventana se
//! captura a sí misma tras unos cuadros, guarda la imagen y se cierra. Sirve
//! para revisar la interfaz sin capturar el escritorio.

use eframe::egui;

pub fn tick(ctx: &egui::Context) {
    let Some(path) = std::env::var_os("VICTORY_LAUNCHER_SHOT") else {
        return;
    };
    let frame = ctx.cumulative_pass_nr();
    if frame == 40 {
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
    }
    if frame < 60 {
        ctx.request_repaint();
    }
    let image = ctx.input(|i| {
        i.raw.events.iter().find_map(|e| match e {
            egui::Event::Screenshot { image, .. } => Some(image.clone()),
            _ => None,
        })
    });
    if let Some(image) = image {
        let [w, h] = image.size;
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for px in &image.pixels {
            out.extend_from_slice(&[px.r(), px.g(), px.b()]);
        }
        let _ = std::fs::write(path, out);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

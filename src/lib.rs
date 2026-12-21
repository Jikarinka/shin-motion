mod model;
use eframe::egui::{self, pos2, vec2, Color32, FontId, Mesh, Pos2, Rect, Sense, Stroke};
use model::*;
use std::{f32::consts::{PI, TAU}, path::PathBuf};

pub fn run(mut options: eframe::NativeOptions) {
    options.renderer = eframe::Renderer::Wgpu;
    let dir = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join("Documents");
    start(options, dir);
}

fn start(options: eframe::NativeOptions, dir: PathBuf) {
    let _ = eframe::run_native("Shin Motion", options, Box::new(move |_| Ok(Box::new(App::new(dir)))));
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let dir = app.internal_data_path().unwrap_or_default();
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        event_loop_builder: Some(Box::new(move |b| { b.with_android_app(app); })),
        ..Default::default()
    };
    start(options, dir);
}

struct App { p: Project, last: Project, undo: Vec<Project>, sel: usize, t: f32, playing: bool, ease: Ease, path: PathBuf, msg: String }

impl App {
    fn new(dir: PathBuf) -> Self {
        let p = Project::default();
        App { last: p.clone(), p, undo: vec![], sel: 0, t: 0.0, playing: false, ease: Ease::InOut, path: dir.join("project.shin.json"), msg: String::new() }
    }

    fn save(&mut self) {
        let r = serde_json::to_vec(&self.p).map_err(|e| e.to_string())
            .and_then(|d| std::fs::write(&self.path, d).map_err(|e| e.to_string()));
        self.msg = match r { Ok(()) => "Tersimpan".into(), Err(e) => format!("Gagal simpan: {e}") };
    }

    fn open(&mut self) {
        let r = std::fs::read(&self.path).map_err(|e| e.to_string())
            .and_then(|d| serde_json::from_slice(&d).map_err(|e| e.to_string()));
        match r { Ok(p) => { self.p = p; self.sel = 0; self.msg = "Dibuka".into() } Err(e) => self.msg = format!("Gagal buka: {e}") }
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (area, resp) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
        let s = (area.width() / 1080.0).min(area.height() / 1920.0);
        let frame = Rect::from_center_size(area.center(), vec2(1080.0, 1920.0) * s);
        let painter = ui.painter_at(frame);
        let [r, g, b] = self.p.bg;
        painter.rect_filled(frame, 0.0, Color32::from_rgb(r, g, b));
        let t = self.t;
        for (i, l) in self.p.layers.iter().enumerate() {
            if !l.visible || t < l.start || t > l.end { continue; }
            let v: Vec<f32> = l.props.iter().map(|p| p.at(t)).collect();
            let shake = vec2((t * 71.0).sin() + (t * 43.0).sin(), (t * 59.0).cos() + (t * 37.0).sin()) * v[5] * 0.5;
            let c = frame.center() + (vec2(v[0], v[1]) + shake) * s;
            let scale = v[2] * (1.0 + v[7] * 0.25 * (t * TAU * 2.0).sin()) * s;
            let a = (v[3] + v[6] * (t * TAU).sin()).to_radians();
            let [r, g, b] = l.color;
            let col = Color32::from_rgba_unmultiplied(r, g, b, (v[4].clamp(0.0, 1.0) * 255.0) as u8);
            let rot = |x: f32, y: f32| vec2(x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos());
            if l.kind == Kind::Text {
                let size = (160.0 * scale).round().clamp(1.0, 400.0);
                let galley = painter.layout_no_wrap(l.text.clone(), FontId::proportional(size), col);
                let h = galley.size() / 2.0;
                painter.add(egui::epaint::TextShape::new(c - rot(h.x, h.y), galley, col).with_angle(a));
            } else {
                let n = match l.kind { Kind::Rect => 4, Kind::Triangle => 3, Kind::Star => 10, _ => 48 };
                let pts: Vec<Pos2> = (0..n).map(|k| {
                    let ang = k as f32 / n as f32 * TAU - if l.kind == Kind::Rect { PI * 0.75 } else { PI / 2.0 };
                    let rad = 250.0 * scale * if l.kind == Kind::Star && k % 2 == 1 { 0.45 } else { 1.0 };
                    c + rot(ang.cos() * rad, ang.sin() * rad)
                }).collect();
                let mut m = Mesh::default();
                m.colored_vertex(c, col);
                for p in &pts { m.colored_vertex(*p, col); }
                for k in 0..n { m.add_triangle(0, 1 + k, 1 + (k + 1) % n); }
                painter.add(m);
            }
            if i == self.sel && !self.playing { painter.circle_stroke(c, 8.0, Stroke::new(2.0, Color32::WHITE)); }
        }
        if resp.dragged() {
            let d = resp.drag_delta() / s;
            if let Some(l) = self.p.layers.get_mut(self.sel) {
                for (k, delta) in [d.x, d.y].into_iter().enumerate() {
                    let p = &mut l.props[k];
                    if p.keys.is_empty() { p.base += delta; } else { let v = p.at(t) + delta; p.set(t, v, self.ease); }
                }
            }
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button(if self.playing { "Stop" } else { "Play" }).clicked() { self.playing = !self.playing; }
            ui.spacing_mut().slider_width = (ui.available_width() - 90.0).max(80.0);
            ui.add(egui::Slider::new(&mut self.t, 0.0..=self.p.duration).suffix(" s"));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Tambah:");
            for k in [Kind::Rect, Kind::Circle, Kind::Triangle, Kind::Star, Kind::Text] {
                if ui.button(format!("{k:?}")).clicked() {
                    self.p.layers.push(Layer::new(k, self.p.duration));
                    self.sel = self.p.layers.len() - 1;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (i, l) in self.p.layers.iter().enumerate() {
                ui.selectable_value(&mut self.sel, i, format!("{} {:?}", i + 1, l.kind));
            }
        });
        let n = self.p.layers.len();
        if self.sel < n {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Duplikat").clicked() { let l = self.p.layers[self.sel].clone(); self.p.layers.insert(self.sel + 1, l); self.sel += 1; }
                if ui.button("Naik").clicked() && self.sel + 1 < n { self.p.layers.swap(self.sel, self.sel + 1); self.sel += 1; }
                if ui.button("Turun").clicked() && self.sel > 0 { self.p.layers.swap(self.sel, self.sel - 1); self.sel -= 1; }
                if ui.button("Hapus").clicked() { self.p.layers.remove(self.sel); self.sel = self.sel.saturating_sub(1); }
            });
        }
        let t = self.t;
        let dur = self.p.duration;
        egui::ComboBox::from_label("Easing keyframe").selected_text(format!("{:?}", self.ease)).show_ui(ui, |ui| {
            for e in EASES { ui.selectable_value(&mut self.ease, e, format!("{e:?}")); }
        });
        if let Some(l) = self.p.layers.get_mut(self.sel) {
            ui.horizontal(|ui| { ui.color_edit_button_srgb(&mut l.color); ui.checkbox(&mut l.visible, "Tampil"); });
            for (i, p) in l.props.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let key = p.find(t);
                    if ui.selectable_label(key.is_some(), "◆").clicked() {
                        match key { Some(k) => { p.base = p.keys.remove(k).v; } None => { let v = p.at(t); p.set(t, v, self.ease); } }
                    }
                    let mut v = p.at(t);
                    let (a, b) = RANGES[i];
                    if ui.add(egui::Slider::new(&mut v, a..=b).text(NAMES[i])).changed() {
                        if p.keys.is_empty() { p.base = v; } else { p.set(t, v, self.ease); }
                    }
                });
            }
            ui.add(egui::Slider::new(&mut l.start, 0.0..=dur).text("Mulai"));
            ui.add(egui::Slider::new(&mut l.end, 0.0..=dur).text("Selesai"));
            if l.kind == Kind::Text {
                ui.text_edit_singleline(&mut l.text);
                ui.horizontal_wrapped(|ui| {
                    for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!?".chars() {
                        if ui.button(ch.to_string()).clicked() { l.text.push(ch); }
                    }
                    if ui.button("Spasi").clicked() { l.text.push(' '); }
                    if ui.button("Hapus huruf").clicked() { l.text.pop(); }
                });
            }
        }
        ui.separator();
        ui.add(egui::Slider::new(&mut self.p.duration, 1.0..=60.0).text("Durasi"));
        ui.horizontal(|ui| { ui.label("Latar"); ui.color_edit_button_srgb(&mut self.p.bg); });
        ui.label("Shin Motion • Dev: gama");
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.playing {
            self.t = (self.t + ctx.input(|i| i.stable_dt)) % self.p.duration;
            ctx.request_repaint();
        }
        // ruang untuk notch dan status bar
        let (top, bottom) = if cfg!(target_os = "ios") { (50.0, 28.0) } else if cfg!(target_os = "android") { (36.0, 24.0) } else { (0.0, 0.0) };
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(top);
            ui.horizontal_wrapped(|ui| {
                ui.strong("Shin Motion");
                if ui.button("Simpan").clicked() { self.save(); }
                if ui.button("Buka").clicked() { self.open(); }
                if ui.button("Undo").clicked() { if let Some(p) = self.undo.pop() { self.p = p.clone(); self.last = p; } }
                ui.label(&self.msg);
            });
        });
        let h = ctx.screen_rect().height() * 0.45;
        egui::TopBottomPanel::bottom("bottom").exact_height(h).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(h - bottom).show(ui, |ui| self.controls(ui));
        });
        egui::CentralPanel::default().show(ctx, |ui| self.canvas(ui));
        if !ctx.input(|i| i.pointer.any_down()) && self.p != self.last {
            self.undo.push(std::mem::replace(&mut self.last, self.p.clone()));
            if self.undo.len() > 50 { self.undo.remove(0); }
        }
    }
}

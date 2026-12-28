use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};
use printpdf::{Mm, Op, PdfDocument, PdfPage, PdfSaveOptions, Pt, RawImage, XObjectTransform};
use std::path::PathBuf;
use std::process::Command;

struct Page {
    name: String,
    image: image::DynamicImage,
    texture: TextureHandle,
}

#[derive(Default)]
struct Studio {
    pages: Vec<Page>,
    selected: usize,
    status: String,
    scanners: String,
    ocr_text: String,
    ocr_language: String,
}

impl Studio {
    #[cfg(target_os = "windows")]
    fn wia(&self, mode: &str, output: Option<&std::path::Path>) -> Result<String, String> {
        let script_path = std::env::temp_dir().join("rustscan-wia-v02.ps1");
        std::fs::write(&script_path, include_str!("wia.ps1")).map_err(|e| e.to_string())?;
        let mut command = Command::new("powershell.exe");
        command.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script_path).arg("-Mode").arg(mode);
        if let Some(path) = output { command.arg("-OutputPath").arg(path); }
        let result = command.output().map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err(String::from_utf8_lossy(&result.stderr).to_string());
        }
        Ok(String::from_utf8_lossy(&result.stdout).trim().to_string())
    }

    fn detect_scanners(&mut self) {
        #[cfg(target_os = "windows")]
        {
            match self.wia("list", None) {
                Ok(names) => { self.scanners = names; self.status = "WIA detection completed".into(); }
                Err(e) => self.status = format!("Scanner detection error: {e}"),
            }
        }
        #[cfg(not(target_os = "windows"))]
        { self.status = "WIA detection requires Windows".into(); }
    }

    fn scan_wia(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "windows")]
        {
            let file = std::env::temp_dir().join(format!("rustscan-scan-{}.bmp", std::process::id()));
            let _ = std::fs::remove_file(&file);
            match self.wia("scan", Some(&file)) {
                Ok(message) if message == "OK" && file.exists() => {
                    match image::open(&file) {
                        Ok(img) => {
                            let rgba = img.to_rgba8();
                            let color = ColorImage::from_rgba_unmultiplied(
                                [rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
                            let texture = ctx.load_texture(format!("scan-{}", self.pages.len()), color, TextureOptions::LINEAR);
                            self.pages.push(Page { name: format!("Scan {}", self.pages.len() + 1), image: img, texture });
                            self.selected = self.pages.len() - 1;
                            self.status = "Scanned page imported".into();
                        }
                        Err(e) => self.status = format!("Scan image error: {e}"),
                    }
                }
                Ok(message) => self.status = format!("WIA: {message}"),
                Err(e) => self.status = format!("WIA scan error: {e}"),
            }
            let _ = std::fs::remove_file(file);
        }
        #[cfg(not(target_os = "windows"))]
        { let _ = ctx; self.status = "WIA scanning requires Windows".into(); }
    }

    fn recognize_text(&mut self) {
        let Some(page) = self.pages.get(self.selected) else {
            self.status = "Import or scan a page first".into(); return;
        };
        let input = std::env::temp_dir().join(format!("rustscan-ocr-{}.png", std::process::id()));
        if let Err(e) = page.image.save(&input) { self.status = e.to_string(); return; }
        let lang = if self.ocr_language.trim().is_empty() { "eng" } else { self.ocr_language.trim() };
        let result = Command::new("tesseract").arg(&input).arg("stdout")
            .arg("-l").arg(lang).output();
        self.status = match result {
            Ok(output) if output.status.success() => {
                self.ocr_text = String::from_utf8_lossy(&output.stdout).into_owned();
                "OCR completed. Text shown in OCR panel".into()
            }
            Ok(output) => format!("OCR error: {}", String::from_utf8_lossy(&output.stderr)),
            Err(e) => format!("Install Tesseract and add it to PATH: {e}"),
        };
        let _ = std::fs::remove_file(input);
    }

    fn add_files(&mut self, ctx: &egui::Context) {
        let Some(paths) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "tiff", "tif"])
            .pick_files() else { return; };
        for path in paths {
            match image::open(&path) {
                Ok(img) => {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    let texture = ctx.load_texture(path.to_string_lossy(), color, TextureOptions::LINEAR);
                    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    self.pages.push(Page { name, image: img, texture });
                    self.selected = self.pages.len() - 1;
                    self.status = format!("{} page(s) imported", self.pages.len());
                }
                Err(e) => self.status = format!("Could not open {}: {e}", path.display()),
            }
        }
    }

    fn rotate_selected(&mut self, ctx: &egui::Context) {
        if let Some(page) = self.pages.get_mut(self.selected) {
            page.image = page.image.rotate90();
            let rgba = page.image.to_rgba8();
            let color = ColorImage::from_rgba_unmultiplied(
                [rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
            page.texture = ctx.load_texture(format!("rotated-{}-{}", self.selected, self.status), color, TextureOptions::LINEAR);
            self.status = "Page rotated 90 degrees clockwise".into();
        }
    }

    fn export_pdf(&mut self) -> Result<PathBuf, String> {
        if self.pages.is_empty() { return Err("Import images first".into()); }
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name("scanned-document.pdf")
            .save_file() else { return Err("Export cancelled".into()); };
        let mut doc = PdfDocument::new("JDCSEWA STUDIO document");
        let mut pdf_pages = Vec::new();
        for page in &self.pages {
            let mut encoded = std::io::Cursor::new(Vec::<u8>::new());
            page.image.write_to(&mut encoded, image::ImageFormat::Png)
                .map_err(|e| e.to_string())?;
            let raw = RawImage::decode_from_bytes(encoded.get_ref(), &mut Vec::new())
                .map_err(|e| format!("Image decode: {e}"))?;
            let id = doc.add_image(&raw);
            // Fit each image inside A4 with a 10 mm margin, preserving aspect ratio.
            let page_w = 210.0_f32;
            let page_h = 297.0_f32;
            let dpi = 300.0_f32;
            let native_w = page.image.width() as f32 * 25.4 / dpi;
            let native_h = page.image.height() as f32 * 25.4 / dpi;
            let fit = (190.0 / native_w).min(277.0 / native_h);
            let target_w = native_w * fit;
            let target_h = native_h * fit;
            let x_mm = (page_w - target_w) / 2.0;
            let y_mm = (page_h - target_h) / 2.0;
            let ops = vec![Op::UseXobject {
                id,
                transform: XObjectTransform {
                    translate_x: Some(Pt(x_mm * 72.0 / 25.4)),
                    translate_y: Some(Pt(y_mm * 72.0 / 25.4)),
                    scale_x: Some(fit),
                    scale_y: Some(fit),
                    dpi: Some(dpi),
                    ..Default::default()
                },
            }];
            pdf_pages.push(PdfPage::new(Mm(page_w), Mm(page_h), ops));
        }
        let bytes = doc.with_pages(pdf_pages).save(&PdfSaveOptions::default(), &mut Vec::new());
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.heading("◈  JDCSEWA STUDIO");
                ui.separator();
                if ui.button("Detect scanners").clicked() { self.detect_scanners(); }
                if ui.button("Scan (WIA)").clicked() { self.scan_wia(ctx); }
                if ui.button("OCR selected").clicked() { self.recognize_text(); }
                if ui.button("＋ Import images").clicked() { self.add_files(ctx); }
                if ui.button("↻ Rotate").clicked() { self.rotate_selected(ctx); }
                if ui.button("↑ Move up").clicked() && self.selected > 0 && self.selected < self.pages.len() {
                    self.pages.swap(self.selected, self.selected - 1);
                    self.selected -= 1;
                }
                if ui.button("↓ Move down").clicked() && self.selected + 1 < self.pages.len() {
                    self.pages.swap(self.selected, self.selected + 1);
                    self.selected += 1;
                }
                if ui.button("✕ Remove").clicked() && self.selected < self.pages.len() {
                    self.pages.remove(self.selected);
                    self.selected = self.selected.min(self.pages.len().saturating_sub(1));
                }
                if ui.button("⬇ Export PDF").clicked() {
                    self.status = match self.export_pdf() {
                        Ok(p) => format!("PDF saved: {}", p.display()),
                        Err(e) => e,
                    };
                }
            });
            ui.add_space(12.0);
        });
        egui::SidePanel::left("pages").default_width(240.0).show(ctx, |ui| {
            ui.heading(format!("Pages ({})", self.pages.len()));
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (index, page) in self.pages.iter().enumerate() {
                    if ui.selectable_label(index == self.selected, format!("{:02}  {}", index + 1, page.name)).clicked() {
                        self.selected = index;
                    }
                }
            });
        });
        egui::SidePanel::right("ocr").default_width(260.0).show(ctx, |ui| {
            ui.heading("Scanner / OCR");
            ui.label("Detected WIA devices:");
            ui.label(if self.scanners.is_empty() { "Click Detect scanners" } else { &self.scanners });
            ui.separator();
            ui.label("OCR language (eng or eng+hin):");
            ui.text_edit_singleline(&mut self.ocr_language);
            ui.label("Recognized text:");
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut self.ocr_text).desired_rows(14));
                if ui.button("Save OCR as TXT").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("Text", &["txt"])
                        .set_file_name("ocr.txt").save_file() {
                        self.status = match std::fs::write(&path, &self.ocr_text) {
                            Ok(()) => format!("Text saved: {}", path.display()),
                            Err(e) => format!("Save failed: {e}"),
                        };
                    }
                }
            });
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("JDCSEWA STUDIO · v0.1");
                ui.separator();
                ui.label(&self.status);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Document preview");
            ui.separator();
            if let Some(page) = self.pages.get(self.selected) {
                let available = ui.available_size() - egui::vec2(20.0, 20.0);
                let original = page.texture.size_vec2();
                let scale = (available.x / original.x).min(available.y / original.y).min(1.0).max(0.01);
                ui.centered_and_justified(|ui| {
                    ui.add(egui::Image::new(&page.texture).fit_to_exact_size(original * scale));
                });
            } else {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("Your documents, beautifully organized");
                        ui.label("Choose Import images to begin.");
                        ui.label("Scanner support and OCR are planned, not yet implemented.");
                    });
                });
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native("JDCSEWA STUDIO", options, Box::new(|cc| {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(22, 28, 40);
        visuals.window_fill = Color32::from_rgb(22, 28, 40);
        cc.egui_ctx.set_visuals(visuals);
        Ok(Box::new(Studio::default()))
    }))
}

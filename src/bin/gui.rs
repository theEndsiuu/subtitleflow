use eframe::egui;
use std::path::PathBuf;
use std::process::Command;
use std::thread::{self, JoinHandle};
use std::time::Duration;

struct App {
    video: Option<PathBuf>,
    words: u32,
    job: Option<JoinHandle<String>>,
    message: String,
}

// Yonidagi `subtitleflow` dasturini ishga tushiradi va natija matnini qaytaradi
fn generate(video: PathBuf, words: u32) -> String {
    let result = std::env::current_exe().and_then(|exe| {
        Command::new(exe.with_file_name("subtitleflow"))
            .arg("transcribe")
            .arg(video)
            .arg(words.to_string())
            .output()
    });
    match result {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        Ok(o) => String::from_utf8_lossy(&o.stderr).into_owned(),
        Err(e) => format!("Error: {e}"),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            if let Some(job) = self.job.take() {
                self.message = job.join().unwrap_or_else(|_| "Ichki xato".into());
            }
        }

        let dropped = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped {
            let is_video = path.extension().is_some_and(|e| {
                ["mp4", "mov", "mkv", "m4v"].iter().any(|v| e.eq_ignore_ascii_case(v))
            });
            if self.job.is_none() && is_video {
                self.video = Some(path);
                self.message.clear();
            }
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("SubtitleFlow");
            let idle = self.job.is_none();

            if ui.add_enabled(idle, egui::Button::new("Video tanlash")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Video", &["mp4", "mov", "mkv", "m4v"])
                    .pick_file()
                {
                    self.video = Some(path);
                    self.message.clear();
                }
            }
            if let Some(video) = &self.video {
                ui.add(egui::Label::new(video.display().to_string()).wrap());
            }

            ui.add(egui::Slider::new(&mut self.words, 2..=7).text("so‘z (eng ko‘pi)"));

            let ready = idle && self.video.is_some();
            if ui.add_enabled(ready, egui::Button::new("Yaratish")).clicked() {
                if let Some(video) = self.video.clone() {
                    let words = self.words;
                    self.message.clear();
                    self.job = Some(thread::spawn(move || generate(video, words)));
                }
            }

            if self.job.is_some() {
                ui.spinner();
                ui.ctx().request_repaint_after(Duration::from_millis(200));
            }
            ui.add(egui::Label::new(&self.message).wrap());
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 300.0]),
        ..Default::default()
    };
    let app = App {
        video: None,
        words: 4,
        job: None,
        message: String::new(),
    };
    eframe::run_native("SubtitleFlow", options, Box::new(|_cc| Ok(Box::new(app))))
}
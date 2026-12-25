use eframe::egui::{self, Color32, RichText};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

const ACCENT: Color32 = Color32::from_rgb(99, 91, 255);
const SAMPLE: [&str; 7] = ["Videodagi", "nutqdan", "aniq", "va", "chiroyli", "subtitr", "yarating"];

enum Msg {
    Progress(u32),
    Done(Result<(PathBuf, String), String>),
}

#[derive(Default)]
struct App {
    video: Option<PathBuf>,
    words: usize,
    job: Option<Receiver<Msg>>,
    progress: Option<u32>,
    result: Option<Result<(PathBuf, String), String>>,
}

fn generate(video: &Path, words: usize, tx: &Sender<Msg>, ctx: &egui::Context) -> Result<(PathBuf, String), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut child = Command::new(exe.with_file_name("subtitleflow"))
        .arg("transcribe")
        .arg(video)
        .arg(words.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;

    // Dvigatel foizni stderr ga "45%" ko‘rinishida yozadi
    let mut text = Vec::new();
    let mut log = String::new();
    if let Some(stderr) = child.stderr.take() {
        for byte in BufReader::new(stderr).bytes().map_while(Result::ok) {
            let percent = String::from_utf8_lossy(&text).trim().parse::<u32>();
            match (byte, percent) {
                (b'%', Ok(p)) => {
                    let _ = tx.send(Msg::Progress(p));
                    ctx.request_repaint();
                    text.clear();
                }
                (b'\r' | b'\n', _) => {
                    let line = String::from_utf8_lossy(&text);
                    if !line.trim().is_empty() {
                        log += &line;
                        log += "\n";
                    }
                    text.clear();
                }
                _ => text.push(byte),
            }
        }
    }

    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(log);
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let value = |key: &str| stdout.lines().find_map(|l| l.strip_prefix(key));
    let path = value("SRT ready: ").ok_or("SRT yo‘li topilmadi")?;
    let count = value("Subtitrlar: ").unwrap_or("?");
    Ok((PathBuf::from(path), count.to_string()))
}

impl App {
    fn pick(&mut self, path: PathBuf) {
        let is_video = path.extension().is_some_and(|e| {
            ["mp4", "mov", "mkv", "m4v"].iter().any(|v| e.eq_ignore_ascii_case(v))
        });
        if is_video {
            self.video = Some(path);
            self.result = None;
        } else {
            self.result = Some(Err("Bu video fayl emas. MP4, MOV, MKV yoki M4V tanlang.".into()));
        }
    }

    fn start(&mut self, ctx: egui::Context) {
        let Some(video) = self.video.clone() else { return };
        let words = self.words;
        let (tx, rx) = mpsc::channel();
        self.job = Some(rx);
        self.progress = None;
        self.result = None;
        thread::spawn(move || {
            let result = generate(&video, words, &tx, &ctx);
            let _ = tx.send(Msg::Done(result));
            ctx.request_repaint();
        });
    }

    fn receive(&mut self) {
        let Some(rx) = &self.job else { return };
        let mut done = None;
        for msg in rx.try_iter() {
            match msg {
                Msg::Progress(p) => self.progress = Some(p),
                Msg::Done(r) => done = Some(r),
            }
        }
        if done.is_some() {
            self.result = done;
            self.job = None;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.receive();
        let idle = self.job.is_none();
        let dropped = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let (true, Some(path)) = (idle, dropped) {
            self.pick(path);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 14.0);
            ui.spacing_mut().button_padding = egui::vec2(16.0, 9.0);
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.label(RichText::new("SubtitleFlow").size(30.0).strong());
                ui.label(RichText::new("O‘zbekcha nutqdan tayyor subtitr").weak());

                let title = match self.video.as_ref().and_then(|v| v.file_name()) {
                    Some(name) => format!("{}\n\nBoshqasini tanlash uchun bosing", name.to_string_lossy()),
                    None => "Videoni shu yerga tashlang\nyoki bosib tanlang".to_string(),
                };
                let zone = egui::Button::new(RichText::new(title).size(16.0))
                    .wrap()
                    .min_size(egui::vec2(ui.available_width(), 130.0));
                if ui.add_enabled(idle, zone).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Video", &["mp4", "mov", "mkv", "m4v"])
                        .pick_file()
                    {
                        self.pick(path);
                    }
                }

                ui.label("Bitta qatorda ko‘pi bilan nechta so‘z?");
            });

            ui.horizontal(|ui| {
                let width = (ui.available_width() - 50.0) / 6.0;
                for n in 2..=7 {
                    let mut text = RichText::new(n.to_string()).size(16.0);
                    let mut button = egui::Button::new(text.clone()).min_size(egui::vec2(width, 36.0));
                    if self.words == n {
                        text = text.color(Color32::WHITE).strong();
                        button = egui::Button::new(text).min_size(egui::vec2(width, 36.0)).fill(ACCENT);
                    }
                    if ui.add_enabled(idle, button).clicked() {
                        self.words = n;
                    }
                }
            });

            ui.vertical_centered(|ui| {
                ui.label(RichText::new(SAMPLE[..self.words].join(" ")).italics());

                let create = egui::Button::new(
                    RichText::new("Subtitr yaratish").size(18.0).color(Color32::WHITE).strong(),
                )
                .fill(ACCENT)
                .min_size(egui::vec2(ui.available_width(), 46.0));
                if ui.add_enabled(idle && self.video.is_some(), create).clicked() {
                    self.start(ui.ctx().clone());
                }

                if !idle {
                    match self.progress {
                        None => {
                            ui.spinner();
                            ui.label("Ovoz ajratilmoqda…");
                        }
                        Some(p) => {
                            ui.label("Nutq yozilmoqda…");
                            ui.add(egui::ProgressBar::new(p as f32 / 100.0).show_percentage().fill(ACCENT));
                        }
                    }
                }
            });

            match &self.result {
                Some(Ok((path, count))) => {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(format!("Tayyor! {count} ta subtitr")).size(18.0).strong());
                        if let Some(name) = path.file_name() {
                            ui.label(name.to_string_lossy());
                        }
                    });
                    ui.columns(2, |columns| {
                        if columns[0].button("Faylni ko‘rish").clicked() {
                            let _ = Command::new("open").arg("-t").arg(path).spawn();
                        }
                        if columns[1].button("Finder’da ko‘rsatish").clicked() {
                            let _ = Command::new("open").arg("-R").arg(path).spawn();
                        }
                    });
                }
                Some(Err(details)) => {
                    ui.colored_label(Color32::LIGHT_RED, "Subtitr yaratib bo‘lmadi.");
                    ui.add(egui::Label::new(details.as_str()).wrap());
                }
                None => {}
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 580.0]),
        ..Default::default()
    };
    eframe::run_native(
        "SubtitleFlow",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            Ok(Box::new(App { words: 4, ..Default::default() }))
        }),
    )
}
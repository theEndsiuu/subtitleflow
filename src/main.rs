mod group;

use std::env;
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;

fn run(cmd: &mut Command) -> Result<(), String> {
    cmd.stdin(std::process::Stdio::null());
    let status = cmd.status().map_err(|e| format!("could not start {cmd:?}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("command failed: {cmd:?}"))
    }
}

fn free_srt(video: &Path) -> std::path::PathBuf {
    let mut srt = video.with_extension("srt");
    let mut n = 1;
    while srt.exists() {
        let mut name = video.file_stem().unwrap_or_default().to_os_string();
        name.push(format!(" {n}.srt"));
        srt = video.with_file_name(name);
        n += 1;
    }
    srt
}

fn transcribe(video: &str, max_words: u32) -> Result<(), String> {
    let video = Path::new(video);
    if !video.is_file() {
        return Err(format!("file not found: {}", video.display()));
    }
    let srt = free_srt(video);

    let work = env::temp_dir().join(format!("subtitleflow-{}", std::process::id()));
    fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let result = convert(video, &srt, &work, max_words);
    let _ = fs::remove_dir_all(&work);
    result
}

fn convert(video: &Path, srt: &Path, work: &Path, max_words: u32) -> Result<(), String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let bin = exe.parent().ok_or("no program folder")?;
    let project = Path::new(env!("CARGO_MANIFEST_DIR"));

    // .app ichida: Contents/MacOS va Contents/Resources
    let (engine, model) = if bin.join("tinyasr-cli").is_file() {
        (bin.join("tinyasr-cli"), bin.join("../Resources/uz.tzf"))
    } else {
        (project.join("../tinyasr-cli/target/release/tinyasr-cli"), project.join("uz.tzf"))
    };
    let ffmpeg = [bin.join("ffmpeg"), "/opt/homebrew/bin/ffmpeg".into(), "/usr/local/bin/ffmpeg".into()]
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or_else(|| "ffmpeg".into());

    let wav = work.join("audio.wav");
    let json = work.join("words.json");

    eprintln!("[STAGE] FFmpeg: audio ajratish boshlandi");
    run(Command::new(ffmpeg)
        .args(["-v", "error", "-y", "-i"])
        .arg(video)
        .args(["-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"])
        .arg(&wav))?;
    eprintln!("[STAGE] FFmpeg: audio tayyor");

    let out = File::create(&json).map_err(|e| e.to_string())?;
    eprintln!("[STAGE] TinyASR: transkripsiya boshlandi");
    run(Command::new(engine)
        .arg("transcribe")
        .arg("--model")
        .arg(model)
        .args(["--lang", "uz-Latn", "--format", "json"])
        .arg(&wav)
        .stdout(out))?;
    eprintln!("[STAGE] TinyASR: transkripsiya tugadi");

    eprintln!("[STAGE] SRT: subtitr fayli yaratilmoqda");
    group::write_srt(&json, srt, max_words as usize)?;
    eprintln!("[STAGE] DONE: subtitr tayyor");
    println!("SRT ready: {}", srt.display());
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.as_slice() {
        [command, file] if command == "transcribe" => transcribe(file, 4),
        [command, file, words] if command == "transcribe" => match words.parse::<u32>() {
            Ok(n) if n > 0 => transcribe(file, n),
            _ => Err(format!("invalid word count: {words}")),
        },
        _ => Err("Usage: subtitleflow transcribe <video> [max_words]".to_string()),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

use std::env;
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;

fn run(cmd: &mut Command) -> Result<(), String> {
    let status = cmd.status().map_err(|e| format!("could not start {cmd:?}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("command failed: {cmd:?}"))
    }
}

fn transcribe(video: &str, max_words: u32) -> Result<(), String> {
    let video_path = Path::new(video);
    if !video_path.is_file() {
        return Err(format!("file not found: {video}"));
    }
    let srt = video_path.with_extension("srt");
    if srt.exists() {
        return Err(format!("SRT already exists: {}", srt.display()));
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let engine = root.join("../tinyasr-cli/target/release/tinyasr-cli");

    run(Command::new("ffmpeg")
        .current_dir(root)
        .args(["-v", "error", "-y", "-i"])
        .arg(fs::canonicalize(video_path).map_err(|e| e.to_string())?)
        .args(["-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le", "tinyasr_input.wav"]))?;

    let json = File::create(root.join("tinyasr_latn.json")).map_err(|e| e.to_string())?;
    run(Command::new(engine)
        .current_dir(root)
        .args(["transcribe", "--model", "uz.tzf", "--lang", "uz-Latn", "--format", "json", "tinyasr_input.wav"])
        .stdout(json))?;

    run(Command::new("python3")
        .current_dir(root)
        .arg("group.py")
        .arg(max_words.to_string()))?;

    fs::copy(root.join("tinyasr_grouped.srt"), &srt).map_err(|e| e.to_string())?;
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

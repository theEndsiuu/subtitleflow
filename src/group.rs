use serde_json::Value;
use std::fs;
use std::path::Path;

struct Word {
    start: f64,
    end: f64,
    text: String,
}

fn stamp(t: f64) -> String {
    let ms = (t * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

pub fn write_srt(json: &Path, srt: &Path, max_words: usize) -> Result<(), String> {
    let data = fs::read_to_string(json).map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&data).map_err(|e| e.to_string())?;
    let words = value["words"]
        .as_array()
        .ok_or("no words in JSON")?
        .iter()
        .map(|w| {
            Some(Word {
                start: w["start"].as_f64()?,
                end: w["end"].as_f64()?,
                text: w["text"].as_str()?.to_string(),
            })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or("bad word entry in JSON")?;

    // Pauza yoki gap oxirida ajratamiz
    let mut groups: Vec<&[Word]> = Vec::new();
    let mut from = 0;
    for i in 0..words.len() {
        let last = i + 1 == words.len();
        if last
            || words[i].text.ends_with(['.', '?', '!', '…'])
            || words[i + 1].start - words[i].end > 0.6
        {
            let phrase = &words[from..=i];
            let k = phrase.len().div_ceil(max_words);
            for j in 0..k {
                groups.push(&phrase[phrase.len() * j / k..phrase.len() * (j + 1) / k]);
            }
            from = i + 1;
        }
    }

    let mut out = String::new();
    for (i, g) in groups.iter().enumerate() {
        let mut end = g[g.len() - 1].end + 0.3;
        if let Some(next) = groups.get(i + 1) {
            if next[0].start - end < 0.2 {
                end = next[0].start;
            }
        }
        let text: Vec<&str> = g.iter().map(|w| w.text.as_str()).collect();
        out += &format!("{}\n{} --> {}\n{}\n\n", i + 1, stamp(g[0].start), stamp(end), text.join(" "));
    }

    fs::write(srt, out).map_err(|e| e.to_string())?;
    println!("Subtitrlar: {}", groups.len());
    Ok(())
}

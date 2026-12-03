//! Pure choices: which targets fit the dragged files, and which slice a point is on.
use std::path::PathBuf;

pub const SIZE: f64 = 360.0;
pub const OUTER: f64 = 170.0;
pub const INNER: f64 = 62.0;

const IMAGE_IN: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff", "avif"];
const AUDIO_IN: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac"];
const VIDEO_IN: &[&str] = &["mp4", "mov", "m4v", "mkv", "webm"];

/// Only targets shared by every file; mirrors `windows_wheel.available_formats`.
pub fn formats(paths: &[PathBuf], ffmpeg: bool) -> Vec<&'static str> {
    if paths.is_empty() || paths.len() > 100 {
        return vec![];
    }
    let ext: Vec<String> = paths
        .iter()
        .map(|p| p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase())
        .collect();
    let all = |set: &[&str]| ext.iter().all(|e| set.contains(&e.as_str()));
    if all(IMAGE_IN) {
        vec!["PNG", "JPEG", "WEBP", "TIFF", "BMP", "Image → PDF"]
    } else if all(&["pdf"]) {
        let mut targets = vec!["PDF → Text", "Split PDF"];
        if paths.len() > 1 {
            targets.push("Merge PDFs");
        }
        targets
    } else if all(&["docx"]) {
        vec!["DOCX → Text", "DOCX → PDF (text only)"]
    } else if all(&["srt"]) {
        vec!["SRT → VTT"]
    } else if all(&["vtt"]) {
        vec!["VTT → SRT"]
    } else if ffmpeg && ext.iter().all(|e| AUDIO_IN.contains(&e.as_str()) || VIDEO_IN.contains(&e.as_str())) {
        if all(VIDEO_IN) {
            vec!["MP4", "WEBM", "MP3", "WAV", "FLAC", "OGG"]
        } else {
            vec!["MP3", "WAV", "FLAC", "OGG"]
        }
    } else {
        vec![]
    }
}

/// Slice under a point given relative to the ring centre; slice 0 is centred at the top.
pub fn sector(dx: f64, dy: f64, n: usize) -> Option<usize> {
    let r = dx.hypot(dy);
    if n == 0 || r < INNER || r > OUTER {
        return None;
    }
    let turn = dx.atan2(-dy) / std::f64::consts::TAU;
    Some((turn * n as f64).round().rem_euclid(n as f64) as usize)
}

/// Short Portuguese name shown on a slice and in the caption.
pub fn label(target: &str) -> &str {
    match target {
        "Image → PDF" => "PDF",
        "PDF → Text" | "DOCX → Text" => "Texto",
        "Split PDF" => "Dividir",
        "Merge PDFs" => "Juntar",
        "DOCX → PDF (text only)" => "PDF texto",
        "SRT → VTT" => "VTT",
        "VTT → SRT" => "SRT",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(names: &[&str], ffmpeg: bool) -> Vec<&'static str> {
        formats(&names.iter().map(PathBuf::from).collect::<Vec<_>>(), ffmpeg)
    }

    #[test]
    fn targets_follow_the_file_types() {
        let image = ["PNG", "JPEG", "WEBP", "TIFF", "BMP", "Image → PDF"];
        assert_eq!(of(&["/a.PNG", "/b.jpg"], false), image);
        assert_eq!(of(&["/a.pdf"], false), ["PDF → Text", "Split PDF"]);
        assert_eq!(of(&["/a.pdf", "/b.pdf"], false), ["PDF → Text", "Split PDF", "Merge PDFs"]);
        assert_eq!(of(&["/a.docx"], false), ["DOCX → Text", "DOCX → PDF (text only)"]);
        assert_eq!(of(&["/a.srt"], false), ["SRT → VTT"]);
        assert_eq!(of(&["/a.vtt"], false), ["VTT → SRT"]);
        assert_eq!(of(&["/a.mp4"], true), ["MP4", "WEBM", "MP3", "WAV", "FLAC", "OGG"]);
        assert_eq!(of(&["/a.mp4", "/b.mp3"], true), ["MP3", "WAV", "FLAC", "OGG"]);
        for refused in [&["/a.png", "/b.pdf"][..], &["/a.zip"], &["/noext"], &[]] {
            assert!(of(refused, true).is_empty(), "{refused:?}");
        }
        assert!(of(&["/a.mp4"], false).is_empty());
        assert!(of(&["/a.png"; 101], false).is_empty());
    }

    #[test]
    fn slices_go_clockwise_from_the_top() {
        assert_eq!(sector(0.0, -110.0, 6), Some(0));
        assert_eq!(sector(95.0, -55.0, 6), Some(1));
        assert_eq!(sector(0.0, 110.0, 6), Some(3));
        assert_eq!(sector(-110.0, 0.0, 4), Some(3));
        assert_eq!(sector(0.0, 10.0, 6), None); // hub
        assert_eq!(sector(180.0, 0.0, 6), None); // outside
        assert_eq!(sector(0.0, -110.0, 0), None);
    }
}

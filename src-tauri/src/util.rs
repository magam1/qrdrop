use qrcode::render::svg;
use qrcode::{EcLevel, QrCode};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub fn generate_token() -> String {
    // 122 bits of OS CSPRNG entropy, URL-safe hex
    Uuid::new_v4().simple().to_string()
}

pub fn render_qr_svg(data: &str) -> String {
    match QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M) {
        Ok(code) => code
            .render::<svg::Color>()
            .min_dimensions(220, 220)
            .quiet_zone(true)
            .dark_color(svg::Color("#111318"))
            .light_color(svg::Color("#FFFFFF"))
            .build(),
        Err(_) => String::new(),
    }
}

pub fn default_save_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("QRDrop")
}

pub fn temp_paste_dir() -> PathBuf {
    std::env::temp_dir().join("qrdrop-paste")
}

pub fn classify_file(path: &Path) -> (&'static str, String) {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    let (kind, explicit_mime) = match ext.as_str() {
        "jpg" | "jpeg" => ("image", Some("image/jpeg")),
        "png" => ("image", Some("image/png")),
        "gif" => ("image", Some("image/gif")),
        "webp" => ("image", Some("image/webp")),
        "heic" => ("image", Some("image/heic")),
        "heif" => ("image", Some("image/heif")),
        "avif" => ("image", Some("image/avif")),
        "bmp" => ("image", Some("image/bmp")),
        "svg" => ("image", Some("image/svg+xml")),
        "tif" | "tiff" => ("image", Some("image/tiff")),
        "mp4" => ("video", Some("video/mp4")),
        "m4v" => ("video", Some("video/mp4")),
        "mov" => ("video", Some("video/quicktime")),
        "webm" => ("video", Some("video/webm")),
        "mkv" => ("video", Some("video/x-matroska")),
        "avi" => ("video", Some("video/x-msvideo")),
        "3gp" => ("video", Some("video/3gpp")),
        "wmv" => ("video", Some("video/x-ms-wmv")),
        _ => ("other", None),
    };

    let mime = explicit_mime
        .map(str::to_string)
        .unwrap_or_else(|| {
            mime_guess::from_path(path)
                .first_or_octet_stream()
                .to_string()
        });

    let final_kind = if kind != "other" {
        kind
    } else if mime.starts_with("image/") {
        "image"
    } else if mime.starts_with("video/") {
        "video"
    } else {
        "other"
    };

    (final_kind, mime)
}

fn is_windows_reserved(stem: &str) -> bool {
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

pub fn sanitize_filename(raw: &str) -> String {
    // Strip directory components for both POSIX and Windows separators
    let base = raw
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or("file");

    let mut cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();

    cleaned = cleaned.trim().trim_matches('.').to_string();

    if cleaned.is_empty() {
        return "file".to_string();
    }

    // Separate stem and extension to handle reserved names and length caps safely
    let (mut stem, ext) = match cleaned.rfind('.') {
        Some(idx) if idx > 0 && idx + 1 < cleaned.len() => {
            (cleaned[..idx].to_string(), Some(cleaned[idx + 1..].to_string()))
        }
        _ => (cleaned.clone(), None),
    };

    stem = stem.trim_end_matches(|c| c == ' ' || c == '.').to_string();
    if stem.is_empty() || is_windows_reserved(&stem) {
        stem = format!("file_{stem}");
    }

    // Cap total char length conservatively for Windows MAX_PATH compatibility
    if stem.chars().count() > 140 {
        stem = stem.chars().take(140).collect();
    }

    match ext {
        Some(e) => {
            let e_trimmed: String = e.trim_end_matches(|c| c == ' ' || c == '.').chars().take(16).collect();
            if e_trimmed.is_empty() {
                stem
            } else {
                format!("{stem}.{e_trimmed}")
            }
        }
        None => stem,
    }
}

pub fn unique_dest_path(dir: &Path, sanitized_name: &str) -> PathBuf {
    let candidate = dir.join(sanitized_name);
    let candidate_part = part_path_for(&candidate);
    if !candidate.exists() && !candidate_part.exists() {
        return candidate;
    }

    let path = Path::new(sanitized_name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let ext = path.extension().and_then(|s| s.to_str());

    for n in 1..10_000 {
        let name = match ext {
            Some(e) if !e.is_empty() => format!("{stem} ({n}).{e}"),
            _ => format!("{stem} ({n})"),
        };
        let next = dir.join(&name);
        let next_part = part_path_for(&next);
        if !next.exists() && !next_part.exists() {
            return next;
        }
    }

    let fallback = format!("{}_{}", Uuid::new_v4().simple(), sanitized_name);
    dir.join(fallback)
}

pub fn part_path_for(dest: &Path) -> PathBuf {
    let mut os = dest.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}

pub fn ascii_fallback_filename(name: &str) -> String {
    let out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii() && !matches!(c, '"' | '\\' | '\r' | '\n') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = out.trim();
    if trimmed.is_empty() {
        "file".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Parses a single HTTP Range header (`bytes=start-end`, `bytes=start-`, `bytes=-suffix`).
pub fn parse_range_header(header: &str, total_len: u64) -> Option<(u64, u64)> {
    if total_len == 0 {
        return None;
    }
    let spec = header.trim().strip_prefix("bytes=")?;
    // Reject multi-range requests (keep simple single range)
    if spec.contains(',') {
        return None;
    }
    let (start_s, end_s) = spec.split_once('-')?;
    let start_s = start_s.trim();
    let end_s = end_s.trim();

    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let len = suffix.min(total_len);
        Some((total_len - len, total_len - 1))
    } else {
        let start: u64 = start_s.parse().ok()?;
        if start >= total_len {
            return None;
        }
        let end = if end_s.is_empty() {
            total_len - 1
        } else {
            end_s.parse::<u64>().ok()?.min(total_len - 1)
        };
        if end < start {
            return None;
        }
        Some((start, end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_blocks_path_traversal_and_invalid_chars() {
        assert_eq!(sanitize_filename("../../evil.jpg"), "evil.jpg");
        assert_eq!(sanitize_filename(r"C:\Windows\System32\cmd.exe"), "cmd.exe");
        assert_eq!(sanitize_filename("photo:1*2?.jpg"), "photo_1_2_.jpg");
        assert_eq!(sanitize_filename("CON.txt"), "file_CON.txt");
        assert_eq!(sanitize_filename("..."), "file");
        assert_eq!(sanitize_filename("   "), "file");
        assert_eq!(sanitize_filename("Отпуск 2026.HEIC"), "Отпуск 2026.HEIC");
    }

    #[test]
    fn unique_dest_adds_suffix_without_overwrite() {
        let dir = std::env::temp_dir().join(format!("qrdrop_test_{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();

        let p0 = unique_dest_path(&dir, "img.jpg");
        assert_eq!(p0.file_name().unwrap(), "img.jpg");
        std::fs::write(&p0, b"a").unwrap();

        let p1 = unique_dest_path(&dir, "img.jpg");
        assert_eq!(p1.file_name().unwrap(), "img (1).jpg");
        std::fs::write(part_path_for(&p1), b"partial").unwrap();

        let p2 = unique_dest_path(&dir, "img.jpg");
        assert_eq!(p2.file_name().unwrap(), "img (2).jpg");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_range_handles_standard_and_edge_cases() {
        assert_eq!(parse_range_header("bytes=0-9", 100), Some((0, 9)));
        assert_eq!(parse_range_header("bytes=50-", 100), Some((50, 99)));
        assert_eq!(parse_range_header("bytes=-20", 100), Some((80, 99)));
        assert_eq!(parse_range_header("bytes=0-500", 100), Some((0, 99)));
        assert_eq!(parse_range_header("bytes=100-120", 100), None);
        assert_eq!(parse_range_header("bytes=0-1,2-3", 100), None);
        assert_eq!(parse_range_header("items=0-1", 100), None);
    }

    #[test]
    fn classify_recognizes_heic_and_mov() {
        assert_eq!(classify_file(Path::new("a.HEIC")).0, "image");
        assert_eq!(classify_file(Path::new("a.HEIC")).1, "image/heic");
        assert_eq!(classify_file(Path::new("clip.MOV")).0, "video");
        assert_eq!(classify_file(Path::new("clip.MOV")).1, "video/quicktime");
        assert_eq!(classify_file(Path::new("doc.pdf")).0, "other");
    }
}

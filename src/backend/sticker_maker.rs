//! Turns a picture, animated GIF/WebP, or video clip into a WhatsApp sticker:
//! a 512x512 WebP under WhatsApp's size limits (100 KB static, 500 KB animated)
//! with the chosen emojis embedded in WhatsApp's EXIF sticker metadata.

use std::io::Cursor;
use std::path::Path;

use crate::model::{StickerCrop, StickerSourceInspection, StickerSourceKind};

/// WhatsApp's sticker side, in pixels.
pub const SIDE: u32 = 512;
/// WhatsApp rejects still stickers larger than this.
const LIMIT: usize = 100 * 1024;
/// WhatsApp's servers refuse animated stickers heavier than 1 MB (HTTP 413),
/// so longer clips lose frames and quality until they fit.
const ANIMATED_LIMIT: usize = 980_000;
/// Longest animation read from a GIF or WebP, in milliseconds.
const MAX_ANIMATED_MS: u64 = 120_000;
/// Most frames read from a GIF or WebP.
const MAX_ANIMATED_FRAMES: usize = 1_200;

/// A picture's size and whether it has any transparent pixel.
pub fn inspect(bytes: &[u8]) -> Result<(u32, u32, bool), String> {
    let picture = image::load_from_memory(bytes)
        .map_err(|error| format!("This picture could not be read: {error}"))?;
    let transparent =
        picture.color().has_alpha() && picture.to_rgba8().pixels().any(|pixel| pixel[3] < 255);
    Ok((picture.width(), picture.height(), transparent))
}

/// Inspects a static image, animated GIF/WebP, or video file and produces a
/// preview image path, dimensions, transparency flag, and optional duration.
pub fn inspect_media(
    source: &Path,
    requested_kind: StickerSourceKind,
    cache_dir: &Path,
) -> Result<StickerSourceInspection, String> {
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let is_video = requested_kind == StickerSourceKind::Video
        || matches!(ext.as_str(), "mp4" | "webm" | "mov" | "mkv" | "avi" | "m4v");

    if is_video {
        return inspect_video(source, cache_dir);
    }

    let bytes = std::fs::read(source)
        .map_err(|error| format!("Não foi possível ler o arquivo: {error}"))?;
    let (width, height, transparent) = inspect(&bytes)?;
    let animated = is_animated_image(&bytes, &ext);
    let kind = if animated {
        StickerSourceKind::Animated
    } else {
        StickerSourceKind::Static
    };
    Ok(StickerSourceInspection {
        source: source.to_path_buf(),
        preview: source.to_path_buf(),
        kind,
        width,
        height,
        transparent,
        duration_secs: None,
        playable: None,
        peaks: Vec::new(),
    })
}

fn is_animated_image(bytes: &[u8], ext: &str) -> bool {
    if ext == "gif" || bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        use image::AnimationDecoder;
        if let Ok(decoder) = image::codecs::gif::GifDecoder::new(Cursor::new(bytes)) {
            let mut frames = decoder.into_frames();
            let first = frames.next();
            let second = frames.next();
            return first.is_some() && second.is_some();
        }
    }
    if ext == "webp" || (bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP") {
        if let Ok(decoder) = image::codecs::webp::WebPDecoder::new(Cursor::new(bytes)) {
            return decoder.has_animation();
        }
    }
    false
}

fn inspect_video(source: &Path, cache_dir: &Path) -> Result<StickerSourceInspection, String> {
    std::fs::create_dir_all(cache_dir).map_err(|error| error.to_string())?;
    let hash = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(source.to_string_lossy().as_bytes());
        if let Ok(meta) = std::fs::metadata(source) {
            h.update(meta.len().to_le_bytes());
        }
        let digest = h.finalize();
        digest[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let preview_path = cache_dir.join(format!("video-preview-{hash}.png"));

    if ffmpeg_available() {
        let duration = probe_video_duration_ffmpeg(source).unwrap_or(6.0).max(0.5);
        let status = crate::util::hidden_command("ffmpeg")
            .args(["-y", "-v", "error", "-ss", "0", "-i"])
            .arg(source)
            .args(["-frames:v", "1", "-f", "image2"])
            .arg(&preview_path)
            .status()
            .map_err(|error| format!("Erro ao executar ffmpeg: {error}"))?;
        if status.success() && preview_path.is_file() {
            let png = std::fs::read(&preview_path).map_err(|error| error.to_string())?;
            let (width, height, _) = inspect(&png)?;
            let playable = cache_dir.join(format!("video-play-v2-{hash}.mp4"));
            let playable =
                (playable.is_file() || playable_copy(source, &playable)).then_some(playable);
            return Ok(StickerSourceInspection {
                source: source.to_path_buf(),
                preview: preview_path,
                kind: StickerSourceKind::Video,
                width,
                height,
                transparent: false,
                duration_secs: Some(duration),
                playable,
                peaks: peaks(source, PEAKS),
            });
        }
    }

    // In-process H.264 MP4 fallback (works on Windows/macOS/Linux without ffmpeg).
    let bytes =
        std::fs::read(source).map_err(|error| format!("Não foi possível ler o vídeo: {error}"))?;
    if let Some(poster) = crate::animation::poster(&bytes) {
        let width = poster.width.max(1);
        let height = poster.height.max(1);
        let duration = (poster.seconds as f32).max(1.0);
        if let Some(rgb) = poster.picture {
            rgb.save(&preview_path)
                .map_err(|error| format!("Não foi possível gerar prévia do vídeo: {error}"))?;
            let (pw, ph) = rgb.dimensions();
            return Ok(StickerSourceInspection {
                source: source.to_path_buf(),
                preview: preview_path,
                kind: StickerSourceKind::Video,
                width: pw.max(width),
                height: ph.max(height),
                transparent: false,
                duration_secs: Some(duration),
                playable: Some(source.to_path_buf()),
                peaks: Vec::new(),
            });
        }
    }

    Err(
        "Não foi possível abrir este vídeo. Instale o ffmpeg ou escolha um arquivo MP4 (H.264)."
            .to_owned(),
    )
}

fn ffmpeg_available() -> bool {
    crate::util::hidden_command("ffmpeg")
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn probe_video_duration_ffmpeg(source: &Path) -> Option<f32> {
    let out = crate::util::hidden_command("ffmpeg")
        .arg("-i")
        .arg(source)
        .output()
        .ok()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    for line in stderr.lines() {
        if let Some(idx) = line.find("Duration:") {
            let rest = line[idx + "Duration:".len()..].trim();
            let token = rest.split(',').next()?.trim();
            let parts: Vec<&str> = token.split(':').collect();
            if parts.len() == 3 {
                let h: f32 = parts[0].parse().ok()?;
                let m: f32 = parts[1].parse().ok()?;
                let s: f32 = parts[2].parse().ok()?;
                return Some(h * 3600.0 + m * 60.0 + s);
            }
        }
    }
    None
}

/// Bars drawn in the sticker maker's timeline.
const PEAKS: usize = 240;
/// Longest stretch of a file the sticker maker previews, in seconds.
const PREVIEW_SECS: u32 = 600;

/// Writes a small H.264/AAC MP4 of a video for the built-in player.
fn playable_copy(source: &Path, out: &Path) -> bool {
    let ok = crate::util::hidden_command("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(source)
        .args(["-t", &PREVIEW_SECS.to_string()])
        .args([
            "-vf",
            "scale='min(360,iw)':-2,fps=24",
            "-c:v",
            "libx264",
            "-profile:v",
            "baseline",
            "-preset",
            "veryfast",
            "-crf",
            "30",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "96k",
            "-ac",
            "2",
            "-movflags",
            "+faststart",
        ])
        .arg(out)
        .status()
        .is_ok_and(|status| status.success());
    if !ok {
        let _ = std::fs::remove_file(out);
    }
    ok && out.is_file()
}

/// Loudness of a file's sound in `buckets` steps from start to end, 0 to 1;
/// empty when it has no sound.
pub fn peaks(source: &Path, buckets: usize) -> Vec<f32> {
    let Ok(output) = crate::util::hidden_command("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(source)
        .args(["-t", &PREVIEW_SECS.to_string()])
        .args(["-vn", "-ac", "1", "-ar", "2000", "-f", "s16le", "pipe:1"])
        .output()
    else {
        return Vec::new();
    };
    let samples: Vec<f32> = output
        .stdout
        .chunks_exact(2)
        .map(|pair| (i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.0).abs())
        .collect();
    if samples.is_empty() || buckets == 0 {
        return Vec::new();
    }
    let size = samples.len().div_ceil(buckets).max(1);
    let mut bars: Vec<f32> = samples
        .chunks(size)
        .map(|chunk| chunk.iter().copied().fold(0.0, f32::max))
        .collect();
    let loudest = bars.iter().copied().fold(0.0, f32::max);
    if loudest > 0.0 {
        for bar in &mut bars {
            *bar /= loudest;
        }
    }
    bars
}

/// Reads a sound picked for a sticker: its length, a playable Ogg/Opus copy
/// and its loudness, so the part that should play can be chosen by ear.
pub fn inspect_sound(
    source: &Path,
    cache_dir: &Path,
) -> Result<crate::model::StickerSoundChoice, String> {
    let duration = sound_duration(source)?;
    std::fs::create_dir_all(cache_dir).map_err(|error| error.to_string())?;
    let hash = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(source.to_string_lossy().as_bytes());
        if let Ok(meta) = std::fs::metadata(source) {
            h.update(meta.len().to_le_bytes());
        }
        let digest = h.finalize();
        digest[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let preview = cache_dir.join(format!("sound-preview-{hash}.ogg"));
    if !preview.is_file() {
        let output = crate::util::hidden_command("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(source)
            .args(["-t", &PREVIEW_SECS.to_string()])
            .args([
                "-vn", "-ac", "1", "-ar", "48000", "-c:a", "libopus", "-b:a", "32000", "-f", "ogg",
            ])
            .arg(&preview)
            .output()
            .map_err(|error| format!("Erro ao executar ffmpeg: {error}"))?;
        if !output.status.success() || !preview.is_file() {
            let _ = std::fs::remove_file(&preview);
            return Err("Esse arquivo não tem som que dê pra usar.".to_owned());
        }
    }
    let name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let length = duration.map_or(10.0, |total| total.clamp(0.5, 15.0));
    Ok(crate::model::StickerSoundChoice {
        path: source.to_path_buf(),
        name,
        duration_secs: duration,
        peaks: peaks(&preview, PEAKS),
        preview,
        start: 0.0,
        length,
    })
}

/// WhatsApp refuses a sticker sound heavier than this.
const MAX_SOUND_BYTES: u64 = 1_000_000;

/// Length in seconds of an audio or video file, read with ffmpeg.
pub fn sound_duration(source: &Path) -> Result<Option<f32>, String> {
    if !ffmpeg_available() {
        return Err("Para figurinha com som é preciso ter o ffmpeg instalado.".to_owned());
    }
    Ok(probe_video_duration_ffmpeg(source))
}

/// Turns part of an audio or video file into the mono Ogg/Opus clip WhatsApp
/// plays with a sticker, sized to stay under 1 MB. Returns its length in
/// whole seconds, or `None` when the file has no sound at all.
pub fn make_sound(
    source: &Path,
    start: f32,
    length: Option<f32>,
    out: &Path,
) -> Result<Option<u32>, String> {
    if !ffmpeg_available() {
        return Err("Para figurinha com som é preciso ter o ffmpeg instalado.".to_owned());
    }
    let total = probe_video_duration_ffmpeg(source);
    let length = match (length, total) {
        (Some(length), Some(total)) => length.min((total - start).max(0.1)),
        (Some(length), None) => length,
        (None, Some(total)) => (total - start).max(0.1),
        (None, None) => 60.0,
    }
    .max(0.1);
    // Same budget as WhatsApp Web: 12 to 32 kbit/s, whatever keeps it under 1 MB.
    let bitrate = ((0.9 * MAX_SOUND_BYTES as f32 * 8.0) / length).clamp(12_000.0, 32_000.0) as u32;
    if bitrate as f32 / 8.0 * length > 0.97 * MAX_SOUND_BYTES as f32 {
        return Err(format!(
            "Com {length:.0} s o som não cabe em 1 MB, o limite do WhatsApp. Use um trecho menor."
        ));
    }
    let _ = std::fs::remove_file(out);
    let output = crate::util::hidden_command("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-ss"])
        .arg(format!("{start:.3}"))
        .arg("-t")
        .arg(format!("{length:.3}"))
        .arg("-i")
        .arg(source)
        .args([
            "-vn",
            "-sn",
            "-dn",
            "-map_metadata",
            "-1",
            "-ac",
            "1",
            "-ar",
            "48000",
            "-c:a",
            "libopus",
            "-application",
            "voip",
            "-vbr",
            "on",
            "-b:a",
        ])
        .arg(bitrate.to_string())
        .args(["-f", "ogg"])
        .arg(out)
        .output()
        .map_err(|error| format!("Erro ao executar ffmpeg: {error}"))?;
    let made = std::fs::metadata(out).map(|meta| meta.len()).unwrap_or(0);
    if !output.status.success() || made == 0 {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let _ = std::fs::remove_file(out);
        if stderr.contains("does not contain any stream")
            || stderr.contains("matches no streams")
            || stderr.contains("Output file is empty")
            || (output.status.success() && made == 0)
        {
            return Ok(None);
        }
        return Err(format!(
            "Não foi possível converter o som: {}",
            stderr.lines().last().unwrap_or("erro desconhecido")
        ));
    }
    if made > MAX_SOUND_BYTES {
        let _ = std::fs::remove_file(out);
        return Err(format!(
            "O som ficou com {} KB e o WhatsApp aceita até 1000 KB. Use um trecho menor.",
            made / 1000
        ));
    }
    Ok(Some((length.ceil() as u32).max(1)))
}

/// Makes a still sticker from image bytes. Without `transparent`, see-through areas become white.
pub fn make(
    bytes: &[u8],
    crop: StickerCrop,
    transparent: bool,
    emojis: &[String],
) -> Result<Vec<u8>, String> {
    let picture = image::load_from_memory(bytes)
        .map_err(|error| format!("This picture could not be read: {error}"))?
        .to_rgba8();
    let sticker = crop_and_scale(&picture, crop, transparent);
    let webp = encode(&sticker)?;
    Ok(attach_metadata(&webp, emojis))
}

/// Creates a static, animated, or video sticker according to `kind`.
/// Returns `(webp_bytes, is_animated)`.
pub fn make_media(
    source: &Path,
    kind: StickerSourceKind,
    crop: StickerCrop,
    transparent: bool,
    trim_start: f32,
    trim_duration: f32,
    emojis: &[String],
) -> Result<(Vec<u8>, bool), String> {
    match kind {
        StickerSourceKind::Static => {
            let bytes = std::fs::read(source).map_err(|error| error.to_string())?;
            Ok((make(&bytes, crop, transparent, emojis)?, false))
        }
        StickerSourceKind::Animated => {
            let bytes = std::fs::read(source).map_err(|error| error.to_string())?;
            let frames = decode_animated_image(&bytes)?;
            if frames.len() <= 1 {
                return Ok((make(&bytes, crop, transparent, emojis)?, false));
            }
            let webp = encode_animated_frames(&frames, crop, transparent)?;
            Ok((attach_metadata(&webp, emojis), true))
        }
        StickerSourceKind::Video => {
            let webp = make_video_sticker(source, crop, trim_start, trim_duration)?;
            Ok((attach_metadata(&webp, emojis), true))
        }
    }
}

fn attach_metadata(webp: &[u8], emojis: &[String]) -> Vec<u8> {
    let info = crate::sticker_meta::StickerInfo {
        pack_id: "zapfast-plus".to_owned(),
        pack_name: "ZapFast Plus".to_owned(),
        emojis: emojis.to_vec(),
        ..Default::default()
    };
    crate::sticker_meta::write(webp, &info).unwrap_or_else(|| webp.to_vec())
}

fn crop_and_scale(
    picture: &image::RgbaImage,
    crop: StickerCrop,
    transparent: bool,
) -> image::RgbaImage {
    let crop = crop.clamped(picture.width(), picture.height());
    let square =
        image::imageops::crop_imm(picture, crop.x, crop.y, crop.side, crop.side).to_image();
    let mut sticker =
        image::imageops::resize(&square, SIDE, SIDE, image::imageops::FilterType::Lanczos3);
    if !transparent {
        for pixel in sticker.pixels_mut() {
            let alpha = f32::from(pixel[3]) / 255.0;
            for channel in 0..3 {
                pixel[channel] =
                    (f32::from(pixel[channel]) * alpha + 255.0 * (1.0 - alpha)).round() as u8;
            }
            pixel[3] = 255;
        }
    }
    sticker
}

/// Decodes frames and delays (in ms) from an animated GIF or animated WebP.
fn decode_animated_image(bytes: &[u8]) -> Result<Vec<(image::RgbaImage, u32)>, String> {
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        use image::AnimationDecoder;
        let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(bytes))
            .map_err(|error| format!("Não foi possível decodificar o GIF: {error}"))?;
        let mut frames = Vec::new();
        let mut elapsed = 0u64;
        for frame in decoder.into_frames() {
            let frame = frame.map_err(|error| format!("Erro em quadro do GIF: {error}"))?;
            let (num, den) = frame.delay().numer_denom_ms();
            let delay = if den == 0 { 100 } else { (num / den).max(20) };
            frames.push((frame.into_buffer(), delay));
            elapsed += u64::from(delay);
            if elapsed >= MAX_ANIMATED_MS || frames.len() >= MAX_ANIMATED_FRAMES {
                break;
            }
        }
        return Ok(frames);
    }

    if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let decoder = webp_animation::Decoder::new(bytes)
            .map_err(|error| format!("Não foi possível decodificar o WebP animado: {error:?}"))?;
        let mut frames = Vec::new();
        let mut last_ts = 0i32;
        for frame in decoder.into_iter() {
            let (w, h) = frame.dimensions();
            let Some(rgba) = image::RgbaImage::from_raw(w, h, frame.data().to_vec()) else {
                continue;
            };
            let ts = frame.timestamp();
            let delay = (ts - last_ts).clamp(20, 2000) as u32;
            last_ts = ts;
            frames.push((rgba, delay));
            if ts as u64 >= MAX_ANIMATED_MS || frames.len() >= MAX_ANIMATED_FRAMES {
                break;
            }
        }
        if !frames.is_empty() {
            return Ok(frames);
        }
    }

    let picture = image::load_from_memory(bytes)
        .map_err(|error| format!("Não foi possível abrir a imagem: {error}"))?
        .to_rgba8();
    Ok(vec![(picture, 100)])
}

/// Encodes RGBA frames into a 512x512 animated WebP within WhatsApp's 500 KB limit.
fn encode_animated_frames(
    raw_frames: &[(image::RgbaImage, u32)],
    crop: StickerCrop,
    transparent: bool,
) -> Result<Vec<u8>, String> {
    let prepared: Vec<(image::RgbaImage, u32)> = raw_frames
        .iter()
        .map(|(img, delay)| {
            (
                crop_and_scale(img, crop, transparent),
                (*delay).clamp(20, 2000),
            )
        })
        .collect();

    let mut smallest = Vec::new();
    for (stride, quality) in [
        (1usize, 75.0f32),
        (1, 55.0),
        (2, 50.0),
        (2, 35.0),
        (3, 25.0),
        (4, 20.0),
        (6, 15.0),
        (8, 10.0),
    ] {
        let webp = encode_webp_animation(&prepared, stride, quality)?;
        if webp.len() <= ANIMATED_LIMIT {
            return Ok(webp);
        }
        smallest = webp;
    }
    if smallest.is_empty() {
        return Err("Não foi possível codificar a figurinha animada".to_owned());
    }
    Ok(smallest)
}

fn encode_webp_animation(
    frames: &[(image::RgbaImage, u32)],
    stride: usize,
    quality: f32,
) -> Result<Vec<u8>, String> {
    use webp_animation::prelude::*;
    let mut encoder = Encoder::new_with_options(
        (SIDE, SIDE),
        EncoderOptions {
            encoding_config: Some(EncodingConfig {
                quality,
                encoding_type: EncodingType::Lossy(LossyEncodingConfig::default()),
                ..Default::default()
            }),
            ..Default::default()
        },
    )
    .map_err(|error| format!("Erro ao inicializar WebP animado: {error:?}"))?;

    let mut clock = 0i32;
    let mut idx = 0usize;
    let mut added = 0usize;
    while idx < frames.len() {
        let (img, _) = &frames[idx];
        let mut delay = 0u32;
        for step in 0..stride {
            if let Some((_, d)) = frames.get(idx + step) {
                delay = delay.saturating_add(*d);
            }
        }
        encoder
            .add_frame(img.as_raw(), clock)
            .map_err(|error| format!("Erro ao adicionar quadro WebP: {error:?}"))?;
        clock = clock.saturating_add(delay.clamp(20, 4000) as i32);
        added += 1;
        idx += stride.max(1);
    }
    if added == 0 {
        return Err("Nenhum quadro disponível para a figurinha animada".to_owned());
    }
    let data = encoder
        .finalize(clock)
        .map_err(|error| format!("Erro ao finalizar WebP animado: {error:?}"))?;
    Ok(data.to_vec())
}

fn make_video_sticker(
    source: &Path,
    crop: StickerCrop,
    trim_start: f32,
    trim_duration: f32,
) -> Result<Vec<u8>, String> {
    let start = trim_start.max(0.0);
    let duration = trim_duration.max(0.5);

    if ffmpeg_available() {
        let filter_base = format!(
            "crop={}:{}:{}:{},scale={SIDE}:{SIDE}:flags=lanczos",
            crop.side.max(1),
            crop.side.max(1),
            crop.x,
            crop.y
        );
        let mut smallest = Vec::new();
        // About 150 frames fit in 1 MB, so a long clip starts at fewer frames
        // per second instead of trying every finer step first.
        const LADDER: [(u32, u32); 10] = [
            (15, 75),
            (12, 60),
            (10, 50),
            (8, 40),
            (6, 32),
            (5, 26),
            (4, 22),
            (3, 18),
            (2, 14),
            (1, 10),
        ];
        let budget = (150.0 / duration).floor() as u32;
        let first = LADDER
            .iter()
            .position(|(fps, _)| *fps <= budget.max(1))
            .unwrap_or(LADDER.len() - 1);
        for &(fps, quality) in &LADDER[first..] {
            let vf = format!("{filter_base},fps={fps}");
            let output = crate::util::hidden_command("ffmpeg")
                .args([
                    "-v",
                    "error",
                    "-ss",
                    &format!("{start:.2}"),
                    "-t",
                    &format!("{duration:.2}"),
                    "-i",
                ])
                .arg(source)
                .args([
                    "-vf",
                    &vf,
                    "-vcodec",
                    "libwebp",
                    "-loop",
                    "0",
                    "-preset",
                    "default",
                    "-an",
                    "-q:v",
                    &quality.to_string(),
                    "-f",
                    "webp",
                    "pipe:1",
                ])
                .output()
                .map_err(|error| format!("Erro ao converter vídeo com ffmpeg: {error}"))?;
            if !output.status.success() || output.stdout.is_empty() {
                let err = String::from_utf8_lossy(&output.stderr);
                return Err(format!("Falha ao converter vídeo: {}", err.trim()));
            }
            if output.stdout.len() <= ANIMATED_LIMIT {
                return Ok(output.stdout);
            }
            smallest = output.stdout;
        }
        if !smallest.is_empty() {
            return Ok(smallest);
        }
    }

    // In-process H.264 MP4 fallback when ffmpeg is not installed.
    let bytes =
        std::fs::read(source).map_err(|error| format!("Não foi possível ler o vídeo: {error}"))?;
    let (_, _, _, all_frames) = crate::animation::decode_mp4_rgba(&bytes, 240).ok_or_else(|| {
        "Não foi possível decodificar este vídeo sem ffmpeg. Instale o ffmpeg para converter vídeos em figurinhas.".to_owned()
    })?;
    let start_ms = (start * 1000.0) as u64;
    let end_ms = ((start + duration) * 1000.0) as u64;
    let mut elapsed = 0u64;
    let mut clipped = Vec::new();
    for (img, delay) in all_frames {
        if elapsed + u64::from(delay) >= start_ms && elapsed <= end_ms {
            clipped.push((img, delay));
        }
        elapsed += u64::from(delay);
        if elapsed > end_ms {
            break;
        }
    }
    if clipped.is_empty() {
        return Err("O trecho selecionado do vídeo não contém quadros.".to_owned());
    }
    encode_animated_frames(&clipped, crop, false)
}

/// A lossy still WebP, lowering quality until it fits WhatsApp's limit.
fn encode(sticker: &image::RgbaImage) -> Result<Vec<u8>, String> {
    let mut smallest = Vec::new();
    for quality in [85.0, 70.0, 55.0, 40.0, 25.0] {
        let webp = encode_at(sticker, quality)?;
        if webp.len() <= LIMIT {
            return Ok(webp);
        }
        smallest = webp;
    }
    Ok(smallest)
}

/// One pass of libwebp's simple lossy encoder, which keeps the alpha channel.
fn encode_at(sticker: &image::RgbaImage, quality: f32) -> Result<Vec<u8>, String> {
    let (width, height) = sticker.dimensions();
    let mut output: *mut u8 = std::ptr::null_mut();
    // SAFETY: the buffer holds width * height RGBA pixels with a stride of
    // width * 4, and libwebp allocates `output`, which is copied out and
    // released with WebPFree before returning.
    let bytes = unsafe {
        let size = libwebp_sys::WebPEncodeRGBA(
            sticker.as_raw().as_ptr(),
            width as i32,
            height as i32,
            (width * 4) as i32,
            quality,
            &mut output,
        );
        if output.is_null() {
            return Err("Could not encode the sticker".to_owned());
        }
        let bytes = std::slice::from_raw_parts(output, size).to_vec();
        libwebp_sys::WebPFree(output.cast());
        bytes
    };
    if bytes.is_empty() {
        return Err("Could not encode the sticker".to_owned());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32, see_through: bool) -> Vec<u8> {
        use image::ImageEncoder;
        let picture = image::RgbaImage::from_fn(width, height, |x, _| {
            let alpha = if see_through && x < width / 2 { 0 } else { 255 };
            image::Rgba([200, (x % 256) as u8, 40, alpha])
        });
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(&picture, width, height, image::ExtendedColorType::Rgba8)
            .expect("encodes");
        bytes
    }

    fn animated_gif(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            for step in 0..3u8 {
                let frame_img =
                    image::RgbaImage::from_fn(u32::from(width), u32::from(height), |x, _| {
                        image::Rgba([step * 80, (x % 255) as u8, 120, 255])
                    });
                let frame = image::Frame::from_parts(
                    frame_img,
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(80, 1),
                );
                encoder.encode_frame(frame).expect("encodes frame");
            }
        }
        bytes
    }

    #[test]
    fn a_picture_becomes_a_still_512_pixel_sticker_with_its_emojis() {
        let source = png(800, 600, true);
        assert_eq!(inspect(&source).expect("reads"), (800, 600, true));
        let crop = StickerCrop::centered(800, 600);
        assert_eq!((crop.x, crop.y, crop.side), (100, 0, 600));
        let sticker = make(&source, crop, true, &["🎨".to_owned()]).expect("makes");
        assert!(sticker.len() <= LIMIT);
        let decoder =
            image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(&sticker)).expect("webp");
        assert!(!decoder.has_animation(), "a still sticker");
        let picture = image::load_from_memory(&sticker)
            .expect("decodes")
            .to_rgba8();
        assert_eq!(picture.dimensions(), (SIDE, SIDE));
        assert!(
            picture.get_pixel(5, 256)[3] < 16,
            "the see-through half stays"
        );
        assert_eq!(crate::sticker_meta::emojis(&sticker), vec!["🎨"]);
    }

    #[test]
    fn without_transparency_the_background_turns_white() {
        let source = png(64, 64, true);
        let sticker = make(&source, StickerCrop::centered(64, 64), false, &[]).expect("makes");
        let picture = image::load_from_memory(&sticker)
            .expect("decodes")
            .to_rgba8();
        let corner = picture.get_pixel(5, 256);
        assert_eq!(corner[3], 255);
        assert!(corner[0] > 240 && corner[1] > 240 && corner[2] > 240);
        assert!(!inspect(&png(8, 8, false)).expect("reads").2);
    }

    #[test]
    fn an_animated_gif_becomes_a_512_pixel_animated_webp_sticker() {
        let dir = tempfile::tempdir().expect("temp");
        let gif_path = dir.path().join("wave.gif");
        std::fs::write(&gif_path, animated_gif(64, 48)).expect("writes gif");
        let inspected = inspect_media(&gif_path, StickerSourceKind::Animated, dir.path())
            .expect("inspects gif");
        assert_eq!(inspected.kind, StickerSourceKind::Animated);
        assert_eq!((inspected.width, inspected.height), (64, 48));

        let (webp, animated) = make_media(
            &gif_path,
            StickerSourceKind::Animated,
            StickerCrop::centered(64, 48),
            true,
            0.0,
            5.0,
            &["🔥".to_owned()],
        )
        .expect("makes animated sticker");
        assert!(animated);
        assert!(webp.len() <= ANIMATED_LIMIT);
        let decoder =
            image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(&webp)).expect("webp");
        assert!(decoder.has_animation());
        assert_eq!(image::ImageDecoder::dimensions(&decoder), (SIDE, SIDE));
        assert_eq!(crate::sticker_meta::emojis(&webp), vec!["🔥"]);
    }

    #[test]
    fn a_sound_becomes_a_small_ogg_opus_clip_and_a_silent_video_has_none() {
        if !ffmpeg_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("temp");
        let tone = dir.path().join("tone.mp3");
        let silent = dir.path().join("silent.mp4");
        for (args, out) in [
            (
                vec!["-f", "lavfi", "-i", "sine=frequency=440:duration=8"],
                &tone,
            ),
            (
                vec![
                    "-f",
                    "lavfi",
                    "-i",
                    "color=c=red:s=64x64:d=2",
                    "-pix_fmt",
                    "yuv420p",
                ],
                &silent,
            ),
        ] {
            let status = crate::util::hidden_command("ffmpeg")
                .args(["-hide_banner", "-loglevel", "error", "-y"])
                .args(args)
                .arg(out)
                .status()
                .expect("ffmpeg");
            assert!(status.success());
        }
        let clip = dir.path().join("clip.ogg");
        let seconds = make_sound(&tone, 2.0, Some(3.0), &clip).expect("sound");
        assert_eq!(seconds, Some(3));
        let bytes = std::fs::read(&clip).expect("clip");
        assert!(bytes.starts_with(b"OggS"));
        assert!(bytes.windows(8).any(|w| w == b"OpusHead"));
        assert!(bytes.len() < 1_000_000);
        let length = sound_duration(&clip).expect("probe").expect("length");
        assert!((length - 3.0).abs() < 0.3, "{length}");

        let none = dir.path().join("none.ogg");
        assert_eq!(make_sound(&silent, 0.0, Some(2.0), &none), Ok(None));
    }

    #[test]
    fn a_long_video_clip_is_kept_whole_and_still_fits_in_one_megabyte() {
        if !ffmpeg_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("temp");
        let mp4_path = dir.path().join("long.mp4");
        let status = crate::util::hidden_command("ffmpeg")
            .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
            .arg("testsrc=duration=20:size=320x240:rate=25")
            .args(["-pix_fmt", "yuv420p"])
            .arg(&mp4_path)
            .status()
            .expect("ffmpeg");
        assert!(status.success());
        let inspected =
            inspect_media(&mp4_path, StickerSourceKind::Video, dir.path()).expect("inspects video");
        assert!(
            inspected
                .playable
                .as_ref()
                .is_some_and(|path| path.is_file())
        );
        let (webp, animated) = make_media(
            &mp4_path,
            StickerSourceKind::Video,
            StickerCrop::centered(320, 240),
            false,
            0.0,
            20.0,
            &[],
        )
        .expect("makes a 20 second sticker");
        assert!(animated);
        assert!(webp.len() <= ANIMATED_LIMIT, "{} bytes", webp.len());
        let mut last = 0;
        for frame in webp_animation::Decoder::new(&webp).expect("decodes") {
            last = frame.timestamp();
        }
        assert!(last >= 18_000, "plays for {last} ms, not the whole clip");
    }

    #[test]
    fn a_video_clip_becomes_a_512_pixel_animated_webp_sticker() {
        if !ffmpeg_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("temp");
        let mp4_path = dir.path().join("clip.mp4");
        let status = crate::util::hidden_command("ffmpeg")
            .args([
                "-y",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=1.5:size=160x120:rate=10",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&mp4_path)
            .status()
            .expect("ffmpeg");
        assert!(status.success(), "ffmpeg generated test mp4");

        let inspected =
            inspect_media(&mp4_path, StickerSourceKind::Video, dir.path()).expect("inspects video");
        assert_eq!(inspected.kind, StickerSourceKind::Video);
        assert!(inspected.preview.is_file());
        assert_eq!((inspected.width, inspected.height), (160, 120));
        assert!(inspected.duration_secs.unwrap_or(0.0) >= 1.0);

        let (webp, animated) = make_media(
            &mp4_path,
            StickerSourceKind::Video,
            StickerCrop::centered(160, 120),
            false,
            0.0,
            1.2,
            &["🎬".to_owned()],
        )
        .expect("makes video sticker");
        assert!(animated);
        assert!(webp.len() <= ANIMATED_LIMIT);
        let decoder =
            image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(&webp)).expect("webp");
        assert!(decoder.has_animation());
        assert_eq!(image::ImageDecoder::dimensions(&decoder), (SIDE, SIDE));
        assert_eq!(crate::sticker_meta::emojis(&webp), vec!["🎬"]);
    }
}

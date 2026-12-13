//! EasyWorship 2009 schedule files (`.ews`).
//!
//! Layout from Gerrit Meinders' "ews file format" specification
//! (github.com/meinders/lithium-ews, `docs/ews file format.md` at fa54db1a, GFDL 1.3) and
//! OpenLP's reader (gitlab.com/openlp/openlp, `openlp/plugins/songs/lib/importers/easyworship.py`
//! at 19743f9c), checked against real schedules from both projects' test suites (listed in
//! docs/workflow.md, "Real-world test documents"):
//!
//! - A 38-byte file type ("EasyWorship Schedule File Version    5", "...    3" or "...  1.6"),
//!   then the entry count (i32) and entry size (i16) at 56/60, 48/52 or 40/44, and the entries
//!   straight after that.
//! - Each entry is a fixed-size record: title (0), media file (51), author (307), copyright (358),
//!   administrator (459), background (510-790), a pointer to the entry's content (800), the
//!   content type (820) and, in version 5 records, the song number (1410). Strings are
//!   NUL-terminated Windows-1252; EasyWorship sometimes fills an empty copyright with `¯`.
//! - Song and scripture content, at that pointer: an i32 length, then zlib-compressed RTF.
//! - Presentation content: the PowerPoint file itself (a u64 length, then the `.pptx`), followed by
//!   EasyWorship's own `$ezwppstream$` stream of JPEG previews, one per slide.
//!
//! The content of every entry sits after all the records, which is why the old reader (which
//! expected each song's words right after its own record) only ever read single-song files.
//!
//! Not imported: video, live video, image, audio and web entries (their files live on the
//! computer that made the schedule; nothing of them is in the `.ews`), gradient backgrounds and
//! per-entry font overrides (no real sample to check them against).

use std::io::Read;
use std::path::Path;

use crate::core::models::{CcliMetadata, ScheduleItem, Slide, SlideBackground};
use crate::storage::rtf;

const CONTENT_SONG: i32 = 1;
const CONTENT_SCRIPTURE: i32 = 2;
const CONTENT_PRESENTATION: i32 = 3;

/// The items of an `.ews` schedule, or `None` when the bytes aren't a schedule this reader
/// understands (the caller then falls back to its older heuristics).
pub(crate) fn parse_ews_schedule(bytes: &[u8], media_dir: &Path) -> Option<Vec<ScheduleItem>> {
    let file_type = bytes.get(..38)?;
    let (count_at, size_at) = if file_type.ends_with(b"Version    5") {
        (56, 60)
    } else if file_type.ends_with(b"Version    3") {
        (48, 52)
    } else if file_type.ends_with(b"Version  1.6") {
        (40, 44)
    } else {
        return None;
    };
    let count = i32_at(bytes, count_at)?;
    let size = u16::from_le_bytes(bytes.get(size_at..size_at + 2)?.try_into().ok()?) as usize;
    if !(1..=10_000).contains(&count) || size < 824 {
        return None;
    }
    let first = size_at + 2;
    let mut items = Vec::new();
    for n in 0..count as usize {
        let start = first + n * size;
        let entry = bytes.get(start..start + size)?;
        if let Some(item) = read_entry(bytes, entry, media_dir) {
            items.push(item);
        }
    }
    Some(items)
}

fn read_entry(file: &[u8], entry: &[u8], media_dir: &Path) -> Option<ScheduleItem> {
    let title = cstr(entry, 0, 50);
    let author = cstr(entry, 307, 50);
    let copyright = cstr(entry, 358, 100);
    let admin = cstr(entry, 459, 50);
    let song_number = cstr(entry, 1410, 10);
    let pointer = i32_at(entry, 800).filter(|p| *p > 0)? as usize;
    let background = entry_background(entry, media_dir);

    let (item_type, mut slides, arrangement) = match i32_at(entry, 820)? {
        CONTENT_SONG => {
            let (slides, arrangement) = super::ewsx::ews_sections_to_slides(&text_content(file, pointer)?);
            ("song", slides, arrangement)
        }
        CONTENT_SCRIPTURE => {
            // The specification says scripture is stored like song text. No real schedule with a
            // passage has been found to check that, so each paragraph simply becomes a slide.
            let text = text_content(file, pointer)?;
            let slides: Vec<Slide> = text
                .split("\n\n")
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .enumerate()
                .map(|(i, p)| Slide { text: p.to_string(), label: Some(format!("Slide {}", i + 1)), tag: Some(format!("S{}", i + 1)), ..Default::default() })
                .collect();
            let arrangement = crate::core::models::identity_arrangement(&slides);
            ("scripture", slides, arrangement)
        }
        CONTENT_PRESENTATION => {
            let slides = presentation_slides(file, pointer, &title, media_dir)?;
            let arrangement = crate::core::models::identity_arrangement(&slides);
            ("presentation", slides, arrangement)
        }
        _ => return None,
    };
    if slides.is_empty() {
        return None;
    }

    if item_type == "song" {
        let copyright = match (copyright.is_empty(), admin.is_empty()) {
            (_, true) => copyright,
            (true, false) => format!("Administered by {admin}"),
            (false, false) => format!("{copyright}, Administered by {admin}"),
        };
        if !copyright.is_empty() || !song_number.is_empty() {
            let ccli = CcliMetadata {
                song_title: Some(title.clone()),
                author: (!author.is_empty()).then(|| author.clone()),
                copyright: (!copyright.is_empty()).then_some(copyright),
                ccli_number: (!song_number.is_empty()).then_some(song_number),
                public_domain: None,
            };
            for slide in &mut slides {
                slide.ccli_metadata = Some(ccli.clone());
            }
        }
    }
    if let Some((legacy, bg)) = background {
        for slide in &mut slides {
            // A presentation slide that brought its own picture keeps it.
            if slide.background_v2.is_none() {
                slide.background = Some(legacy.clone());
                slide.background_v2 = Some(bg.clone());
            }
        }
    }

    Some(ScheduleItem {
        id: format!("item_{}", uuid::Uuid::new_v4()),
        title,
        item_type: item_type.to_string(),
        author_or_ref: author,
        arrangement,
        slides,
        background: None,
        theme_name: None,
        is_expanded: false,
        is_section_header: false,
        subtitle: None,
        notes: None,
        default_slide_duration_seconds: None,
        slideshow_loop: false,
        licensed: None,
    })
}

/// The entry's own background, when it has one: a colour, or a picture or video that's already in
/// the media folder under the same file name. The `.ews` only holds the path on the computer that
/// made it, so a file that isn't here is left out rather than pointed at.
fn entry_background(entry: &[u8], media_dir: &Path) -> Option<(String, SlideBackground)> {
    let set = *entry.get(510)? != 0;
    let use_default = *entry.get(511)? != 0;
    if !set || use_default {
        return None;
    }
    match i32_at(entry, 512)? {
        0 => {
            let c = entry.get(516..519)?;
            let hex = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            Some((hex.clone(), SlideBackground::Solid(hex)))
        }
        kind @ (2 | 3 | 4) => {
            let path = cstr(entry, 536, 255);
            let name = path.rsplit(['\\', '/']).next()?.trim();
            if name.is_empty() || name == "." || name == ".." || !media_dir.join(name).is_file() {
                return None;
            }
            let url = format!("/media/images/{name}");
            let bg = if kind == 4 {
                SlideBackground::Video { file_path: url.clone(), loop_playback: true, is_muted: false }
            } else {
                SlideBackground::Image { file_path: url.clone(), opacity: 1.0 }
            };
            Some((url, bg))
        }
        _ => None,
    }
}

/// Song or scripture text: an i32 length, then a zlib stream of RTF (EasyWorship's own) or plain
/// text in braces (what lithium-ews writes). Returned as plain text, one line per line.
fn text_content(file: &[u8], pointer: usize) -> Option<String> {
    let len = i32_at(file, pointer).filter(|l| *l > 0)? as usize;
    let compressed = file.get(pointer + 4..(pointer + 4 + len).min(file.len()))?;
    let mut raw = Vec::new();
    flate2::read::ZlibDecoder::new(compressed)
        .take(crate::storage::media_sniff::MAX_ZIP_TEXT_BYTES)
        .read_to_end(&mut raw)
        .ok()?;
    let text: String = raw.iter().map(|&b| rtf::cp1252_to_char(b)).collect();
    let trimmed = text.trim();
    if trimmed.starts_with("{\\rtf") {
        Some(rtf::parse_rtf(trimmed).text_with_blank_lines())
    } else {
        let inner = trimmed.strip_prefix('{').unwrap_or(trimmed);
        Some(inner.strip_suffix('}').unwrap_or(inner).replace("\r\n", "\n"))
    }
}

/// A presentation's slides: from the PowerPoint file kept in the schedule when it can be read, else
/// one slide per JPEG preview EasyWorship stored alongside it.
fn presentation_slides(file: &[u8], pointer: usize, title: &str, media_dir: &Path) -> Option<Vec<Slide>> {
    let len = i32_at(file, pointer).filter(|l| *l > 0)? as usize;
    // The length is 8 bytes wide here; the PowerPoint file starts right after it.
    let start = [pointer + 8, pointer + 4].into_iter().find(|s| file.get(*s..*s + 2) == Some(b"PK"))?;
    let pptx = file.get(start..start + len)?;

    let stem = Path::new(title).file_stem().and_then(|s| s.to_str()).filter(|s| !s.is_empty()).unwrap_or("Presentation");
    if let Ok(pres) = crate::storage::PptxImporter::import_pptx_bytes(pptx, stem, media_dir) {
        if !pres.slides.is_empty() {
            return Some(pres.slides);
        }
    }
    Some(preview_slides(file, start + len, media_dir))
}

/// EasyWorship's `$ezwppstream$`: an i32 header length, the marker, the slide count at 44 and from
/// 52 a 16-byte entry per slide whose first i32 points (from the stream's start) at `0x01`, a u32
/// length and a JPEG.
fn preview_slides(file: &[u8], stream: usize, media_dir: &Path) -> Vec<Slide> {
    let mut slides = Vec::new();
    if file.get(stream + 4..stream + 17) != Some(b"$ezwppstream$") {
        return slides;
    }
    let count = i32_at(file, stream + 44).unwrap_or(0).clamp(0, 1000) as usize;
    for n in 0..count {
        let Some(at) = i32_at(file, stream + 52 + n * 16).filter(|p| *p > 0).map(|p| stream + p as usize) else { continue };
        if file.get(at) != Some(&1) {
            continue;
        }
        let Some(len) = i32_at(file, at + 1).filter(|l| *l > 0) else { continue };
        let Some(jpeg) = file.get(at + 5..at + 5 + len as usize) else { continue };
        let Some(name) = crate::storage::media_sniff::write_sniffed_media(media_dir, "ews_slide", jpeg) else { continue };
        let url = format!("/media/images/{name}");
        let i = slides.len() + 1;
        slides.push(Slide {
            text: String::new(),
            label: Some(format!("Slide {i}")),
            tag: Some(format!("S{i}")),
            background: Some(url.clone()),
            background_v2: Some(SlideBackground::Image { file_path: url, opacity: 1.0 }),
            ..Default::default()
        });
    }
    slides
}

fn i32_at(bytes: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// A NUL-terminated Windows-1252 string of at most `max` bytes at `at`, trimmed. EasyWorship pads
/// an empty field with `¯` (0xAF) at times, which reads as empty.
fn cstr(entry: &[u8], at: usize, max: usize) -> String {
    let Some(field) = entry.get(at..(at + max).min(entry.len())) else { return String::new() };
    let raw: Vec<u8> = field.iter().copied().take_while(|&b| b != 0).collect();
    if raw.iter().all(|&b| b == 0xAF) {
        return String::new();
    }
    raw.iter().map(|&b| rtf::cp1252_to_char(b)).collect::<String>().trim().to_string()
}

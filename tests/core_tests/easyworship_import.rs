//! EasyWorship files people actually have: `.ews` schedules from EasyWorship 2009, `.ewsx` schedules
//! from EasyWorship 6/7 and EasyWorship 6's song library. The fixtures here are built in the test
//! to the layouts the real files have (src/storage/ews_schedule.rs and ewsx.rs cite where those
//! come from); the real files themselves are GPL-licensed test data of other projects, so they're
//! read from `$OS_TEST_DOCS/easyworship/` when present (docs/workflow.md, "Real-world test documents").

use super::*;
use super::bundles::start;
use super::test_doc;
use std::io::Write;

const JPEG_A: &[u8] = b"\xFF\xD8\xFF\xE0first-preview";
const JPEG_B: &[u8] = b"\xFF\xD8\xFF\xE0second-preview";

/// One schedule entry of an EasyWorship 2009 (version 5) `.ews`.
struct Entry<'a> {
    title: &'a str,
    author: &'a str,
    copyright: &'a [u8],
    admin: &'a str,
    song_number: &'a str,
    content_type: i32,
    /// (background type, rgb, file path) when the entry has its own background.
    background: Option<(i32, [u8; 3], &'a str)>,
    content: Vec<u8>,
}

impl Default for Entry<'_> {
    fn default() -> Self {
        Entry { title: "", author: "", copyright: b"", admin: "", song_number: "", content_type: 1, background: None, content: Vec::new() }
    }
}

fn put(buf: &mut [u8], at: usize, bytes: &[u8]) {
    buf[at..at + bytes.len()].copy_from_slice(bytes);
}

/// Song words as EasyWorship stores them: an i32 length, the zlib stream, then the trailer.
fn song_content(rtf: &str) -> Vec<u8> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(rtf.as_bytes()).unwrap();
    let mut packed = z.finish().unwrap();
    packed.extend_from_slice(b"PK\x03\x04");
    packed.extend_from_slice(&(rtf.len() as u32).to_le_bytes());
    packed.extend_from_slice(b"\x08\x00");
    let mut out = ((packed.len() - 4) as i32).to_le_bytes().to_vec();
    out.extend(packed);
    out
}

/// A presentation as EasyWorship keeps it: the PowerPoint file (here one that isn't readable), then
/// the `$ezwppstream$` stream of JPEG previews.
fn presentation_content(previews: &[&[u8]]) -> Vec<u8> {
    let pptx = b"PK\x03\x04not really a pptx";
    let mut out = (pptx.len() as u64).to_le_bytes().to_vec();
    out.extend_from_slice(pptx);
    let mut stream = vec![0u8; 52 + 16 * previews.len()];
    put(&mut stream, 0, &48i32.to_le_bytes());
    put(&mut stream, 4, b"$ezwppstream$");
    put(&mut stream, 44, &(previews.len() as i32).to_le_bytes());
    put(&mut stream, 48, &(previews.len() as i32).to_le_bytes());
    for (n, jpeg) in previews.iter().enumerate() {
        let at = stream.len();
        put(&mut stream, 52 + n * 16, &(at as i32).to_le_bytes());
        stream.push(1);
        stream.extend_from_slice(&(jpeg.len() as u32).to_le_bytes());
        stream.extend_from_slice(jpeg);
    }
    out.extend(stream);
    out
}

/// A version 5 `.ews`: header, every entry's record, then every entry's content (which is where
/// the content really is, not after its own record).
fn ews(entries: &[Entry]) -> Vec<u8> {
    const RECORD: usize = 1816;
    let mut file = vec![0u8; 62];
    put(&mut file, 0, b"EasyWorship Schedule File Version    5");
    put(&mut file, 56, &(entries.len() as i32).to_le_bytes());
    put(&mut file, 60, &(RECORD as u16).to_le_bytes());
    let mut content_at = 62 + RECORD * entries.len();
    let mut contents = Vec::new();
    for e in entries {
        let mut r = vec![0u8; RECORD];
        put(&mut r, 0, e.title.as_bytes());
        put(&mut r, 307, e.author.as_bytes());
        put(&mut r, 358, e.copyright);
        put(&mut r, 459, e.admin.as_bytes());
        put(&mut r, 1410, e.song_number.as_bytes());
        r[510] = 1;
        r[511] = 1;
        if let Some((kind, rgb, path)) = e.background {
            r[511] = 0;
            put(&mut r, 512, &kind.to_le_bytes());
            put(&mut r, 516, &rgb);
            put(&mut r, 536, path.as_bytes());
        }
        put(&mut r, 800, &(content_at as i32).to_le_bytes());
        put(&mut r, 820, &e.content_type.to_le_bytes());
        content_at += e.content.len();
        contents.extend_from_slice(&e.content);
        file.extend(r);
    }
    file.extend(contents);
    file
}

const SONG_RTF: &str = r"{\rtf1\ansi\deff0{\fonttbl{\f0 Arial;}}\pard Verse 1\par First line\par Second line\par\par Chorus\par Sing it\par\par Verse 2\par Third line\par\par Chorus\par Sing it\par}";

#[test]
fn ews_schedule_with_several_items_imports_every_one() {
    // Until now only a schedule holding a single song imported: with more entries, the words of the
    // first sit after *all* the records, so every real multi-item schedule became one placeholder.
    let media = tempfile::tempdir().unwrap();
    std::fs::write(media.path().join("dawn.jpg"), JPEG_A).unwrap();
    let file = ews(&[
        Entry {
            title: "Morning Song",
            author: "A. Writer",
            copyright: b"\xA9 2001 Hymns",
            admin: "Music Services",
            song_number: "1234567",
            background: Some((0, [0xFF, 0x00, 0x00], "")),
            content: song_content(SONG_RTF),
            ..Default::default()
        },
        Entry { title: "Announcements", content_type: 3, content: presentation_content(&[JPEG_A, JPEG_B]), ..Default::default() },
        Entry {
            title: "Evening Song",
            copyright: b"\xAF\xAF\xAF\xAF",
            background: Some((3, [0, 0, 0], r"C:\Users\someone\Pictures\dawn.jpg")),
            content: song_content(r"{\rtf1\ansi Only verse\par}"),
            ..Default::default()
        },
        Entry { title: "Elsewhere", background: Some((3, [0, 0, 0], r"C:\Users\someone\missing.jpg")), content: song_content(r"{\rtf1 Words\par}"), ..Default::default() },
        // A video entry: its file stays on the computer that made the schedule.
        Entry { title: "Countdown", content_type: 4, content: vec![0, 0, 0, 0], ..Default::default() },
    ]);
    let schedule = EwsxManager::load_schedule_from_bytes_with_media_dir(&file, "Sunday", media.path()).expect("a multi-item .ews imports");
    let titles: Vec<&str> = schedule.items.iter().map(|i| i.title.as_str()).collect();
    assert_eq!(titles, ["Morning Song", "Announcements", "Evening Song", "Elsewhere"]);

    let song = &schedule.items[0];
    assert_eq!(song.item_type, "song");
    assert_eq!(song.author_or_ref, "A. Writer");
    let tags: Vec<&str> = song.slides.iter().map(|s| s.tag.as_deref().unwrap()).collect();
    assert_eq!(tags, ["V1", "C1", "V2"]);
    let order: Vec<&str> = song.arrangement.iter().map(|a| a.section_id.as_str()).collect();
    assert_eq!(order, ["V1", "C1", "V2", "C1"]);
    assert_eq!(song.slides[0].text, "First line\nSecond line");
    let ccli = song.slides[0].ccli_metadata.as_ref().expect("copyright details ride along");
    assert_eq!(ccli.copyright.as_deref(), Some("© 2001 Hymns, Administered by Music Services"), "Windows-1252 text");
    assert_eq!(ccli.ccli_number.as_deref(), Some("1234567"));
    assert_eq!(song.slides[0].background_v2, Some(SlideBackground::Solid("#ff0000".into())));
    assert_eq!(song.slides[0].background.as_deref(), Some("#ff0000"));

    // The PowerPoint file can't be read, so the previews EasyWorship kept become the slides.
    let pres = &schedule.items[1];
    assert_eq!(pres.item_type, "presentation");
    assert_eq!(pres.slides.len(), 2);
    for (slide, jpeg) in pres.slides.iter().zip([JPEG_A, JPEG_B]) {
        let Some(SlideBackground::Image { file_path, .. }) = &slide.background_v2 else { panic!("a preview picture: {:?}", slide.background_v2) };
        let name = file_path.strip_prefix("/media/images/").expect("served from the media folder");
        assert_eq!(std::fs::read(media.path().join(name)).unwrap(), jpeg);
        assert_eq!(slide.background.as_deref(), Some(file_path.as_str()));
    }

    // A picture background that's in the media folder is used; one that isn't is left out.
    let evening = &schedule.items[2];
    assert_eq!(evening.slides[0].background_v2, Some(SlideBackground::Image { file_path: "/media/images/dawn.jpg".into(), opacity: 1.0 }));
    assert!(evening.slides[0].ccli_metadata.is_none(), "EasyWorship's ¯ padding is an empty copyright");
    assert_eq!(schedule.items[3].slides[0].background_v2, None);
    assert_eq!(schedule.items[3].slides[0].background, None);
}

#[test]
fn ews_song_paragraphs_without_a_name_stay_with_their_section() {
    // EasyWorship starts a new slide at a blank line; a paragraph with no name of its own belongs to
    // the section above it rather than becoming a numbered verse that collides with the next name.
    let rtf = r"{\rtf1\ansi Verse 1\par one\par\par two\par\par Verse 2\par three\par}";
    let schedule = EwsxManager::load_schedule_from_bytes(&ews(&[Entry { title: "Psalm", content: song_content(rtf), ..Default::default() }]), "x").unwrap();
    let song = &schedule.items[0];
    let tags: Vec<&str> = song.slides.iter().map(|s| s.tag.as_deref().unwrap()).collect();
    assert_eq!(tags, ["V1", "V2"]);
    assert_eq!(song.slides[0].text, "one\n\ntwo");

    // With no names at all, each paragraph is a verse of its own.
    let plain = r"{\rtf1\ansi one\par\par two\par}";
    let schedule = EwsxManager::load_schedule_from_bytes(&ews(&[Entry { title: "Round", content: song_content(plain), ..Default::default() }]), "x").unwrap();
    let texts: Vec<&str> = schedule.items[0].slides.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["one", "two"]);
}

/// An EasyWorship 7 `main.db`, cut down to the tables and columns the importer reads (the real
/// schema: OpenLP's tests/resources/songs/easyworship/test1.ewsx). The song's slides each start
/// with the hidden section name EasyWorship writes there.
fn ew7_main_db() -> Vec<u8> {
    let tmp = tempfile::NamedTempFile::new().unwrap();
    let conn = rusqlite::Connection::open(tmp.path()).unwrap();
    conn.execute_batch(
        "CREATE TABLE presentation (rowid INTEGER PRIMARY KEY, title TEXT, author TEXT, copyright TEXT, administrator TEXT, reference_number TEXT, presentation_type INTEGER);
         CREATE TABLE slide (rowid INTEGER PRIMARY KEY, presentation_id INTEGER, title TEXT, order_index INTEGER);
         CREATE TABLE element (rowid INTEGER PRIMARY KEY, slide_id INTEGER, element_type INTEGER, element_style_type INTEGER, foreground_resource_id INTEGER, background_resource_id INTEGER, x REAL, y REAL, width REAL, height REAL, order_index INTEGER);
         CREATE TABLE resource_text (resource_id INTEGER, rtf TEXT);
         INSERT INTO presentation VALUES (1, 'Morning Song', 'A. Writer', 'Public Domain', 'Music Services', '7654321 ', 6);
         INSERT INTO presentation VALUES (2, 'Blank', '', '', '', '', 13);
         INSERT INTO presentation VALUES (3, 'Global', '', '', '', '', 11);",
    ).unwrap();
    let sections = [("Verse 1", "First line"), ("Chorus ", "Sing it"), ("Verse 2", "Third line"), ("Chorus ", "Sing it")];
    for (n, (name, words)) in sections.iter().enumerate() {
        let slide = n as i64 + 1;
        let rtf = format!(
            "{{\\rtf1\\ansi\\deff0\\sdeasyworship2\r\n{{\\fonttbl{{\\f0 Tahoma;}}}}\r\n{{\\pard\\sdparawysiwghidden\\qc\\plain\\fs40 {name}\\par}}\r\n{{\\pard\\qc\\plain\\fs40 {words}\\par}}\r\n}}"
        );
        conn.execute("INSERT INTO slide VALUES (?1, 1, '', ?2);", rusqlite::params![slide, n as i64]).unwrap();
        // The lyrics (style 4) and a scripture caption (style 5) that isn't sung.
        conn.execute("INSERT INTO element VALUES (NULL, ?1, 6, 4, ?2, NULL, 0.05, 0.1, 0.9, 0.8, 1);", rusqlite::params![slide, slide * 10]).unwrap();
        conn.execute("INSERT INTO element VALUES (NULL, ?1, 6, 5, ?2, NULL, 0.05, 0.9, 0.9, 0.1, 2);", rusqlite::params![slide, slide * 10 + 1]).unwrap();
        conn.execute("INSERT INTO resource_text VALUES (?1, ?2);", rusqlite::params![slide * 10, rtf]).unwrap();
        conn.execute("INSERT INTO resource_text VALUES (?1, '{\\rtf1 not sung\\par}');", rusqlite::params![slide * 10 + 1]).unwrap();
    }
    // The empty slide EasyWorship keeps for "Blank".
    conn.execute_batch("INSERT INTO slide VALUES (9, 2, '', 0); INSERT INTO element VALUES (NULL, 9, 6, 4, NULL, NULL, 0, 0, 1, 1, 1);").unwrap();
    drop(conn);
    std::fs::read(tmp.path()).unwrap()
}

/// `main.db` zipped the way EasyWorship 7 does it, wrong CRC included.
fn ewsx_with_wrong_crc(db: &[u8]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("main.db", zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).unwrap();
    zip.write_all(db).unwrap();
    let mut bytes = zip.finish().unwrap().into_inner();
    let mut sum = flate2::Crc::new();
    sum.update(db);
    let crc = sum.sum().to_le_bytes();
    let wrong = (!sum.sum()).to_le_bytes();
    for sig in [&b"PK\x03\x04"[..], &b"PK\x01\x02"[..]] {
        let at = bytes.windows(4).position(|w| w == sig).unwrap();
        let crc_at = if sig[2] == 3 { at + 14 } else { at + 16 };
        assert_eq!(bytes[crc_at..crc_at + 4], crc);
        bytes[crc_at..crc_at + 4].copy_from_slice(&wrong);
    }
    bytes
}

#[test]
fn ewsx_from_easyworship_7_imports_named_sections_and_copyright() {
    let db = ew7_main_db();
    for (what, bytes) in [("main.db", db.clone()), (".ewsx with EasyWorship's wrong CRC", ewsx_with_wrong_crc(&db))] {
        let schedule = EwsxManager::load_schedule_from_bytes(&bytes, "Sunday").unwrap_or_else(|e| panic!("{what}: {e}"));
        let titles: Vec<&str> = schedule.items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles, ["Morning Song"], "{what}: EasyWorship's Blank and Global aren't schedule items");
        let song = &schedule.items[0];
        let labels: Vec<&str> = song.slides.iter().map(|s| s.label.as_deref().unwrap()).collect();
        assert_eq!(labels, ["Verse 1", "Chorus 1", "Verse 2"], "{what}: the hidden names, the chorus stored once");
        let order: Vec<&str> = song.arrangement.iter().map(|a| a.section_id.as_str()).collect();
        assert_eq!(order, ["V1", "C1", "V2", "C1"], "{what}");
        assert_eq!(song.slides[0].text, "First line", "{what}: the hidden name isn't sung, nor is the caption");
        let ccli = song.slides[0].ccli_metadata.as_ref().unwrap();
        assert_eq!(ccli.copyright.as_deref(), Some("Public Domain, Administered by Music Services"), "{what}");
        assert_eq!(ccli.ccli_number.as_deref(), Some("7654321"), "{what}");
    }
}

fn sqlite_file(sql: &str) -> Vec<u8> {
    let tmp = tempfile::NamedTempFile::new().unwrap();
    rusqlite::Connection::open(tmp.path()).unwrap().execute_batch(sql).unwrap();
    std::fs::read(tmp.path()).unwrap()
}

#[test]
fn easyworship_6_song_library_imports_with_its_words() {
    // EasyWorship 6 keeps titles in Songs.db and words in SongWords.db (schema: OpenLP's
    // tests/resources/songs/easyworship/ew6). Before, a zip of the two gave titles with no words.
    let songs = sqlite_file(
        "CREATE TABLE song (rowid INTEGER PRIMARY KEY, song_item_uid TEXT, title TEXT, author TEXT, copyright TEXT, administrator TEXT, reference_number TEXT, vendor_id INTEGER);
         INSERT INTO song VALUES (1, 'a', 'Amazing Grace', 'John Newton', 'Public Domain', '', '', 0);
         INSERT INTO song VALUES (2, 'b', 'Morning Song', 'A. Writer', '', '', '1234567', 1);
         INSERT INTO song VALUES (3, 'c', 'No Words Yet', '', '', '', '', 0);",
    );
    let words = sqlite_file(&format!(
        "CREATE TABLE word (rowid INTEGER PRIMARY KEY, song_id INTEGER, words TEXT);
         INSERT INTO word VALUES (1, 1, '{}');
         INSERT INTO word VALUES (2, 2, '{}');",
        r"{\rtf1\ansi Verse 1\par Amazing grace\par\par Verse 2\par Twas grace\par}",
        SONG_RTF,
    ));
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in [("Databases/Data/Songs.db", &songs), ("Databases/Data/SongWords.db", &words)] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    let library = zip.finish().unwrap().into_inner();

    let schedule = EwsxManager::load_schedule_from_bytes(&library, "Songs").expect("the song library imports");
    let titles: Vec<&str> = schedule.items.iter().map(|i| i.title.as_str()).collect();
    assert_eq!(titles, ["Amazing Grace", "Morning Song"], "a song with no words is left out");
    assert_eq!(schedule.items[0].slides.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["Amazing grace", "Twas grace"]);
    assert_eq!(schedule.items[0].slides[0].ccli_metadata.as_ref().unwrap().copyright.as_deref(), Some("Public Domain"));
    let morning = &schedule.items[1];
    assert_eq!(morning.arrangement.iter().map(|a| a.section_id.as_str()).collect::<Vec<_>>(), ["V1", "C1", "V2", "C1"]);
    assert_eq!(morning.slides[0].ccli_metadata.as_ref().unwrap().ccli_number.as_deref(), Some("1234567"));

    // Either file alone says what's missing instead of importing titles with no words.
    for half in [&songs, &words] {
        let err = EwsxManager::load_schedule_from_bytes(half, "Songs").unwrap_err();
        assert!(err.contains("SongWords.db"), "{err}");
    }
}

#[tokio::test]
async fn opening_an_ews_schedule_over_http_puts_every_item_in_the_show() {
    let server = start().await;
    let file = ews(&[
        Entry { title: "Morning Song", content: song_content(SONG_RTF), ..Default::default() },
        Entry { title: "Announcements", content_type: 3, content: presentation_content(&[JPEG_A]), ..Default::default() },
    ]);
    use base64::Engine;
    let res = reqwest::Client::new()
        .post(server.url("/api/schedule/open"))
        .header("x-host-token", &server.token)
        .header("x-console-session-id", "console-1")
        .json(&serde_json::json!({ "file_name": "Sunday.ews", "file_data_base64": base64::engine::general_purpose::STANDARD.encode(&file), "mode": "replace" }))
        .send()
        .await
        .unwrap();
    assert!(res.status().is_success(), "{}", res.text().await.unwrap());
    let state: serde_json::Value = reqwest::get(server.url("/api/state")).await.unwrap().json().await.unwrap();
    let items = state["schedule"]["items"].as_array().unwrap();
    let titles: Vec<&str> = items.iter().map(|i| i["title"].as_str().unwrap()).collect();
    assert_eq!(titles, ["Morning Song", "Announcements"]);
    let picture = items[1]["slides"][0]["background"].as_str().unwrap();
    let name = picture.strip_prefix("/media/images/").expect("a served path");
    assert_eq!(std::fs::read(server.media_dir().join("images").join(name)).unwrap(), JPEG_A, "written where the server serves pictures from");
}

// ---- The real files, when they're on this machine ($OS_TEST_DOCS/easyworship/, see docs/workflow.md) ----

fn real(name: &str) -> Option<(Vec<u8>, tempfile::TempDir)> {
    let path = test_doc(&format!("easyworship/{name}"))?;
    Some((std::fs::read(path).unwrap(), tempfile::tempdir().unwrap()))
}

fn shape(schedule: &Schedule) -> Vec<(String, String, Vec<String>)> {
    schedule.items.iter().map(|i| (i.item_type.clone(), i.title.clone(), i.arrangement.iter().map(|a| a.section_id.clone()).collect())).collect()
}

#[test]
fn real_easyworship_7_schedule_from_openlps_tests() {
    let Some((bytes, media)) = real("openlp/test1.ewsx") else { return };
    let schedule = EwsxManager::load_schedule_from_bytes_with_media_dir(&bytes, "test1", media.path()).expect("EasyWorship 7's own .ewsx");
    assert_eq!(schedule.items.len(), 1);
    let song = &schedule.items[0];
    assert_eq!((song.title.as_str(), song.author_or_ref.as_str()), ("Vi pløjed og vi så'de", "Matthias Claudius"));
    assert_eq!(song.arrangement.iter().map(|a| a.section_id.as_str()).collect::<Vec<_>>(), ["V1", "C1", "V2", "C1", "V3", "C1"]);
    // OpenLP's expected words for this file (tests/openlp_plugins/songs/test_ewimport.py).
    assert_eq!(song.slides[1].text, "Alle gode gaver\nde kommer ovenned,\nså tak da Gud, ja, pris dog Gud\nfor al hans kærlighed!");
    assert_eq!(song.slides[0].text.lines().count(), 8);
}

#[test]
fn real_easyworship_2009_schedules_from_lithium_ews() {
    let Some((bytes, media)) = real("lithium-ews/schedule_with_presentation_between_two_songs win 8.ews") else { return };
    let schedule = EwsxManager::load_schedule_from_bytes_with_media_dir(&bytes, "x", media.path()).unwrap();
    let kinds: Vec<(&str, &str)> = schedule.items.iter().map(|i| (i.item_type.as_str(), i.title.as_str())).collect();
    assert_eq!(kinds, [("song", "10,000 Reasons (Bless the Lord)"), ("presentation", "powerpoint_with_2_slides.pptx"), ("song", "Be Thou my vision")]);
    let pres = &schedule.items[1];
    assert_eq!(pres.slides.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["Slide 1\n\nsubtitle", "Slide 2"], "read from the PowerPoint file inside the schedule");
    assert_eq!(schedule.items[2].slides[0].text.lines().next(), Some("Be Thou my Vision, O Lord of my heart;"));

    let Some((bytes, media)) = real("lithium-ews/file1.ews") else { return };
    let schedule = EwsxManager::load_schedule_from_bytes_with_media_dir(&bytes, "x", media.path()).unwrap();
    assert_eq!(shape(&schedule), [
        ("song".into(), "Leeg".into(), vec!["V1".into(), "V2".into(), "V3".into()]),
        ("song".into(), "Psalm 001".into(), vec!["V1".into(), "V2".into(), "V3".into()]),
    ]);

    let Some((bytes, media)) = real("lithium-ews/schedule_with_background_color_red.ews") else { return };
    let schedule = EwsxManager::load_schedule_from_bytes_with_media_dir(&bytes, "x", media.path()).unwrap();
    assert_eq!(schedule.items[0].slides[0].background_v2, Some(SlideBackground::Solid("#ff0000".into())));
}

#[test]
fn real_easyworship_6_song_library_from_openlps_tests() {
    let (Some(songs), Some(words)) = (test_doc("easyworship/openlp/ew6/Databases/Data/Songs.db"), test_doc("easyworship/openlp/ew6/Databases/Data/SongWords.db")) else { return };
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, path) in [("Songs.db", songs), ("SongWords.db", words)] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(&std::fs::read(path).unwrap()).unwrap();
    }
    let schedule = EwsxManager::load_schedule_from_bytes(&zip.finish().unwrap().into_inner(), "Songs").unwrap();
    let titles: Vec<&str> = schedule.items.iter().map(|i| i.title.as_str()).collect();
    assert_eq!(titles, ["Amazing Grace", "Beautiful Garden Of Prayer", "Vi pløjed og vi så'de"], "the fourth song has no words in the sample");
    // OpenLP's expected sections (tests/openlp_plugins/songs/test_ewimport.py).
    assert_eq!(schedule.items[1].slides.iter().map(|s| s.tag.as_deref().unwrap()).collect::<Vec<_>>(), ["C1", "V1", "V2", "V3"]);
    assert_eq!(schedule.items[0].slides[0].text.lines().next(), Some("Amazing grace how sweet the sound,"));
}

//! Import and export: EasyWorship (.ews/.ewsx/.ewpx), OpenLP, FreeShow, PowerPoint, OpenDocument; media sniffing and fuzz regressions.

use super::*;

// ---------------------------------------------------------------------------------------------
// ODP export: the write side. Validated two ways -- round-tripped through this app's own
// importer, and (if `soffice` is on PATH) handed to real LibreOffice to open/convert, which is a
// much stronger check than anything this app's own (necessarily lenient) reader could give.
// ---------------------------------------------------------------------------------------------

fn sample_presentation_for_export(media_root: &std::path::Path, image_bytes: &[u8]) -> os_next::core::models::Presentation {
    use os_next::core::models::*;
    std::fs::create_dir_all(media_root.join("images")).unwrap();
    std::fs::write(media_root.join("images/photo.png"), image_bytes).unwrap();

    let text_block = SlideElement::TextBlock {
        id: "el_1".to_string(),
        transform: ElementTransform { x: 0.1, y: 0.1, w: 0.5, h: 0.2, z_index: 0, ..Default::default() },
        block: TextBlock {
            runs: vec![
                TextRun { text: "Plain ".to_string(), ..Default::default() },
                TextRun { text: "Bold Red".to_string(), bold: true, italic: true, underline: true, strike: true, color: "#ff00aa".to_string(), font_family: "Georgia".to_string(), font_size_pt: 40.0, ..Default::default() },
                TextRun { text: "\n".to_string(), ..Default::default() },
                TextRun { text: "Second line".to_string(), ..Default::default() },
            ],
            paragraph_style: TextParagraphStyle { align: "right".to_string(), ..Default::default() },
            effects: ElementEffects::default(),
            autofit: false,
        },
    };
    let image = SlideElement::Image {
        id: "el_2".to_string(),
        transform: ElementTransform { x: 0.2, y: 0.3, w: 0.3, h: 0.3, z_index: 1, ..Default::default() },
        file_path: "/media/images/photo.png".to_string(),
        crop: None,
        mask_shape: None,
        alt_text: None,
        fit: None,
    };
    // A dropped reference (the file doesn't exist) must not break export, just skip that element.
    let missing_image = SlideElement::Image {
        id: "el_3".to_string(),
        transform: ElementTransform::default(),
        file_path: "/media/images/does_not_exist.png".to_string(),
        crop: None,
        mask_shape: None,
        alt_text: None,
        fit: None,
    };

    let shape_rect = SlideElement::Shape {
        id: "el_5".to_string(),
        transform: ElementTransform { x: 0.05, y: 0.1, w: 0.2, h: 0.15, z_index: 1, ..Default::default() },
        shape_kind: "rect".to_string(),
        fill_color: "#aabbcc".to_string(),
        stroke_color: Some("#112233".to_string()),
        stroke_width: 4.0,
        path: None,
    };
    let shape_triangle = SlideElement::Shape {
        id: "el_6".to_string(),
        transform: ElementTransform { x: 0.3, y: 0.1, w: 0.2, h: 0.15, z_index: 2, ..Default::default() },
        shape_kind: "triangle".to_string(),
        fill_color: "#00ff00".to_string(),
        stroke_color: None,
        stroke_width: 0.0,
        path: None,
    };
    let line_arrow = SlideElement::Line {
        id: "el_7".to_string(),
        transform: ElementTransform { x: 0.05, y: 0.4, w: 0.3, h: 0.1, z_index: 3, ..Default::default() },
        line_kind: "straight".to_string(),
        color: "#ff8800".to_string(),
        stroke_width: 2.0,
        start_arrow: false,
        end_arrow: true,
        path: None,
    };
    let line_elbow = SlideElement::Line {
        id: "el_8".to_string(),
        transform: ElementTransform { x: 0.4, y: 0.4, w: 0.3, h: 0.2, z_index: 4, ..Default::default() },
        line_kind: "elbow".to_string(),
        color: "#00aaff".to_string(),
        stroke_width: 1.5,
        start_arrow: false,
        end_arrow: false,
        path: None,
    };
    let table = SlideElement::Table {
        id: "el_9".to_string(),
        transform: ElementTransform { x: 0.05, y: 0.6, w: 0.4, h: 0.3, z_index: 5, ..Default::default() },
        rows: 2,
        cols: 2,
        cells: vec![vec!["R0C0".to_string(), "R0C1".to_string()], vec!["R1C0".to_string(), "R1C1".to_string()]],
        text_color: None,
        border_color: None,
        font_size_pt: None,
    };
    let grouped_a = SlideElement::Shape {
        id: "el_10a".to_string(),
        transform: ElementTransform { x: 0.6, y: 0.1, w: 0.1, h: 0.1, z_index: 0, ..Default::default() },
        shape_kind: "ellipse".to_string(),
        fill_color: "#ff00ff".to_string(),
        stroke_color: None,
        stroke_width: 0.0,
        path: None,
    };
    let grouped_b = SlideElement::Shape {
        id: "el_10b".to_string(),
        transform: ElementTransform { x: 0.75, y: 0.15, w: 0.1, h: 0.1, z_index: 0, ..Default::default() },
        shape_kind: "ellipse".to_string(),
        fill_color: "#ffff00".to_string(),
        stroke_color: None,
        stroke_width: 0.0,
        path: None,
    };
    let group = SlideElement::Group {
        id: "el_10".to_string(),
        transform: ElementTransform { x: 0.6, y: 0.1, w: 0.25, h: 0.15, z_index: 6, ..Default::default() },
        children: vec![grouped_a, grouped_b],
    };

    Presentation {
        id: "pres_export_test".to_string(),
        title: "Export <Test> & \"Quotes\"".to_string(),
        author: "Jason".to_string(),
        theme_name: None,
        slides: vec![
            Slide { label: Some("Slide 1".to_string()), background_v2: Some(SlideBackground::Solid("#123456".to_string())), elements: vec![text_block, image, missing_image], slide_document_version: 1, ..Default::default() },
            Slide {
                label: Some("Slide 2".to_string()),
                elements: vec![
                    SlideElement::TextBlock {
                        id: "el_4".to_string(),
                        transform: ElementTransform { z_index: 0, ..Default::default() },
                        block: TextBlock { runs: vec![TextRun { text: "Second slide".to_string(), ..Default::default() }], paragraph_style: TextParagraphStyle::default(), effects: ElementEffects::default(), autofit: false },
                    },
                    shape_rect,
                    shape_triangle,
                    line_arrow,
                    line_elbow,
                    table,
                    group,
                ],
                slide_document_version: 1,
                ..Default::default()
            },
        ],
    }
}

/// Builds a single-slide .pptx with no presentation.xml/rels (exercises the numeric
/// slideN.xml fallback ordering, already proven correct elsewhere) so callers can focus
/// each test on one slide's own XML content.
fn build_single_slide_pptx(slide_xml: &str) -> Vec<u8> {
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    let cursor = Cursor::new(Vec::new());
    let mut zip_writer = ZipWriter::new(cursor);
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    zip_writer.start_file("ppt/slides/slide1.xml", options).unwrap();
    zip_writer.write_all(slide_xml.as_bytes()).unwrap();
    zip_writer.finish().unwrap().into_inner()
}

/// Builds a minimal in-memory `.pptx` (a zip archive with the handful of OOXML parts
/// PptxImporter actually reads) with slides deliberately out of filename order, to
/// prove presentation order is resolved via presentation.xml's sldIdLst + rels rather
/// than by sorting slideN.xml filenames.
fn build_test_pptx_bytes() -> Vec<u8> {
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    let cursor = Cursor::new(Vec::new());
    let mut zip_writer = ZipWriter::new(cursor);
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);

    let write_part = |zw: &mut ZipWriter<Cursor<Vec<u8>>>, name: &str, content: &str| {
        zw.start_file(name, options).unwrap();
        zw.write_all(content.as_bytes()).unwrap();
    };

    write_part(&mut zip_writer, "docProps/core.xml", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>Test Sermon Deck</dc:title>
  <dc:creator>Test Author</dc:creator>
</cp:coreProperties>"#);

    // sldIdLst references rId2 then rId3, in that order — the visual/presentation order.
    write_part(&mut zip_writer, "ppt/presentation.xml", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <p:sldIdLst>
    <p:sldId id="256" r:id="rId2"/>
    <p:sldId id="257" r:id="rId3"/>
  </p:sldIdLst>
</p:presentation>"#);

    // rId2 resolves to slide2.xml and rId3 to slide1.xml — filename numbering is the
    // OPPOSITE of presentation order, so a naive numeric-filename sort would fail this test.
    write_part(&mut zip_writer, "ppt/_rels/presentation.xml.rels", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide2.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide1.xml"/>
</Relationships>"#);

    write_part(&mut zip_writer, "ppt/slides/slide2.xml", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree><p:sp><p:txBody>
    <a:p><a:r><a:t>This is slide one content, with &amp; special &lt;chars&gt;</a:t></a:r></a:p>
    <a:p><a:r><a:t>Second line</a:t></a:r></a:p>
  </p:txBody></p:sp></p:spTree></p:cSld>
</p:sld>"#);

    write_part(&mut zip_writer, "ppt/slides/slide1.xml", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree><p:sp><p:txBody>
    <a:p><a:r><a:t>This is slide two content</a:t></a:r></a:p>
  </p:txBody></p:sp></p:spTree></p:cSld>
</p:sld>"#);

    zip_writer.finish().unwrap().into_inner()
}

#[test]
fn test_ewsx_schedule_roundtrip() {
    use std::io::{Read, Write};
    let tmp = tempfile::tempdir().unwrap();
    let archive_path = tmp.path().join("service.ewsx");

    let schedule = Schedule {
        id: "sched_01".to_string(),
        title: "Sunday Morning Service".to_string(),
        items: vec![
            ScheduleItem {
                item_type: "song".to_string(),
                author_or_ref: "Chris Tomlin".to_string(),
                slides: vec![
                    Slide { text: "The splendor of the King".to_string(), header: Some("Verse 1".to_string()), label: Some("V1".to_string()), background: None, notes: None, tag: Some("V1".to_string()), ..Default::default() },
                    Slide { text: "How great is our God".to_string(), header: Some("Chorus".to_string()), label: Some("C1".to_string()), background: None, notes: None, tag: Some("C1".to_string()), ..Default::default() },
                ],
                background: Some("clouds.jpg".to_string()),
                is_expanded: true,
                arrangement: vec![
                    ArrangementEntry { section_id: "V1".to_string(), source_slide_index: 0, background_override: None },
                    ArrangementEntry { section_id: "C1".to_string(), source_slide_index: 1, background_override: None },
                    ArrangementEntry { section_id: "V1".to_string(), source_slide_index: 0, background_override: None },
                ],
                ..item("item_01", "How Great Is Our God")
            }
        ],
        selected_item_index: Some(0),
        is_modified: false,
        schedule_version: 0,
    };

    // Save to EWSX
    EwsxManager::save_schedule_to_ewsx(&schedule, &archive_path).expect("EWSX save should succeed");
    assert!(archive_path.exists());

    // Load from EWSX
    let loaded = EwsxManager::load_schedule_from_ewsx(&archive_path).expect("EWSX load should succeed");
    assert_eq!(loaded.title, "Sunday Morning Service");
    assert_eq!(loaded.items.len(), 1);
    assert_eq!(loaded.items[0].title, "How Great Is Our God");
    assert_eq!(loaded.items[0].slides.len(), 2);
    assert_eq!(loaded.items[0].arrangement.len(), 3);
    assert_eq!(loaded.items[0].arrangement[0].section_id, "V1");
    assert_eq!(loaded.items[0].arrangement[1].section_id, "C1");
    assert_eq!(loaded.items[0].arrangement[2].section_id, "V1");

    // Test PlayOrder and Verses table import from .ewpx
    let ewpx_path = tmp.path().join("song_with_playorder.ewpx");
    {
        let db_file = tempfile::NamedTempFile::new().unwrap();
        let conn = rusqlite::Connection::open(db_file.path()).unwrap();
        conn.execute_batch(
            "CREATE TABLE Verses (
                rowid INTEGER PRIMARY KEY AUTOINCREMENT,
                Type INTEGER,
                Number INTEGER,
                Words TEXT
            );
            CREATE TABLE PlayOrder (
                rowid INTEGER PRIMARY KEY AUTOINCREMENT,
                POrder INTEGER,
                Type INTEGER,
                Number INTEGER
            );
            INSERT INTO Verses (Type, Number, Words) VALUES (1, 1, 'Verse 1 lyrics');
            INSERT INTO Verses (Type, Number, Words) VALUES (2, 1, 'Chorus 1 lyrics');
            INSERT INTO Verses (Type, Number, Words) VALUES (3, 1, 'Bridge 1 lyrics');
            INSERT INTO Verses (Type, Number, Words) VALUES (4, 1, 'Ending 1 lyrics');
            INSERT INTO Verses (Type, Number, Words) VALUES (5, 1, 'Pre-Chorus 1 lyrics');
            -- Insert out of order to verify sorting by POrder
            INSERT INTO PlayOrder (POrder, Type, Number) VALUES (3, 1, 1); -- V1
            INSERT INTO PlayOrder (POrder, Type, Number) VALUES (1, 1, 1); -- V1
            INSERT INTO PlayOrder (POrder, Type, Number) VALUES (2, 5, 1); -- P1
            INSERT INTO PlayOrder (POrder, Type, Number) VALUES (4, 2, 1); -- C1
            INSERT INTO PlayOrder (POrder, Type, Number) VALUES (5, 3, 1); -- B1
            INSERT INTO PlayOrder (POrder, Type, Number) VALUES (6, 4, 1); -- E1
            "
        ).unwrap();
        drop(conn);

        let mut db_bytes = Vec::new();
        std::fs::File::open(db_file.path()).unwrap().read_to_end(&mut db_bytes).unwrap();

        let zip_f = std::fs::File::create(&ewpx_path).unwrap();
        let mut zip = zip::ZipWriter::new(zip_f);
        let opts = zip::write::FileOptions::<()>::default();
        zip.start_file("main.db", opts).unwrap();
        zip.write_all(&db_bytes).unwrap();
        zip.finish().unwrap();
    }

    let ewpx_loaded = EwsxManager::load_schedule_from_ewsx(&ewpx_path).expect("EWPX import should succeed");
    assert_eq!(ewpx_loaded.items.len(), 1);
    let item = &ewpx_loaded.items[0];
    assert_eq!(item.slides.len(), 5);
    assert_eq!(item.slides[0].tag.as_deref(), Some("V1"));
    assert_eq!(item.slides[1].tag.as_deref(), Some("C1"));
    assert_eq!(item.slides[2].tag.as_deref(), Some("B1"));
    assert_eq!(item.slides[3].tag.as_deref(), Some("E1"));
    assert_eq!(item.slides[4].tag.as_deref(), Some("P1"));

    // Verify PlayOrder sorted by POrder produces arrangement in play sequence
    assert_eq!(item.arrangement.len(), 6);
    assert_eq!(item.arrangement[0].section_id, "V1");
    assert_eq!(item.arrangement[0].source_slide_index, 0);
    assert_eq!(item.arrangement[1].section_id, "P1");
    assert_eq!(item.arrangement[1].source_slide_index, 4);
    assert_eq!(item.arrangement[2].section_id, "V1");
    assert_eq!(item.arrangement[2].source_slide_index, 0);
    assert_eq!(item.arrangement[3].section_id, "C1");
    assert_eq!(item.arrangement[3].source_slide_index, 1);
    assert_eq!(item.arrangement[4].section_id, "B1");
    assert_eq!(item.arrangement[4].source_slide_index, 2);
    assert_eq!(item.arrangement[5].section_id, "E1");
    assert_eq!(item.arrangement[5].source_slide_index, 3);

    // Verify roundtrip preservation: export imported .ewpx to .ewsx and reload
    let ewsx_roundtrip_path = tmp.path().join("roundtrip_export.ewsx");
    EwsxManager::save_schedule_to_ewsx(&ewpx_loaded, &ewsx_roundtrip_path).expect("Export to ewsx must succeed");
    let reloaded = EwsxManager::load_schedule_from_ewsx(&ewsx_roundtrip_path).expect("Reload from ewsx must succeed");
    assert_eq!(reloaded.items[0].slides.len(), 5);
    assert_eq!(reloaded.items[0].arrangement.len(), 6);
    for (orig, reload) in item.arrangement.iter().zip(reloaded.items[0].arrangement.iter()) {
        assert_eq!(orig.section_id, reload.section_id);
        assert_eq!(orig.source_slide_index, reload.source_slide_index);
    }

    if let Some(path) = test_doc("LCspring.ewpx") {
        let lc = EwsxManager::load_schedule_from_ewsx(&path).expect("LCspring.ewpx must load");
        assert!(!lc.items.is_empty());
        for it in &lc.items {
            assert_eq!(it.arrangement.len(), it.slides.len());
        }
    }
}

#[test]
fn test_ewsx_roundtrip_preserves_rich_text_formatting_and_background() {
    use os_next::core::models::{
        ElementEffects, ElementTransform, SlideBackground, SlideElement, TextBlock,
        TextParagraphStyle, TextRun,
    };

    let tmp = tempfile::tempdir().unwrap();
    let archive_path = tmp.path().join("formatted.ewsx");

    let formatted_run = TextRun {
        text: "Bold red Georgia".to_string(),
        bold: true,
        color: "#ff0000".to_string(),
        font_family: "Georgia".to_string(),
        font_size_pt: 48.0,
        ..Default::default()
    };
    let plain_run = TextRun {
        text: " and plain".to_string(),
        ..Default::default()
    };

    let schedule = Schedule {
        id: "sched_fmt".to_string(),
        title: "Formatted Service".to_string(),
        items: vec![ScheduleItem {
            item_type: "song".to_string(),
            author_or_ref: "Test Author".to_string(),
            slides: vec![Slide {
                text: "Bold red Georgia and plain".to_string(),
                header: Some("Verse 1".to_string()),
                label: Some("V1".to_string()),
                background: None,
                notes: None,
                tag: Some("V1".to_string()),
                elements: vec![SlideElement::TextBlock {
                    id: "el_1".to_string(),
                    transform: ElementTransform::default(),
                    block: TextBlock {
                        runs: vec![formatted_run, plain_run],
                        paragraph_style: TextParagraphStyle { align: "left".to_string(), ..Default::default() },
                        effects: ElementEffects::default(),
                        autofit: true,
                    },
                }],
                background_v2: Some(SlideBackground::Image { file_path: "sunset.jpg".to_string(), opacity: 1.0 }),
                slide_document_version: 1,
                ..Default::default()
            }],
            arrangement: vec![ArrangementEntry { section_id: "V1".to_string(), source_slide_index: 0, background_override: None }],
            ..item("item_fmt", "Formatted Song")
        }],
        selected_item_index: Some(0),
        is_modified: false,
        schedule_version: 0,
    };

    EwsxManager::save_schedule_to_ewsx(&schedule, &archive_path).expect("EWSX save should succeed");

    // `load_schedule_from_ewsx` prefers the zip's manifest.json (a plain JSON dump of the
    // Schedule struct) when present, which would trivially round-trip these fields via
    // serde and never actually exercise the RTF/SQLite reconstruction this test is for.
    // Extract main.db's raw bytes and feed them to load_schedule_from_bytes directly —
    // its "starts with the SQLite magic header" branch routes straight into
    // parse_ewsx_sqlite, bypassing the zip/manifest path entirely.
    let zip_bytes = std::fs::read(&archive_path).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).unwrap();
    let mut db_bytes = Vec::new();
    std::io::Read::read_to_end(&mut archive.by_name("main.db").unwrap(), &mut db_bytes).unwrap();
    assert!(db_bytes.starts_with(b"SQLite format 3\0"), "main.db should be a real SQLite file");

    let loaded = EwsxManager::load_schedule_from_bytes(&db_bytes, "Formatted Service").expect("SQLite parse should succeed");

    assert_eq!(loaded.items.len(), 1);
    assert_eq!(loaded.items[0].slides.len(), 1);
    let slide = &loaded.items[0].slides[0];

    assert_eq!(slide.text, "Bold red Georgia and plain");

    // Background: written via resource_image + element.background_resource_id, resolved
    // back positionally through slide.order_index.
    match &slide.background_v2 {
        Some(SlideBackground::Image { file_path, .. }) => assert_eq!(file_path, "sunset.jpg"),
        other => panic!("expected an Image background, got {:?}", other),
    }
    assert_eq!(slide.background.as_deref(), Some("sunset.jpg"));

    // Rich formatting: written as real RTF control words, parsed back into TextRuns.
    let block = slide.elements.iter().find_map(|el| match el {
        SlideElement::TextBlock { block, .. } => Some(block),
        _ => None,
    }).expect("slide should have a TextBlock element");
    assert_eq!(block.paragraph_style.align, "left");
    assert_eq!(block.runs.len(), 2);
    assert_eq!(block.runs[0].text, "Bold red Georgia");
    assert!(block.runs[0].bold);
    assert_eq!(block.runs[0].color, "#ff0000");
    assert_eq!(block.runs[0].font_family, "Georgia");
    assert_eq!(block.runs[0].font_size_pt, 48.0);
    assert_eq!(block.runs[1].text, " and plain");
    assert!(!block.runs[1].bold);
}

#[test]
fn test_generate_and_load_pristine_sample_ewsx() {
    let schedule = Schedule {
        id: "sample_sunday_service".to_string(),
        title: "Sunday Morning Worship".to_string(),
        items: vec![
            ScheduleItem {
                item_type: "song".to_string(),
                author_or_ref: "John Newton".to_string(),
                slides: vec![
                    Slide { text: "Amazing grace, how sweet the sound\nThat saved a wretch like me".to_string(), header: Some("Verse 1".to_string()), label: Some("V1".to_string()), background: None, notes: None, tag: None, ..Default::default() },
                    Slide { text: "I once was lost, but now am found\nWas blind, but now I see".to_string(), header: Some("Verse 2".to_string()), label: Some("V2".to_string()), background: None, notes: None, tag: None, ..Default::default() },
                ],
                is_expanded: true,
                subtitle: Some("John Newton".to_string()),
                ..item("item_01", "Amazing Grace")
            },
            ScheduleItem {
                item_type: "scripture".to_string(),
                author_or_ref: "Psalm 103:1-5".to_string(),
                slides: vec![
                    Slide { text: "Bless the LORD, O my soul".to_string(), header: Some("Psalm 103:1".to_string()), label: Some("V1".to_string()), background: None, notes: None, tag: None, ..Default::default() },
                ],
                ..item("item_02", "Psalm 103:1-5")
            }
        ],
        selected_item_index: Some(0),
        is_modified: false,
        schedule_version: 0,
    };

    // Regression-tests the save/load round trip only -- this used to write
    // straight to "test1.ewsx" / "web/test1.ewsx", which are NOT test
    // fixtures: they're the real, shipped "Load EasyWorship sample
    // schedule" demo file (see web/src/app_ui.ts's fetch('/test1.ewsx')),
    // committed to the repo. Running `cargo test` was silently overwriting
    // that real content with this test's placeholder schedule on every run
    // (visible as a recurring, unexplained diff on both files). A tempdir
    // gives this test the same coverage without touching real project
    // files; regenerating the actual shipped sample (if that's ever
    // genuinely wanted) should be its own explicit, manually-run step, not
    // a side effect of the test suite.
    let test_dir = tempfile::tempdir().unwrap();
    let ewsx_path = test_dir.path().join("test1.ewsx");
    EwsxManager::save_schedule_to_ewsx(&schedule, &ewsx_path).expect("Failed to write test1.ewsx");

    // Verify loading back from bytes
    let bytes = std::fs::read(&ewsx_path).unwrap();
    let loaded = EwsxManager::load_schedule_from_bytes(&bytes, "test1").expect("Failed to load test1.ewsx from bytes");
    assert_eq!(loaded.title, "Sunday Morning Worship");
    assert_eq!(loaded.items.len(), 2);
    assert_eq!(loaded.items[0].title, "Amazing Grace");
}

#[test]
fn test_pptx_import_resolves_presentation_order_and_metadata() {
    let bytes = build_test_pptx_bytes();
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "fallback_stem", media_dir.path())
        .expect("Should parse the constructed .pptx");

    assert_eq!(pres.title, "Test Sermon Deck");
    assert_eq!(pres.author, "Test Author");
    assert_eq!(pres.slides.len(), 2);

    // slide2.xml must come FIRST (per sldIdLst/rels order), proving the importer does
    // not fall back to sorting by slideN.xml filename number.
    assert_eq!(pres.slides[0].text, "This is slide one content, with & special <chars>\nSecond line");
    assert_eq!(pres.slides[1].text, "This is slide two content");
}

#[test]
fn test_pptx_import_falls_back_to_file_stem_when_title_missing() {
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    // No docProps/core.xml, and no presentation.xml/rels either — exercises both the
    // missing-title fallback and the numeric-filename-ordering fallback together.
    let cursor = Cursor::new(Vec::new());
    let mut zip_writer = ZipWriter::new(cursor);
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    zip_writer.start_file("ppt/slides/slide1.xml", options).unwrap();
    zip_writer.write_all(br#"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Only slide</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#).unwrap();
    let bytes = zip_writer.finish().unwrap().into_inner();

    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "My Sermon Notes", media_dir.path())
        .expect("Should parse a minimal .pptx with no core.xml");
    assert_eq!(pres.title, "My Sermon Notes");
    assert_eq!(pres.slides.len(), 1);
    assert_eq!(pres.slides[0].text, "Only slide");
}

#[test]
fn test_pptx_import_extracts_run_formatting_and_alignment() {
    use os_next::core::models::SlideElement;

    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree><p:sp><p:txBody>
    <a:p>
      <a:pPr algn="r"/>
      <a:r>
        <a:rPr b="1" i="1" u="sng" strike="sngStrike" sz="4800">
          <a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>
          <a:latin typeface="Georgia"/>
        </a:rPr>
        <a:t>Fancy</a:t>
      </a:r>
      <a:r>
        <a:t> plain</a:t>
      </a:r>
    </a:p>
  </p:txBody></p:sp></p:spTree></p:cSld>
</p:sld>"##;

    let bytes = build_single_slide_pptx(slide_xml);
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");

    assert_eq!(pres.slides.len(), 1);
    let slide = &pres.slides[0];
    assert_eq!(slide.text, "Fancy plain");

    let block = slide.elements.iter().find_map(|el| match el {
        SlideElement::TextBlock { block, .. } => Some(block),
        _ => None,
    }).expect("slide should have a TextBlock element");
    assert_eq!(block.paragraph_style.align, "right");
    assert_eq!(block.runs.len(), 2);

    let fancy = &block.runs[0];
    assert_eq!(fancy.text, "Fancy");
    assert!(fancy.bold);
    assert!(fancy.italic);
    assert!(fancy.underline);
    assert!(fancy.strike);
    assert_eq!(fancy.color, "#ff0000");
    assert_eq!(fancy.font_family, "Georgia, serif", "a CSS stack, so a missing font never falls back to the browser's default");
    // 48pt on a 7.5in-tall slide is 72 of this app's points (sized against a 1080-unit canvas).
    assert_eq!(fancy.font_size_pt, 72.0);

    let plain = &block.runs[1];
    assert_eq!(plain.text, " plain");
    assert!(!plain.bold && !plain.italic && !plain.underline && !plain.strike);
}

#[test]
fn test_pptx_import_extracts_solid_background() {
    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:bg><p:bgPr><a:solidFill><a:srgbClr val="1F1C18"/></a:solidFill></p:bgPr></p:bg>
    <p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Hello</a:t></a:r></a:p></p:txBody></p:sp></p:spTree>
  </p:cSld>
</p:sld>"##;

    let bytes = build_single_slide_pptx(slide_xml);
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");

    let slide = &pres.slides[0];
    assert_eq!(slide.background.as_deref(), Some("#1f1c18"));
    match &slide.background_v2 {
        Some(os_next::core::models::SlideBackground::Solid(c)) => assert_eq!(c, "#1f1c18"),
        other => panic!("expected a Solid background, got {:?}", other),
    }
}

#[test]
fn test_pptx_import_extracts_picture_background_and_saves_media_file() {
    use std::io::Write;
    use zip::write::FileOptions;

    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <p:cSld>
    <p:bg><p:bgPr><a:blipFill><a:blip r:embed="rId1"/><a:stretch><a:fillRect/></a:stretch></a:blipFill></p:bgPr></p:bg>
    <p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Hello</a:t></a:r></a:p></p:txBody></p:sp></p:spTree>
  </p:cSld>
</p:sld>"##;

    let fake_png_bytes: &[u8] = b"\x89PNG\r\n\x1a\nfake-image-bytes-for-testing";

    let cursor = std::io::Cursor::new(Vec::new());
    let mut zip_writer = zip::ZipWriter::new(cursor);
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    zip_writer.start_file("ppt/slides/slide1.xml", options).unwrap();
    zip_writer.write_all(slide_xml.as_bytes()).unwrap();
    zip_writer.start_file("ppt/slides/_rels/slide1.xml.rels", options).unwrap();
    zip_writer.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="../media/image1.png"/>
</Relationships>"#).unwrap();
    zip_writer.start_file("ppt/media/image1.png", options).unwrap();
    zip_writer.write_all(fake_png_bytes).unwrap();
    let bytes = zip_writer.finish().unwrap().into_inner();

    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");

    let slide = &pres.slides[0];
    let file_path = match &slide.background_v2 {
        Some(os_next::core::models::SlideBackground::Image { file_path, .. }) => file_path.clone(),
        other => panic!("expected an Image background, got {:?}", other),
    };
    assert!(file_path.starts_with("/media/images/pptx_"), "unexpected path: {}", file_path);
    assert!(file_path.ends_with(".png"), "unexpected extension: {}", file_path);

    // The embedded image's actual bytes must have been extracted onto disk, not just
    // referenced by a path that doesn't exist anywhere.
    let saved_name = file_path.trim_start_matches("/media/images/");
    let saved_bytes = std::fs::read(media_dir.path().join(saved_name)).expect("extracted image file should exist");
    assert_eq!(saved_bytes, fake_png_bytes);
}

#[test]
fn test_pptx_import_emits_one_positioned_textblock_per_shape() {
    use os_next::core::models::SlideElement;

    // Two text shapes, each with its own explicit <a:xfrm> position -- the exact
    // "side-by-side columns" / "caption + body" case docs/IMPORT_EXPORT_NOTES.md
    // says used to get flattened into one full-bleed text block. No
    // presentation.xml here, so the importer's default 16:9 (12192000x6858000 EMU)
    // slide size applies -- these EMU values were chosen to divide out evenly
    // against it.
    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree>
    <p:sp>
      <p:spPr><a:xfrm><a:off x="1219200" y="685800"/><a:ext cx="3048000" cy="1371600"/></a:xfrm></p:spPr>
      <p:txBody><a:bodyPr lIns="0" tIns="0" rIns="0" bIns="0"/><a:p><a:r><a:t>Left column</a:t></a:r></a:p></p:txBody>
    </p:sp>
    <p:sp>
      <p:spPr><a:xfrm><a:off x="6096000" y="3429000"/><a:ext cx="3048000" cy="1371600"/></a:xfrm></p:spPr>
      <p:txBody><a:p><a:r><a:t>Right column</a:t></a:r></a:p></p:txBody>
    </p:sp>
  </p:spTree></p:cSld>
</p:sld>"##;

    let bytes = build_single_slide_pptx(slide_xml);
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");

    let slide = &pres.slides[0];
    assert_eq!(slide.elements.len(), 2, "each shape must become its own element, not one flattened block");

    let text_blocks: Vec<_> = slide.elements.iter().filter_map(|el| match el {
        SlideElement::TextBlock { transform, block, .. } => Some((transform, block)),
        _ => None,
    }).collect();
    assert_eq!(text_blocks.len(), 2);

    let (t0, b0) = text_blocks[0];
    assert_eq!(b0.runs[0].text, "Left column");
    assert!((t0.x - 0.1).abs() < 1e-9, "x was {}", t0.x);
    assert!((t0.y - 0.1).abs() < 1e-9, "y was {}", t0.y);
    assert!((t0.w - 0.25).abs() < 1e-9, "w was {}", t0.w);
    assert!((t0.h - 0.2).abs() < 1e-9, "h was {}", t0.h);
    assert_eq!(t0.z_index, 0);

    let (t1, b1) = text_blocks[1];
    assert_eq!(b1.runs[0].text, "Right column");
    // No <a:bodyPr> insets: PowerPoint's defaults (0.1in sides, 0.05in top/bottom) move the text in.
    assert!((t1.x - (6096000.0 + 91440.0) / 12192000.0).abs() < 1e-9, "x was {}", t1.x);
    assert!((t1.y - (3429000.0 + 45720.0) / 6858000.0).abs() < 1e-9, "y was {}", t1.y);
    assert_eq!(t1.z_index, 1);

    // Distinct positions -- not both defaulted to the same full-bleed box.
    assert_ne!(t0.x, t1.x);
    assert_ne!(t0.y, t1.y);

    // Legacy flat `text` stays correct too, joining both shapes.
    assert_eq!(slide.text, "Left column\n\nRight column");
}

#[test]
fn test_pptx_import_emits_positioned_image_element_from_inline_picture() {
    use os_next::core::models::SlideElement;
    use std::io::Write;
    use zip::write::FileOptions;

    // A text shape plus an inline (body-level) picture -- the "positioned logo" /
    // "caption over a photo" case. Inline pictures (<p:pic>, as opposed to a
    // slide-level <p:bg> fill) were never imported at all before this rewrite.
    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <p:cSld><p:spTree>
    <p:sp>
      <p:txBody><a:p><a:r><a:t>Caption text</a:t></a:r></a:p></p:txBody>
    </p:sp>
    <p:pic>
      <p:nvPicPr><p:cNvPr id="3" name="Logo"/></p:nvPicPr>
      <p:blipFill><a:blip r:embed="rId1"/></p:blipFill>
      <p:spPr><a:xfrm><a:off x="9144000" y="457200"/><a:ext cx="1524000" cy="1524000"/></a:xfrm></p:spPr>
    </p:pic>
  </p:spTree></p:cSld>
</p:sld>"##;

    let fake_png_bytes: &[u8] = b"\x89PNG\r\n\x1a\nfake-inline-logo-bytes";

    let cursor = std::io::Cursor::new(Vec::new());
    let mut zip_writer = zip::ZipWriter::new(cursor);
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    zip_writer.start_file("ppt/slides/slide1.xml", options).unwrap();
    zip_writer.write_all(slide_xml.as_bytes()).unwrap();
    zip_writer.start_file("ppt/slides/_rels/slide1.xml.rels", options).unwrap();
    zip_writer.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="../media/logo.png"/>
</Relationships>"#).unwrap();
    zip_writer.start_file("ppt/media/logo.png", options).unwrap();
    zip_writer.write_all(fake_png_bytes).unwrap();
    let bytes = zip_writer.finish().unwrap().into_inner();

    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");

    let slide = &pres.slides[0];
    assert_eq!(slide.elements.len(), 2, "both the text shape and the inline picture must become elements");

    let image = slide.elements.iter().find_map(|el| match el {
        SlideElement::Image { transform, file_path, .. } => Some((transform, file_path.clone())),
        _ => None,
    }).expect("an Image element must be present");
    let (transform, file_path) = image;

    assert!(file_path.starts_with("/media/images/pptx_"), "unexpected path: {}", file_path);
    assert!(file_path.ends_with(".png"), "unexpected extension: {}", file_path);
    let saved_name = file_path.trim_start_matches("/media/images/");
    let saved_bytes = std::fs::read(media_dir.path().join(saved_name)).expect("extracted logo file should exist");
    assert_eq!(saved_bytes, fake_png_bytes);

    // Positioned where the <a:xfrm> actually said (top-right corner), not the
    // default full-bleed box.
    assert!((transform.x - 0.75).abs() < 1e-9, "x was {}", transform.x);
    assert!(transform.w < 0.2, "a small logo must not default to a full-bleed box; w was {}", transform.w);
    assert_eq!(transform.z_index, 1, "the picture is the second element to successfully resolve");

    // The text shape's own element is unaffected by the picture's presence.
    assert_eq!(slide.text, "Caption text");
}

#[test]
fn test_openlp_import_songs_sqlite() {
    let fixture_path = std::path::Path::new("tests/fixtures/openlp/songs-2.4.6.sqlite");
    assert!(fixture_path.exists(), "songs fixture must exist");

    let songs = OpenLPImporter::import_songs_db(fixture_path).expect("Should parse songs.sqlite");
    assert!(!songs.is_empty(), "Songs list should not be empty");
    println!("Imported {} songs from songs-2.4.6.sqlite", songs.len());

    let db = Database::in_memory().expect("In-memory SQLite database should create");
    for song in &songs {
        db.insert_song(song).expect("Should insert song into database");
    }

    let loaded = db.get_songs().expect("Should get songs from db");
    assert_eq!(loaded.len(), songs.len());

    // Check first song has slides and valid id
    let first = &songs[0];
    assert!(!first.title.is_empty());
    assert!(!first.slides.is_empty());
    assert!(!first.id.is_empty());
    assert_eq!(first.theme_name.as_deref(), Some("Moss on tree"));
    assert_eq!(loaded[0].theme_name.as_deref(), Some("Moss on tree"));
}

#[test]
fn test_openlp_import_bible_sqlite() {
    let fixture_path = std::path::Path::new("tests/fixtures/openlp/bible-tests.sqlite");
    assert!(fixture_path.exists(), "bible fixture must exist");

    let scriptures = OpenLPImporter::import_bible_db(fixture_path).expect("Should parse bible sqlite");
    assert!(!scriptures.is_empty(), "Scriptures should not be empty");
    println!("Imported {} scripture chapters from bible-tests.sqlite", scriptures.len());

    let db = Database::in_memory().expect("In-memory SQLite database should create");
    for scrip in &scriptures {
        db.insert_scripture(scrip).expect("Should insert scripture into db");
    }

    // Verify verse tags were cleaned
    for item in &scriptures {
        for v in &item.verses {
            assert!(!v.text.contains("{su}"), "Verse text should not contain OpenLP {{su}} tag");
            assert!(!v.text.contains("{/su}"), "Verse text should not contain OpenLP {{/su}} tag");
        }
    }
}

#[test]
fn test_openlp_import_service_item_json() {
    let fixture_path = std::path::Path::new("tests/fixtures/openlp/serviceitem-song.osj");
    assert!(fixture_path.exists(), "serviceitem json fixture must exist");

    let json_str = std::fs::read_to_string(fixture_path).expect("Should read serviceitem json");
    let schedule = OpenLPImporter::import_openlp_service_json(&json_str).expect("Should parse serviceitem json");

    assert!(!schedule.items.is_empty(), "Schedule should contain items");
    let item = &schedule.items[0];
    assert_eq!(item.title, "Amazing Grace");
    assert!(!item.slides.is_empty(), "Item should have slides");
    println!("Imported service item '{}' with {} slides", item.title, item.slides.len());
}

#[test]
fn test_openlp_service_zip_osz_loading() {
    let fixture_path = std::path::Path::new("tests/fixtures/openlp/test.osz");
    assert!(fixture_path.exists(), "test.osz fixture must exist");

    let bytes = std::fs::read(fixture_path).expect("Should read test.osz bytes");
    let schedule = EwsxManager::load_schedule_from_bytes(&bytes, "test.osz").expect("Should load schedule from .osz zip archive");

    assert!(!schedule.items.is_empty(), "Schedule should have items");
    println!("Loaded schedule '{}' from test.osz with {} items", schedule.title, schedule.items.len());
    for item in &schedule.items {
        println!("  Item: {} ({} slides)", item.title, item.slides.len());
    }
}

#[test]
fn test_openlp_detect_and_import_local() {
    let db = Database::in_memory().expect("In-memory SQLite database should create");
    let result = OpenLPImporter::detect_and_import_local(&db, None).expect("Should detect and import local");
    println!("Detect and import local result: {:?}", result);
    if !OpenLPImporter::find_local_openlp_dirs().is_empty() {
        assert!(result.success);
        assert!(result.songs_count > 0 || result.bibles_count > 0);
    }
}

#[test]
fn test_openlp_theme_xml_resolution_and_backgrounds() {
    use std::io::Cursor;
    use std::io::Write;
    use zip::write::FileOptions;
    use os_next::storage::openlp_import::extract_xml_tag_content;

    // 1. Verify extract_xml_tag_content helper
    let sample_xml = "<theme><name>TestTheme</name><color>#ff1122</color></theme>";
    assert_eq!(extract_xml_tag_content(sample_xml, "name").as_deref(), Some("TestTheme"));
    assert_eq!(extract_xml_tag_content(sample_xml, "color").as_deref(), Some("#ff1122"));
    assert_eq!(extract_xml_tag_content(sample_xml, "nonexistent"), None);

    // 2. Solid color theme XML
    let solid_xml = r#"<theme version="2.0">
  <name>SolidBlue</name>
  <background type="solid">
    <color>#003366</color>
  </background>
</theme>"#;
    let solid_bg = OpenLPImporter::parse_openlp_theme_xml(solid_xml, None, None);
    match solid_bg {
        Some(SlideBackground::Solid(c)) => assert_eq!(c, "#003366"),
        other => panic!("Expected Solid background, got {:?}", other),
    }

    // 3. Gradient theme XML
    let gradient_xml = r#"<theme version="2.0">
  <name>GradSun</name>
  <background type="gradient">
    <startColor>#ff0000</startColor>
    <endColor>#0000ff</endColor>
    <direction>horizontal</direction>
  </background>
</theme>"#;
    let grad_bg = OpenLPImporter::parse_openlp_theme_xml(gradient_xml, None, None);
    match grad_bg {
        Some(SlideBackground::Gradient { kind, stops, angle_deg }) => {
            assert_eq!(kind, "linear");
            assert_eq!(stops.len(), 2);
            assert_eq!(stops[0].color, "#ff0000");
            assert_eq!(stops[1].color, "#0000ff");
            assert_eq!(angle_deg, Some(90.0));
        }
        other => panic!("Expected Gradient background, got {:?}", other),
    }

    // 4. Image theme XML in a directory
    let temp_theme_dir = tempfile::tempdir().unwrap();
    let img_path = temp_theme_dir.path().join("forest.jpg");
    // Real magic bytes: importers now sniff content type instead of trusting the extension.
    std::fs::write(&img_path, b"\xFF\xD8\xFF\xE0fake-jpeg-bytes").unwrap();

    let img_xml = r#"<theme version="2.0">
  <name>ForestTheme</name>
  <background type="image">
    <filename>forest.jpg</filename>
  </background>
</theme>"#;
    let media_dir = tempfile::tempdir().unwrap();
    let img_bg = OpenLPImporter::parse_openlp_theme_xml(img_xml, Some(temp_theme_dir.path()), Some(media_dir.path()));
    match img_bg {
        Some(SlideBackground::Image { file_path, opacity }) => {
            assert_eq!(opacity, 1.0);
            assert!(file_path.starts_with("/media/images/openlp_"), "unexpected file path: {}", file_path);
            let saved_name = file_path.trim_start_matches("/media/images/");
            assert!(media_dir.path().join(saved_name).exists(), "Extracted media file should exist");
        }
        other => panic!("Expected Image background, got {:?}", other),
    }

    // 5. OpenLP .otz zip package
    let otz_cursor = Cursor::new(Vec::new());
    let mut zip_writer = zip::ZipWriter::new(otz_cursor);
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    let otz_xml = r#"<theme version="2.0">
  <name>Moss on tree</name>
  <background type="image">
    <filename>climbing-moss.jpeg</filename>
  </background>
</theme>"#;
    zip_writer.start_file("Moss on tree/Moss on tree.xml", options).unwrap();
    zip_writer.write_all(otz_xml.as_bytes()).unwrap();
    zip_writer.start_file("Moss on tree/climbing-moss.jpeg", options).unwrap();
    zip_writer.write_all(b"\xFF\xD8\xFF\xE0fake-climbing-moss-bytes").unwrap();
    let otz_bytes = zip_writer.finish().unwrap().into_inner();

    let otz_bg = OpenLPImporter::parse_openlp_otz(Cursor::new(otz_bytes), Some(media_dir.path()));
    match otz_bg {
        Some(SlideBackground::Image { file_path, opacity }) => {
            assert_eq!(opacity, 1.0);
            assert!(file_path.starts_with("/media/images/openlp_"));
            assert!(file_path.ends_with(".jpg"), "extension comes from the sniffed content type");
            let saved_name = file_path.trim_start_matches("/media/images/");
            let content = std::fs::read(media_dir.path().join(saved_name)).unwrap();
            assert_eq!(content, b"\xFF\xD8\xFF\xE0fake-climbing-moss-bytes");
        }
        other => panic!("Expected Image background from .otz, got {:?}", other),
    }

    // 6. import_songs_db_with_media with theme resolution on disk
    let songs_dir = tempfile::tempdir().unwrap();
    let orig_db = std::path::Path::new("tests/fixtures/openlp/songs-2.4.6.sqlite");
    let copied_db = songs_dir.path().join("songs.sqlite");
    std::fs::copy(orig_db, &copied_db).unwrap();

    let themes_dir = songs_dir.path().join("themes").join("Moss on tree");
    std::fs::create_dir_all(&themes_dir).unwrap();
    std::fs::write(
        themes_dir.join("Moss on tree.xml"),
        r#"<theme version="2.0">
  <name>Moss on tree</name>
  <background type="solid">
    <color>#2e5c1e</color>
  </background>
</theme>"#,
    ).unwrap();

    let songs = OpenLPImporter::import_songs_db_with_media(&copied_db, Some(media_dir.path()))
        .expect("Should import songs and resolve theme");
    assert!(!songs.is_empty());
    let song = &songs[0];
    assert_eq!(song.theme_name.as_deref(), Some("Moss on tree"));
    for slide in &song.slides {
        assert_eq!(slide.background.as_deref(), Some("#2e5c1e"));
        match &slide.background_v2 {
            Some(SlideBackground::Solid(c)) => assert_eq!(c, "#2e5c1e"),
            other => panic!("Expected Solid slide background, got {:?}", other),
        }
    }
}

#[test]
fn test_openlp_service_theme_wiring() {
    let media_dir = tempfile::tempdir().unwrap();
    let themes_dir = media_dir.path().join("themes");
    std::fs::create_dir_all(&themes_dir).unwrap();
    std::fs::write(
        themes_dir.join("Sunset.xml"),
        r#"<theme version="2.0">
  <name>Sunset</name>
  <background type="gradient">
    <startColor>#ff7e5f</startColor>
    <endColor>#feb47b</endColor>
    <direction>vertical</direction>
  </background>
</theme>"#,
    ).unwrap();

    let service_json = r#"[
  {
    "serviceitem": {
      "header": {
        "title": "Holy Holy Holy",
        "theme": "Sunset",
        "plugin": "songs"
      },
      "data": [
        {
          "raw_slide": "Holy, Holy, Holy! Lord God Almighty!",
          "verseTag": "V1"
        },
        {
          "raw_slide": "Early in the morning our song shall rise to Thee;",
          "verseTag": "V2"
        }
      ]
    }
  }
]"#;

    let schedule = OpenLPImporter::import_openlp_service_json_with_media(service_json, Some(media_dir.path()))
        .expect("Should import service JSON with theme");
    assert_eq!(schedule.items.len(), 1);
    let item = &schedule.items[0];
    assert_eq!(item.title, "Holy Holy Holy");
    assert!(item.background.is_some(), "ScheduleItem background must be set from theme");
    assert!(item.background.as_ref().unwrap().contains("linear-gradient"));
    assert_eq!(item.slides.len(), 2);

    for slide in &item.slides {
        assert_eq!(slide.background, item.background);
        match &slide.background_v2 {
            Some(SlideBackground::Gradient { stops, angle_deg, .. }) => {
                assert_eq!(stops.len(), 2);
                assert_eq!(stops[0].color, "#ff7e5f");
                assert_eq!(stops[1].color, "#feb47b");
                assert_eq!(*angle_deg, Some(180.0));
            }
            other => panic!("Expected Gradient background on slide, got {:?}", other),
        }
    }
}

#[test]
fn test_freeshow_show_import_minimal_and_runs() {
    let media_dir = tempfile::tempdir().unwrap();

    // FreeShow show JSON in array wrapper format: [ id, show_object ]
    let json_str = r#"[
  "show_test_001",
  {
    "name": "Great Is Thy Faithfulness",
    "meta": {
      "artist": "Thomas Chisholm",
      "CCLI": "18944"
    },
    "settings": {
      "activeLayout": "layout_main"
    },
    "layouts": {
      "layout_main": {
        "slides": [
          { "id": "slide_v1" },
          { "id": "slide_c1" }
        ]
      }
    },
    "slides": {
      "slide_v1": {
        "group": "Verse 1",
        "items": [
          {
            "type": "text",
            "lines": [
              {
                "align": "center",
                "text": [
                  { "value": "Great is Thy " },
                  {
                    "value": "faithfulness",
                    "style": "font-weight: bold; font-style: italic; color: #ff9900; text-decoration: underline line-through; font-family: Inter; letter-spacing: 2px;"
                  },
                  { "value": ", O God my Father," }
                ]
              },
              {
                "align": "center",
                "text": [
                  { "value": "There is no shadow of turning with Thee." }
                ]
              }
            ]
          }
        ]
      },
      "slide_c1": {
        "group": "Chorus",
        "items": [
          {
            "type": "text",
            "lines": [
              {
                "align": "right",
                "text": [
                  { "value": "Great is Thy faithfulness! Morning by morning new mercies I see;" }
                ]
              }
            ]
          }
        ]
      }
    }
  }
]"#;

    let schedule = FreeShowShowImporter::import_show_bytes(json_str.as_bytes(), media_dir.path())
        .expect("FreeShow import should parse show successfully");

    assert_eq!(schedule.items.len(), 1);
    let item = &schedule.items[0];
    assert_eq!(item.title, "Great Is Thy Faithfulness");
    assert_eq!(item.subtitle.as_deref(), Some("Thomas Chisholm"));
    assert_eq!(item.item_type, "song");
    assert_eq!(item.slides.len(), 2);

    // Slide 1 (Verse 1)
    let slide_1 = &item.slides[0];
    assert_eq!(slide_1.label.as_deref(), Some("Verse 1"));
    assert_eq!(slide_1.header.as_deref(), Some("V1"));
    assert_eq!(slide_1.elements.len(), 1);

    if let SlideElement::TextBlock { block, .. } = &slide_1.elements[0] {
        assert_eq!(block.paragraph_style.align, "center");
        assert_eq!(block.runs.len(), 5);

        // Run 0: "Great is Thy "
        assert_eq!(block.runs[0].text, "Great is Thy ");
        assert!(!block.runs[0].bold);
        assert!(!block.runs[0].italic);

        // Run 1: "faithfulness" formatted
        assert_eq!(block.runs[1].text, "faithfulness");
        assert!(block.runs[1].bold);
        assert!(block.runs[1].italic);
        assert!(block.runs[1].underline);
        assert!(block.runs[1].strike);
        assert_eq!(block.runs[1].color, "#ff9900");
        assert_eq!(block.runs[1].font_family, "Inter");
        assert_eq!(block.runs[1].letter_spacing_px, 2.0);

        // Run 2: ", O God my Father,"
        assert_eq!(block.runs[2].text, ", O God my Father,");

        // Run 3: "\n" neutral paragraph break
        assert_eq!(block.runs[3].text, "\n");

        // Run 4: "There is no shadow of turning with Thee."
        assert_eq!(block.runs[4].text, "There is no shadow of turning with Thee.");
    } else {
        panic!("Expected TextBlock element");
    }

    // Slide 2 (Chorus)
    let slide_2 = &item.slides[1];
    assert_eq!(slide_2.label.as_deref(), Some("Chorus"));
    assert_eq!(slide_2.header.as_deref(), Some("C1"));
    if let SlideElement::TextBlock { block, .. } = &slide_2.elements[0] {
        assert_eq!(block.paragraph_style.align, "right");
        assert_eq!(block.runs[0].text, "Great is Thy faithfulness! Morning by morning new mercies I see;");
    } else {
        panic!("Expected TextBlock element");
    }

    // Arrangement verification
    assert_eq!(item.arrangement.len(), 2);
    assert_eq!(item.arrangement[0].section_id, "V1");
    assert_eq!(item.arrangement[0].source_slide_index, 0);
    assert_eq!(item.arrangement[1].section_id, "C1");
    assert_eq!(item.arrangement[1].source_slide_index, 1);
}

#[test]
fn test_freeshow_show_import_backgrounds_and_media() {
    let media_dir = tempfile::tempdir().unwrap();

    let json_str = r##"{
  "name": "Background Showcase",
  "settings": {
    "activeLayout": "l1"
  },
  "layouts": {
    "l1": {
      "slides": [
        { "id": "s_solid" },
        { "id": "s_media" }
      ]
    }
  },
  "slides": {
    "s_solid": {
      "color": "#1a2b3c",
      "items": [
        {
          "type": "text",
          "lines": [{ "text": [{ "value": "Solid Slide" }] }]
        }
      ]
    },
    "s_media": {
      "settings": {
        "backgroundImage": "media_bg_1"
      },
      "items": [
        {
          "type": "text",
          "lines": [{ "text": [{ "value": "Media Slide" }] }]
        }
      ]
    }
  },
  "media": {
    "media_bg_1": {
      "name": "bg.png",
      "base64": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="
    }
  }
}"##;

    let schedule = FreeShowShowImporter::import_show_bytes(json_str.as_bytes(), media_dir.path())
        .expect("FreeShow import should succeed");

    assert_eq!(schedule.items.len(), 1);
    let item = &schedule.items[0];
    assert_eq!(item.slides.len(), 2);

    // Slide 0: Solid background
    let s0 = &item.slides[0];
    assert_eq!(s0.background.as_deref(), Some("#1a2b3c"));
    match &s0.background_v2 {
        Some(SlideBackground::Solid(c)) => assert_eq!(c, "#1a2b3c"),
        other => panic!("Expected Solid background, got {:?}", other),
    }

    // Slide 1: Media background extracted to disk
    let s1 = &item.slides[1];
    assert!(s1.background.is_some());
    match &s1.background_v2 {
        Some(SlideBackground::Image { file_path, opacity }) => {
            assert_eq!(*opacity, 1.0);
            assert!(file_path.starts_with("/media/images/freeshow_"), "unexpected path: {}", file_path);
            assert!(file_path.ends_with(".png"), "unexpected extension: {}", file_path);
            let filename = file_path.trim_start_matches("/media/images/");
            let extracted_path = media_dir.path().join(filename);
            assert!(extracted_path.exists(), "Extracted media file must exist on disk");
            let bytes = std::fs::read(&extracted_path).unwrap();
            assert!(!bytes.is_empty(), "Extracted media file must not be empty");
        }
        other => panic!("Expected Image background from media, got {:?}", other),
    }
}

#[test]
fn test_freeshow_schedule_dispatcher() {
    use std::io::Write;
    use zip::write::FileOptions;

    let show_json = r#"{
  "name": "Dispatcher Test",
  "settings": { "activeLayout": "l1" },
  "layouts": { "l1": { "slides": [{ "id": "s1" }] } },
  "slides": {
    "s1": {
      "items": [{ "type": "text", "lines": [{ "text": [{ "value": "Dispatcher slide" }] }] }]
    }
  }
}"#;

    // 1. Direct .show bytes
    let sched1 = EwsxManager::load_schedule_from_bytes(show_json.as_bytes(), "test.show")
        .expect("EwsxManager should dispatch .show files");
    assert_eq!(sched1.items.len(), 1);
    assert_eq!(sched1.items[0].title, "Dispatcher Test");

    // 2. Direct .project bytes
    let sched2 = EwsxManager::load_schedule_from_bytes(show_json.as_bytes(), "test.project")
        .expect("EwsxManager should dispatch .project files");
    assert_eq!(sched2.items.len(), 1);
    assert_eq!(sched2.items[0].title, "Dispatcher Test");

    // 3. Zip archive containing a .show file
    let cursor = std::io::Cursor::new(Vec::new());
    let mut zip_writer = zip::ZipWriter::new(cursor);
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    zip_writer.start_file("deck.show", options).unwrap();
    zip_writer.write_all(show_json.as_bytes()).unwrap();
    let zip_bytes = zip_writer.finish().unwrap().into_inner();

    let sched3 = EwsxManager::load_schedule_from_bytes(&zip_bytes, "packaged.zip")
        .expect("EwsxManager should dispatch zip archives containing .show files");
    assert_eq!(sched3.items.len(), 1);
    assert_eq!(sched3.items[0].title, "Dispatcher Test");
}

#[tokio::test]
async fn test_freeshow_import_http_route() {
    use base64::Engine;

    let test_dir = tempfile::tempdir().unwrap();
    let db_path = test_dir.path().join("test_http.db");
    let db = open_db(&db_path).expect("Database::new");
    let web_dir = test_dir.path().join("web");
    std::fs::create_dir_all(web_dir.join("media").join("images")).unwrap();

    let event_log = Arc::new(EventLog::with_initial_sequence(2000, 0));
    let engine = Arc::new(ShowEngine::new(event_log));
    let asset_graph = Arc::new(AssetGraph::new(&web_dir));
    let (tx, _rx) = tokio::sync::broadcast::channel(512);

    let app_state = os_next::api::ws::AppState {
        tx,
        engine,
        asset_graph,
        web_dir: web_dir.clone(),
        media_dir: web_dir.clone(),
        ..base_app_state(db.clone())
    };

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    serve(listener, app_state);

    let raw_show = r#"[
  "http_show_1",
  {
    "name": "Live HTTP Test Song",
    "meta": { "author": "John Wesley" },
    "settings": { "activeLayout": "l1" },
    "layouts": { "l1": { "slides": [{ "id": "s1" }] } },
    "slides": {
      "s1": {
        "group": "Verse 1",
        "items": [{ "type": "text", "lines": [{ "text": [{ "value": "O for a thousand tongues to sing" }] }] }]
      }
    }
  }
]"#;

    let b64 = base64::engine::general_purpose::STANDARD.encode(raw_show.as_bytes());
    let payload = serde_json::json!({
        "file_data_base64": b64
    });

    let client = reqwest::Client::new();
    let resp = client.post(format!("http://{}/api/import/freeshow-show", addr))
        .header("x-host-token", "test_host_session_token")
        .json(&payload)
        .send()
        .await
        .expect("HTTP request should succeed");

    assert_eq!(resp.status(), reqwest::StatusCode::OK);

    let body_json: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body_json["success"], true);
    assert_eq!(body_json["title"], "Live HTTP Test Song");
    assert_eq!(body_json["type"], "song");
    assert_eq!(body_json["slide_count"], 1);

    // Verify it actually saved into the SQLite database
    let songs = db.get_songs().expect("Songs should be retrieved from db");
    assert!(songs.iter().any(|s| s.title == "Live HTTP Test Song"));
}

#[tokio::test]
async fn test_lcspring_ewpx_presentation_bullets_and_transforms() {
    use os_next::core::models::SlideElement;

    let Some(ewpx_path) = test_doc("LCspring.ewpx") else { return };

    let schedule = EwsxManager::load_schedule_from_ewsx(&ewpx_path).expect("Should load LCspring.ewpx");
    assert!(!schedule.items.is_empty(), "Schedule should contain items");

    // Verify presentation items have autofit: false and custom transforms
    let presentation_items: Vec<_> = schedule.items.iter().filter(|it| it.item_type == "presentation").collect();
    assert!(!presentation_items.is_empty(), "Should contain presentation items");

    let mut found_bullet = false;
    let mut found_custom_bullet = false;
    let mut found_custom_transform = false;

    for item in &presentation_items {
        for slide in &item.slides {
            for el in &slide.elements {
                if let SlideElement::TextBlock { transform, block, .. } = el {
                    // Rule: Autosizing should only apply to songs and scripture
                    assert!(!block.autofit, "Presentation text blocks must have autofit = false");

                    // Bounding boxes must not be stretched to default when real coordinates exist
                    if (transform.w - 0.2775).abs() < 0.01 && (transform.y - 0.7002).abs() < 0.01 {
                        found_custom_transform = true;
                    }

                    // Font sizes should not be at 73pt template ceiling
                    for run in &block.runs {
                        assert!(run.font_size_pt <= 68.0, "Presentation fonts should be scaled below 70pt ceiling, got {}", run.font_size_pt);
                    }
                }
            }

            if slide.text.contains("• TODAY - Sacrificial Giving") {
                found_bullet = true;
            }
            if slide.text.contains("✱ Please see the Pastor") {
                found_custom_bullet = true;
            }
        }
    }

    assert!(found_bullet, "Should have parsed standard bullet point (•)");
    assert!(found_custom_bullet, "Should have parsed custom glyph bullet (✱)");
    assert!(found_custom_transform, "Should have preserved custom non-default element transform coordinates");
}

// Inputs found by `fuzz/` (see docs/FUZZING.md) that used to panic; each must
// now return normally. Fixtures are the raw libFuzzer crash artifacts.
#[test]
fn test_fuzz_regressions_do_not_panic() {
    let ewsx: &[u8] = include_bytes!("../fixtures/fuzz_regressions/ewsx_import.bin");
    let _ = EwsxManager::load_schedule_from_bytes(ewsx, "fuzz");

    let theme = String::from_utf8_lossy(include_bytes!("../fixtures/fuzz_regressions/openlp_theme.bin")).into_owned();
    let _ = OpenLPImporter::parse_openlp_theme_xml(&theme, None, None);

    let rtf = String::from_utf8_lossy(include_bytes!("../fixtures/fuzz_regressions/rtf_parse.bin")).into_owned();
    let _ = os_next::storage::rtf::parse_rtf(&rtf);

    let scripture = String::from_utf8_lossy(include_bytes!("../fixtures/fuzz_regressions/scripture_ref.bin")).into_owned();
    let _ = parse_scripture_reference(&scripture);
    let _ = parse_scripture_reference("John 3 16–18");
    let _ = parse_scripture_reference("John 3:16–18");
}

// Importers copy media referenced by untrusted files into the web-served
// media dir. Active content (HTML/SVG) and non-media files (a local path such
// as /etc/passwd) must be refused rather than copied under a servable name.
#[test]
fn test_importers_refuse_non_media_files_for_served_media_dir() {
    let theme_dir = tempfile::tempdir().unwrap();
    std::fs::write(theme_dir.path().join("evil.html"), b"<script>alert(1)</script>").unwrap();
    std::fs::write(theme_dir.path().join("evil.jpg"), b"<svg onload=alert(1)/>").unwrap();
    let media_dir = tempfile::tempdir().unwrap();

    for name in ["evil.html", "evil.jpg"] {
        let xml = format!(
            r#"<theme version="2.0"><name>T</name><background type="image"><filename>{}</filename></background></theme>"#,
            name
        );
        let bg = OpenLPImporter::parse_openlp_theme_xml(&xml, Some(theme_dir.path()), Some(media_dir.path()));
        assert!(bg.is_none(), "{} must not be imported as a background", name);
    }
    assert_eq!(std::fs::read_dir(media_dir.path()).unwrap().count(), 0, "nothing should be copied");
}

#[test]
fn test_sniff_audio_ext_recognizes_real_audio_and_rejects_impostors() {
    use os_next::storage::media_sniff::sniff_audio_ext;
    assert_eq!(sniff_audio_ext(b"ID3\x03\x00\x00\x00\x00\x00\x00"), Some("mp3"));
    // A bare mp3 stream (no ID3 tag) is only recognized by a real, frame-chaining MPEG bitstream
    // (src/storage/media_sniff.rs's own tests cover this in depth); 4 bytes of sync pattern alone is not enough.
    assert_eq!(sniff_audio_ext(&[0xFF, 0xFB, 0x90, 0x00]), None, "a lone header with nothing real following it must not pass");
    assert_eq!(sniff_audio_ext(b"RIFF\0\0\0\0WAVEfmt "), Some("wav"));
    assert_eq!(sniff_audio_ext(b"fLaC\0\0\0\"xxxx"), Some("flac"));
    assert_eq!(sniff_audio_ext(b"OggS\0\x02\0\0\0\0\0\0\0\0OpusHead\x01\x02"), Some("opus"));
    assert_eq!(sniff_audio_ext(b"OggS\0\x02\0\0\0\0\0\0\0\0\x01vorbis"), Some("ogg"));
    assert_eq!(sniff_audio_ext(b"\0\0\0\x18ftypM4A \0\0\0\0"), Some("m4a"));
    assert_eq!(sniff_audio_ext(b"<html><script>alert(1)</script></html>"), None);
    assert_eq!(sniff_audio_ext(b"GIF89a"), None, "an image is not audio, even if someone names it x.mp3");
    assert_eq!(sniff_audio_ext(b""), None);
}

// ---------------------------------------------------------------------------------------------
// ODP import (testdata/odp/fixture.odp: a real presentation built and saved by actual
// LibreOffice via pyuno, not hand-authored XML -- see testdata/odp/README.md)
// ---------------------------------------------------------------------------------------------

#[test]
fn test_odp_import_against_a_real_libreoffice_fixture() {
    let tmp = tempfile::tempdir().unwrap();
    let media_dir = tmp.path().join("media/images");
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/odp/fixture.odp")).unwrap();
    let pres = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "My Deck", &media_dir).expect("real LibreOffice output must import");

    assert_eq!(pres.title, "My Deck", "no dc:title in this fixture's meta.xml, so the file stem is used");
    assert_eq!(pres.slides.len(), 2);

    // Slide 1: one text box, two paragraphs. First paragraph: a plain run then a styled run
    // (LibreOffice's own editor merged "World" and " plain" into one run sharing the same
    // direct formatting once both were typed under the same character attributes -- a real
    // editing-model behavior, not an importer bug; see testdata/odp/README.md).
    let s1 = &pres.slides[0];
    assert_eq!(s1.elements.len(), 1, "{:?}", s1.elements.iter().map(|e| e.id()).collect::<Vec<_>>());
    let os_next::core::models::SlideElement::TextBlock { transform, block, .. } = &s1.elements[0] else { panic!("expected a TextBlock") };
    // "Hello " (plain), "World plain" (styled -- LibreOffice's own editor merged "World" and
    // " plain" into one run under the same direct formatting once both were typed with the same
    // character attributes active; a real editing-model behavior, not an importer bug), "\n"
    // (the paragraph break), "Second paragraph left" (styled the same way, independently, in its
    // own paragraph -- see testdata/odp/README.md).
    assert_eq!(block.runs.len(), 4, "{:?}", block.runs);
    assert_eq!(block.runs[0].text, "Hello ");
    assert!(!block.runs[0].bold && !block.runs[0].italic);
    let styled = &block.runs[1];
    assert_eq!(styled.text, "World plain");
    assert!(styled.bold && styled.italic, "{:?}", styled);
    assert_eq!(styled.color.to_lowercase(), "#ff0000");
    assert!(styled.font_family.starts_with("\"Liberation Sans\""), "{}", styled.font_family);
    // 28pt on the fixture's 15.75cm-tall page, onto this app's 11.25in canvas.
    assert!((styled.font_size_pt - 28.0 * 11.25 / (15.75 / 2.54)).abs() < 0.06, "{}", styled.font_size_pt);
    assert_eq!(block.runs[2].text, "\n");
    let styled2 = &block.runs[3];
    assert_eq!(styled2.text, "Second paragraph left");
    assert!(styled2.bold && styled2.italic && styled2.color.eq_ignore_ascii_case("#ff0000"));
    // One alignment per text box: the one most of the text uses ("Second paragraph left" is longer).
    assert_eq!(block.paragraph_style.align, "left");
    // Position: svg:x=2cm y=1.5cm w=16cm h=3cm on a 28cm x 15.75cm page, the text inside the
    // frame's padding (0.25cm left/right, 0.125cm top/bottom).
    assert!((transform.x - 2.25 / 28.0).abs() < 0.001, "{}", transform.x);
    assert!((transform.y - 1.625 / 15.75).abs() < 0.001, "{}", transform.y);
    assert!((transform.w - 15.5 / 28.0).abs() < 0.001, "{}", transform.w);
    assert!((transform.h - 2.75 / 15.75).abs() < 0.001, "{}", transform.h);
    assert_eq!(transform.z_index, 0);
    assert!(s1.text.contains("Hello World plain"), "{}", s1.text);

    // Slide 2: the green rectangle (a bare `draw:rect`, not a `draw:frame`), the image, and the
    // second text box all come through now, each at its own position, document order preserved.
    let s2 = &pres.slides[1];
    assert_eq!(s2.elements.len(), 3, "{:?}", s2.elements.iter().map(|e| e.id()).collect::<Vec<_>>());

    let os_next::core::models::SlideElement::Shape { transform: shp_t, shape_kind, fill_color, .. } = &s2.elements[0] else { panic!("expected the rectangle first (document order)") };
    assert_eq!(shape_kind, "rect");
    assert_eq!(fill_color.to_lowercase(), "#00aa00");
    assert_eq!(shp_t.z_index, 0);
    assert!((shp_t.x - 1.0 / 28.0).abs() < 0.001, "{}", shp_t.x);
    assert!((shp_t.w - 5.0 / 28.0).abs() < 0.001, "{}", shp_t.w);

    let os_next::core::models::SlideElement::Image { transform: img_t, file_path, .. } = &s2.elements[1] else { panic!("expected the image second (document order)") };
    assert!(file_path.starts_with("/media/images/odp_"), "{file_path}");
    assert_eq!(img_t.z_index, 1);
    assert!((img_t.x - 3.0 / 28.0).abs() < 0.001);
    let saved = media_dir.join(file_path.trim_start_matches("/media/images/"));
    assert!(saved.is_file(), "the embedded PNG must actually be written to media_dir");
    assert_eq!(std::fs::metadata(&saved).unwrap().len() > 0, true);

    let os_next::core::models::SlideElement::TextBlock { transform: t2, block: b2, .. } = &s2.elements[2] else { panic!("expected the second text box third") };
    assert_eq!(b2.runs[0].text, "Second slide title");
    assert_eq!(t2.z_index, 2);
}

#[test]
fn test_odp_import_backgrounds_notes_bare_text_and_error_cases() {
    let tmp = tempfile::tempdir().unwrap();
    let media_dir = tmp.path().join("media/images");

    let content_xml = r##"<?xml version="1.0"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
  xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
  xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
  xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
  xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
  xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0">
<office:automatic-styles>
  <style:style style:name="dp1" style:family="drawing-page">
    <style:drawing-page-properties draw:fill="solid" draw:fill-color="#336699"/>
  </style:style>
  <style:style style:name="dp2" style:family="drawing-page">
    <style:drawing-page-properties draw:fill="bitmap" draw:fill-image-name="bg1"/>
  </style:style>
  <draw:fill-image draw:name="bg1" xlink:href="Pictures/bg.png"/>
</office:automatic-styles>
<office:body><office:presentation>
  <draw:page draw:name="page1" draw:style-name="dp1" draw:master-page-name="Default">
    <draw:frame svg:x="1cm" svg:y="1cm" svg:width="10cm" svg:height="2cm">
      <draw:text-box><text:p>Bare paragraph, no span</text:p></draw:text-box>
    </draw:frame>
    <presentation:notes draw:style-name="dp1">
      <draw:page-thumbnail svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm" presentation:class="page"/>
      <draw:frame presentation:class="notes"><draw:text-box><text:p>Speaker note line one</text:p><text:p>line two</text:p></draw:text-box></draw:frame>
    </presentation:notes>
  </draw:page>
  <draw:page draw:name="page2" draw:style-name="dp2" draw:master-page-name="Default">
    <draw:frame svg:x="1cm" svg:y="1cm" svg:width="5cm" svg:height="2cm"><draw:text-box><text:p>Image bg slide</text:p></draw:text-box></draw:frame>
  </draw:page>
</office:presentation></office:body>
</office:document-content>"##;
    let styles_xml = r##"<?xml version="1.0"?>
<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0">
  <office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles>
  <office:automatic-styles>
    <style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="28cm" fo:page-height="15.75cm"/></style:page-layout>
  </office:automatic-styles>
</office:document-styles>"##;
    let png = [0x89u8, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0,0,0,0];
    let zip_bytes = make_zip(&[
        ("mimetype", b"application/vnd.oasis.opendocument.presentation"),
        ("content.xml", content_xml.as_bytes()),
        ("styles.xml", styles_xml.as_bytes()),
        ("Pictures/bg.png", &png),
    ]);
    let pres = os_next::storage::OdpImporter::import_odp_bytes(&zip_bytes, "Stem", &media_dir).unwrap();
    assert_eq!(pres.title, "Stem", "no meta.xml at all: falls back to the file stem");
    assert_eq!(pres.slides.len(), 2);

    let s1 = &pres.slides[0];
    assert_eq!(s1.background.as_deref(), Some("#336699"));
    assert_eq!(s1.speaker_notes.as_deref(), Some("Speaker note line one\nline two"));
    let os_next::core::models::SlideElement::TextBlock { block, .. } = &s1.elements[0] else { panic!() };
    assert_eq!(block.runs.len(), 1);
    assert_eq!(block.runs[0].text, "Bare paragraph, no span");
    assert_eq!(block.runs[0].color, "#ffffff", "no style at all: automatic, so white on this dark (#336699) page, as LibreOffice shows it");

    let s2 = &pres.slides[1];
    match s2.background_v2.as_ref().unwrap() {
        os_next::core::models::SlideBackground::Image { file_path, .. } => {
            assert!(media_dir.join(file_path.trim_start_matches("/media/images/")).is_file());
        }
        other => panic!("expected an Image background: {other:?}"),
    }

    // Error cases: never panics, always a readable Err.
    assert!(os_next::storage::OdpImporter::import_odp_bytes(b"not a zip", "x", &media_dir).is_err());
    let wrong_mime = make_zip(&[("mimetype", b"application/zip"), ("content.xml", b"<office:document-content/>")]);
    assert!(os_next::storage::OdpImporter::import_odp_bytes(&wrong_mime, "x", &media_dir).is_err());
    let no_pages = make_zip(&[
        ("mimetype", b"application/vnd.oasis.opendocument.presentation"),
        ("content.xml", b"<office:document-content><office:body><office:presentation/></office:body></office:document-content>"),
    ]);
    assert!(os_next::storage::OdpImporter::import_odp_bytes(&no_pages, "x", &media_dir).is_err());
}

#[test]
fn test_odp_import_reconstructs_shapes_lines_tables_and_groups() {
    let tmp = tempfile::tempdir().unwrap();
    let media_dir = tmp.path().join("media/images");

    let content_xml = r##"<?xml version="1.0"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
  xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
  xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
  xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
  xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
  xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0">
<office:automatic-styles>
  <style:style style:name="grEllipse" style:family="graphic"><style:graphic-properties draw:fill-color="#ff0000" draw:stroke="none"/></style:style>
  <style:style style:name="grTri" style:family="graphic"><style:graphic-properties draw:fill-color="#00ff00" draw:stroke="none"/></style:style>
  <style:style style:name="grLine" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-color="#0000ff" svg:stroke-width="0.05cm" draw:marker-end="Arrow"/></style:style>
  <style:style style:name="grElbow" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-color="#123456" svg:stroke-width="0.03cm"/></style:style>
  <style:style style:name="grCurve" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-color="#654321" svg:stroke-width="0.03cm"/></style:style>
  <style:style style:name="grRect" style:family="graphic"><style:graphic-properties draw:fill-color="#abcdef"/></style:style>
</office:automatic-styles>
<office:body><office:presentation>
  <draw:page draw:name="page1" draw:style-name="dp1" draw:master-page-name="Default">
    <draw:ellipse draw:style-name="grEllipse" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm"/>
    <draw:custom-shape draw:style-name="grTri" svg:x="6cm" svg:y="1cm" svg:width="4cm" svg:height="3cm">
      <draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="isosceles-triangle" draw:enhanced-path="M 10800 0 L 21600 21600 0 21600 Z N"/>
    </draw:custom-shape>
    <draw:line draw:style-name="grLine" svg:x1="1cm" svg:y1="6cm" svg:x2="6cm" svg:y2="7cm"/>
    <draw:polyline draw:style-name="grElbow" svg:x="8cm" svg:y="6cm" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 100 100" draw:points="5,5 50,5 50,95 95,95"/>
    <draw:path draw:style-name="grCurve" svg:x="13cm" svg:y="6cm" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 100 100" svg:d="M 5 5 C 35 65 65 80 95 50"/>
    <draw:g draw:style-name="grp1">
      <draw:rect draw:style-name="grRect" svg:x="20cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>
      <draw:rect draw:style-name="grRect" svg:x="23cm" svg:y="2cm" svg:width="2cm" svg:height="1cm"/>
    </draw:g>
  </draw:page>
</office:presentation></office:body>
</office:document-content>"##;
    let styles_xml = r##"<?xml version="1.0"?>
<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0">
  <office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles>
  <office:automatic-styles>
    <style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="28cm" fo:page-height="15.75cm"/></style:page-layout>
  </office:automatic-styles>
</office:document-styles>"##;
    let zip_bytes = make_zip(&[
        ("mimetype", b"application/vnd.oasis.opendocument.presentation"),
        ("content.xml", content_xml.as_bytes()),
        ("styles.xml", styles_xml.as_bytes()),
    ]);
    let pres = os_next::storage::OdpImporter::import_odp_bytes(&zip_bytes, "Stem", &media_dir).unwrap();
    let els = &pres.slides[0].elements;
    assert_eq!(els.len(), 6, "{:?}", els.iter().map(|e| e.id()).collect::<Vec<_>>());

    use os_next::core::models::SlideElement;
    let SlideElement::Shape { shape_kind, fill_color, .. } = &els[0] else { panic!("expected ellipse: {:?}", els[0]) };
    assert_eq!(shape_kind, "ellipse");
    assert_eq!(fill_color.to_lowercase(), "#ff0000");

    // Other shapes are drawn from their exact geometry, as paths in their own box.
    let SlideElement::Shape { shape_kind, fill_color, path, .. } = &els[1] else { panic!("expected a custom shape (triangle): {:?}", els[1]) };
    assert_eq!((shape_kind.as_str(), path.as_deref()), ("path", Some("M 50 0 L 100 100 L 0 100 Z")), "a path-less 'isosceles-triangle' is the DrawingML triangle");
    assert_eq!(fill_color.to_lowercase(), "#00ff00");

    let SlideElement::Line { line_kind: _, color, end_arrow, start_arrow, .. } = &els[2] else { panic!("expected a straight line: {:?}", els[2]) };
    assert_eq!(color.to_lowercase(), "#0000ff");
    assert!(*end_arrow, "draw:marker-end means an arrowhead regardless of line_kind");
    assert!(!*start_arrow);

    let SlideElement::Line { path, color, .. } = &els[3] else { panic!("expected a polyline: {:?}", els[3]) };
    assert_eq!(path.as_deref().map(|d| d.matches(" L ").count()), Some(3), "its 4 points, as drawn: {path:?}");
    assert_eq!(color.to_lowercase(), "#123456");

    let SlideElement::Line { line_kind, color, .. } = &els[4] else { panic!("expected a curved path: {:?}", els[4]) };
    assert_eq!(line_kind, "curved");
    assert_eq!(color.to_lowercase(), "#654321");

    let SlideElement::Group { children, .. } = &els[5] else { panic!("expected a group: {:?}", els[5]) };
    assert_eq!(children.len(), 2);
    for child in children {
        let SlideElement::Shape { fill_color, .. } = child else { panic!("expected rects inside the group: {:?}", child) };
        assert_eq!(fill_color.to_lowercase(), "#abcdef");
    }
}

/// `draw:polygon`/`draw:regular-polygon`/`draw:caption`/`draw:a` are all real, spec-defined ODF
/// elements (ISO/IEC 26300, confirmed against the actual OASIS schema, not LibreOffice's own UI
/// conventions -- see docs/IMPORT_EXPORT_NOTES.md), distinct from anything `draw:custom-shape`'s
/// preset-name vocabulary covers. `draw:polygon` in particular was a real silent-drop gap before
/// this test was added: it was simply absent from the page-shape dispatcher's candidate list, so
/// a file using one (rather than the functionally-equivalent `draw:custom-shape`) lost that shape
/// entirely.
#[test]
fn test_odp_import_reconstructs_spec_elements_pptx_gallery_doesnt_produce() {
    let tmp = tempfile::tempdir().unwrap();
    let media_dir = tmp.path().join("media/images");

    let content_xml = r##"<?xml version="1.0"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
  xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
  xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
  xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
  xmlns:xlink="http://www.w3.org/1999/xlink"
  xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0">
<office:automatic-styles>
  <style:style style:name="grPoly" style:family="graphic"><style:graphic-properties draw:fill-color="#223344" draw:stroke="none"/></style:style>
  <style:style style:name="grHex" style:family="graphic"><style:graphic-properties draw:fill-color="#556677" draw:stroke="none"/></style:style>
  <style:style style:name="grStar" style:family="graphic"><style:graphic-properties draw:fill-color="#887766" draw:stroke="none"/></style:style>
  <style:style style:name="grCaption" style:family="graphic"><style:graphic-properties draw:fill-color="#aabbcc" draw:stroke="none"/></style:style>
  <style:style style:name="grLinked" style:family="graphic"><style:graphic-properties draw:fill-color="#112233" draw:stroke="none"/></style:style>
</office:automatic-styles>
<office:body><office:presentation>
  <draw:page draw:name="page1" draw:style-name="dp1" draw:master-page-name="Default">
    <draw:polygon draw:style-name="grPoly" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 4000 3000" draw:points="0,0 2000,500 4000,0 2000,3000"/>
    <draw:regular-polygon draw:style-name="grHex" svg:x="6cm" svg:y="1cm" svg:width="4cm" svg:height="3cm" draw:corners="6"/>
    <draw:regular-polygon draw:style-name="grStar" svg:x="11cm" svg:y="1cm" svg:width="4cm" svg:height="3cm" draw:corners="6" draw:concave="true"/>
    <draw:caption draw:style-name="grCaption" svg:x="1cm" svg:y="6cm" svg:width="4cm" svg:height="3cm" draw:caption-point-x="0cm" draw:caption-point-y="0cm"/>
    <draw:a xlink:href="https://example.org/">
      <draw:rect draw:style-name="grLinked" svg:x="6cm" svg:y="6cm" svg:width="4cm" svg:height="3cm"/>
    </draw:a>
  </draw:page>
</office:presentation></office:body>
</office:document-content>"##;
    let styles_xml = r##"<?xml version="1.0"?>
<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0">
  <office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles>
  <office:automatic-styles>
    <style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="28cm" fo:page-height="15.75cm"/></style:page-layout>
  </office:automatic-styles>
</office:document-styles>"##;
    let zip_bytes = make_zip(&[
        ("mimetype", b"application/vnd.oasis.opendocument.presentation"),
        ("content.xml", content_xml.as_bytes()),
        ("styles.xml", styles_xml.as_bytes()),
    ]);
    let pres = os_next::storage::OdpImporter::import_odp_bytes(&zip_bytes, "Stem", &media_dir).unwrap();
    let els = &pres.slides[0].elements;
    assert_eq!(els.len(), 5, "{:?}", els.iter().map(|e| e.id()).collect::<Vec<_>>());

    use os_next::core::models::SlideElement;
    // Each drawn from its own outline: the polygon's points, the regular polygons' corners, the
    // caption's box; the hyperlinked rectangle unwrapped in place.
    let path_of = |el: &SlideElement| match el { SlideElement::Shape { shape_kind, fill_color, path, .. } => (shape_kind.clone(), fill_color.to_lowercase(), path.clone().unwrap_or_default()), other => panic!("{other:?}") };
    let (kind, fill, d) = path_of(&els[0]);
    assert_eq!((kind.as_str(), fill.as_str()), ("path", "#223344"));
    assert!(d.starts_with('M') && d.ends_with('Z'), "the free-form polygon's own outline: {d}");
    assert!((els[0].transform().x - 1.0 / 28.0).abs() < 0.001, "{}", els[0].transform().x);
    let (kind, fill, d) = path_of(&els[1]);
    assert_eq!((kind.as_str(), fill.as_str(), d.matches(" L ").count()), ("path", "#556677", 5), "six corners: {d}");
    let (kind, fill, d) = path_of(&els[2]);
    assert_eq!((kind.as_str(), fill.as_str()), ("path", "#887766"));
    assert!(d.matches(" L ").count() >= 7, "a concave (star) polygon has inner corners too: {d}");
    let (kind, fill, _) = path_of(&els[3]);
    assert_eq!((kind.as_str(), fill.as_str()), ("path", "#aabbcc"));
    let SlideElement::Shape { shape_kind, fill_color, .. } = &els[4] else { panic!("expected the hyperlink-wrapped rect, unwrapped in place: {:?}", els[4]) };
    assert_eq!(shape_kind, "rect");
    assert_eq!(fill_color.to_lowercase(), "#112233");
    assert_eq!(els[4].transform().z_index, 4, "unwrapped content continues the page's own z-order sequence, not a restarted-at-0 local one");
}

#[test]
fn test_odp_import_reconstructs_a_table_with_a_merged_cell_padded_out() {
    let tmp = tempfile::tempdir().unwrap();
    let media_dir = tmp.path().join("media/images");
    let content_xml = r##"<?xml version="1.0"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
  xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
  xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
  xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0">
<office:body><office:presentation>
  <draw:page draw:name="page1">
    <draw:frame svg:x="1cm" svg:y="1cm" svg:width="8cm" svg:height="3cm">
      <table:table>
        <table:table-column/><table:table-column/><table:table-column/>
        <table:table-row>
          <table:table-cell table:number-columns-spanned="2"><text:p>Spans both</text:p></table:table-cell>
          <table:covered-table-cell/>
          <table:table-cell><text:p>After</text:p></table:table-cell>
        </table:table-row>
        <table:table-row>
          <table:table-cell><text:p>A</text:p></table:table-cell>
          <table:table-cell><text:p>B</text:p></table:table-cell>
          <table:table-cell><text:p>C</text:p></table:table-cell>
        </table:table-row>
      </table:table>
    </draw:frame>
  </draw:page>
</office:presentation></office:body>
</office:document-content>"##;
    let zip_bytes = make_zip(&[
        ("mimetype", b"application/vnd.oasis.opendocument.presentation"),
        ("content.xml", content_xml.as_bytes()),
    ]);
    let pres = os_next::storage::OdpImporter::import_odp_bytes(&zip_bytes, "Stem", &media_dir).unwrap();
    // Drawn as its cells: the merged one spans both columns, the covered cell takes no space.
    use os_next::core::models::SlideElement;
    let SlideElement::Group { children, .. } = &pres.slides[0].elements[0] else { panic!("{:?}", pres.slides[0].elements[0]) };
    let text_at = |t: &str| children.iter().find_map(|c| match c { SlideElement::TextBlock { transform, block, .. } if block.runs.iter().any(|r| r.text == t) => Some(transform.clone()), _ => None }).unwrap_or_else(|| panic!("no cell with {t}: {children:?}"));
    let (span, a, b) = (text_at("Spans both"), text_at("A"), text_at("B"));
    assert!(span.w > a.w + b.w * 0.5, "the merged cell is about as wide as both: {span:?} {a:?} {b:?}");
    assert!(a.y > span.y && (a.y - b.y).abs() < 1e-9 && b.x > a.x);
    // The cell after the covered one sits in the third column, above C.
    let (after, c) = (text_at("After"), text_at("C"));
    assert!((after.x - c.x).abs() < 1e-9, "{after:?} {c:?}");
}

#[test]
fn test_odp_import_shrinks_overflowing_shrink_to_fit_text_into_fixed_sizes() {
    let tmp = tempfile::tempdir().unwrap();
    let media_dir = tmp.path().join("media/images");
    let content_xml = |shrink: &str| format!(r##"<?xml version="1.0"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"
  xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"
  xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
  xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0">
<office:automatic-styles>
  <style:style style:name="gr1" style:family="graphic"><style:graphic-properties style:shrink-to-fit="{shrink}"/></style:style>
  <style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="40pt"/></style:style>
</office:automatic-styles>
<office:body><office:presentation>
  <draw:page draw:name="page1">
    <draw:frame draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="1cm">
      <draw:text-box><text:p><text:span text:style-name="T1">textbox</text:span></text:p><text:p><text:span text:style-name="T1"/></text:p><text:p><text:span text:style-name="T1"/></text:p></draw:text-box>
    </draw:frame>
  </draw:page>
</office:presentation></office:body>
</office:document-content>"##);
    use os_next::core::models::SlideElement;
    let size = |shrink: &str| {
        let content = content_xml(shrink);
        let zip_bytes = make_zip(&[("mimetype", b"application/vnd.oasis.opendocument.presentation"), ("content.xml", content.as_bytes())]);
        let pres = os_next::storage::OdpImporter::import_odp_bytes(&zip_bytes, "Stem", &media_dir).unwrap();
        let SlideElement::TextBlock { block, .. } = &pres.slides[0].elements[0] else { panic!("{:?}", pres.slides[0].elements[0]) };
        assert!(!block.autofit, "imported text never takes the lyrics autofit");
        block.runs.iter().find(|r| r.text == "textbox").unwrap().font_size_pt
    };
    let (full, shrunk) = (size("false"), size("true"));
    // Three 40pt lines in a 1cm box: LibreOffice shrinks them to about a fifth.
    assert!(shrunk < full * 0.3 && shrunk > full * 0.1, "{full} -> {shrunk}");
}

#[test]
fn test_odp_export_round_trips_through_this_apps_own_importer() {
    let tmp = tempfile::tempdir().unwrap();
    let png = [0x89u8, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4, 5, 6, 7, 8];
    let pres = sample_presentation_for_export(tmp.path(), &png);

    let bytes = os_next::storage::OdpExporter::export_presentation(&pres, tmp.path()).unwrap();
    assert!(bytes.len() > 100);

    // It's a real zip whose first entry is the stored, uncompressed mimetype -- the ODF-specific
    // convention a generic sniffer uses, checked directly rather than trusting the writer's intent.
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).unwrap();
    assert_eq!(archive.by_index(0).unwrap().name().unwrap(), "mimetype");
    assert_eq!(archive.by_index(0).unwrap().compression(), zip::CompressionMethod::Stored);
    let mut mt = String::new();
    std::io::Read::read_to_string(&mut archive.by_name("mimetype").unwrap(), &mut mt).unwrap();
    assert_eq!(mt, "application/vnd.oasis.opendocument.presentation");
    drop(archive);

    let reimport_media = tmp.path().join("reimport");
    let reimported = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "stem", &reimport_media).expect("this app's own export must import cleanly");
    assert_eq!(reimported.title, "Export <Test> & \"Quotes\"", "XML special characters in the title round-trip");
    assert_eq!(reimported.slides.len(), 2);

    let s1 = &reimported.slides[0];
    assert_eq!(s1.background.as_deref(), Some("#123456"));
    // The missing-file image was skipped; the real text block and the real image survive, in order.
    assert_eq!(s1.elements.len(), 2);
    let os_next::core::models::SlideElement::TextBlock { block, transform, .. } = &s1.elements[0] else { panic!() };
    assert_eq!(transform.z_index, 0);
    assert_eq!(block.runs.len(), 4, "{:?}", block.runs);
    assert_eq!(block.runs[0].text, "Plain ");
    assert!(!block.runs[0].bold);
    assert_eq!(block.runs[1].text, "Bold Red");
    assert!(block.runs[1].bold && block.runs[1].italic && block.runs[1].underline && block.runs[1].strike);
    assert_eq!(block.runs[1].color.to_lowercase(), "#ff00aa");
    assert_eq!(block.runs[1].font_family, "Georgia");
    assert!((block.runs[1].font_size_pt - 40.0).abs() < 0.01);
    assert_eq!(block.runs[2].text, "\n");
    assert_eq!(block.runs[3].text, "Second line");
    assert_eq!(block.paragraph_style.align, "right");
    assert!((transform.x - 0.1).abs() < 0.001 && (transform.w - 0.5).abs() < 0.001);

    let os_next::core::models::SlideElement::Image { file_path, transform: img_t, .. } = &s1.elements[1] else { panic!("expected the image") };
    assert_eq!(img_t.z_index, 1);
    assert!((img_t.x - 0.2).abs() < 0.001);
    let saved = reimport_media.join(file_path.trim_start_matches("/media/images/"));
    assert_eq!(std::fs::read(&saved).unwrap(), png);

    let s2 = &reimported.slides[1];
    assert_eq!(s2.elements.len(), 7, "{:?}", s2.elements.iter().map(|e| e.id()).collect::<Vec<_>>());
    let os_next::core::models::SlideElement::TextBlock { block, .. } = &s2.elements[0] else { panic!() };
    assert_eq!(block.runs[0].text, "Second slide");

    let os_next::core::models::SlideElement::Shape { shape_kind, fill_color, stroke_color, stroke_width, .. } = &s2.elements[1] else { panic!("expected the rect shape: {:?}", s2.elements[1]) };
    assert_eq!(shape_kind, "rect");
    assert_eq!(fill_color.to_lowercase(), "#aabbcc");
    assert_eq!(stroke_color.as_deref().map(str::to_lowercase).as_deref(), Some("#112233"));
    assert!((stroke_width - 4.0).abs() < 0.5, "relative stroke width must survive the cm round trip within rounding: {stroke_width}");

    let os_next::core::models::SlideElement::Shape { shape_kind, fill_color, .. } = &s2.elements[2] else { panic!("expected the triangle: {:?}", s2.elements[2]) };
    assert_eq!(shape_kind, "triangle", "this app's own shape_kind strings pass through draw:type unchanged");
    assert_eq!(fill_color.to_lowercase(), "#00ff00");

    let os_next::core::models::SlideElement::Line { color, end_arrow, start_arrow, .. } = &s2.elements[3] else { panic!("expected the arrow line: {:?}", s2.elements[3]) };
    assert_eq!(color.to_lowercase(), "#ff8800");
    assert!(*end_arrow && !*start_arrow);

    let os_next::core::models::SlideElement::Line { line_kind, color, .. } = &s2.elements[4] else { panic!("expected the elbow line: {:?}", s2.elements[4]) };
    assert_eq!(line_kind, "elbow");
    assert_eq!(color.to_lowercase(), "#00aaff");

    let os_next::core::models::SlideElement::Table { rows, cols, cells, .. } = &s2.elements[5] else { panic!("expected the table: {:?}", s2.elements[5]) };
    assert_eq!(*rows, 2);
    assert_eq!(*cols, 2);
    assert_eq!(cells[0], vec!["R0C0".to_string(), "R0C1".to_string()]);
    assert_eq!(cells[1], vec!["R1C0".to_string(), "R1C1".to_string()]);

    let os_next::core::models::SlideElement::Group { children, .. } = &s2.elements[6] else { panic!("expected the group: {:?}", s2.elements[6]) };
    assert_eq!(children.len(), 2);
    let os_next::core::models::SlideElement::Shape { fill_color: c0, .. } = &children[0] else { panic!() };
    let os_next::core::models::SlideElement::Shape { fill_color: c1, .. } = &children[1] else { panic!() };
    assert_eq!([c0.to_lowercase(), c1.to_lowercase()], ["#ff00ff", "#ffff00"]);
}

#[test]
fn test_odp_export_is_a_real_file_real_libreoffice_accepts() {
    if std::process::Command::new("soffice").arg("--version").output().is_err() {
        eprintln!("skipping: no `soffice` on PATH");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let png = [0x89u8, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
    let pres = sample_presentation_for_export(tmp.path(), &png);
    let bytes = os_next::storage::OdpExporter::export_presentation(&pres, tmp.path()).unwrap();
    let odp_path = tmp.path().join("export_test.odp");
    std::fs::write(&odp_path, &bytes).unwrap();

    let profile = tmp.path().join("lo_profile");
    std::fs::create_dir_all(&profile).unwrap();
    let out = std::process::Command::new("soffice")
        .arg("--headless")
        .arg("--invisible")
        .arg("--norestore")
        .arg(format!("-env:UserInstallation=file://{}", profile.display()))
        .arg("--convert-to").arg("pdf")
        .arg("--outdir").arg(tmp.path())
        .arg(&odp_path)
        .output()
        .expect("soffice must run");
    assert!(out.status.success(), "soffice failed: {}", String::from_utf8_lossy(&out.stderr));
    let pdf = tmp.path().join("export_test.pdf");
    assert!(pdf.is_file(), "no PDF produced: {}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let pdf_bytes = std::fs::read(&pdf).unwrap();
    assert!(pdf_bytes.starts_with(b"%PDF"), "not a real PDF");
    assert!(pdf_bytes.len() > 1000, "suspiciously small PDF ({} bytes): real LibreOffice couldn't have rendered real content", pdf_bytes.len());
}

#[tokio::test]
async fn test_export_odp_route_is_console_only_and_downloads_a_real_file() {
    let tmp = tempfile::tempdir().unwrap();
    let db = open_db(tmp.path().join("export.db").to_str().unwrap()).unwrap();
    let media_dir = tmp.path().join("media");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app_state = os_next::api::ws::AppState {
        media_dir: media_dir.clone(), host_session_token: "export_host".to_string(), server_port: addr.port(),
        ..base_app_state(db.clone())
    };
    serve(listener, app_state);
    let base = format!("http://{addr}");
    let c = reqwest::Client::new();
    let h = "export_host";

    let pres = os_next::core::models::Presentation {
        id: "pres_export_route_test".to_string(),
        title: "Route Test".to_string(),
        author: String::new(),
        theme_name: None,
        slides: vec![os_next::core::models::Slide {
            label: Some("Slide 1".to_string()),
            elements: vec![os_next::core::models::SlideElement::TextBlock {
                id: "el_1".to_string(),
                transform: os_next::core::models::ElementTransform::default(),
                block: os_next::core::models::TextBlock {
                    runs: vec![os_next::core::models::TextRun { text: "Hi".to_string(), ..Default::default() }],
                    paragraph_style: Default::default(), effects: Default::default(), autofit: false,
                },
            }],
            slide_document_version: 1,
            ..Default::default()
        }],
    };
    db.insert_presentation(&pres).unwrap();

    // Console-only, whatever the id.
    assert_eq!(c.get(format!("{base}/api/export/odp/{}", pres.id)).send().await.unwrap().status(), reqwest::StatusCode::UNAUTHORIZED);
    assert_eq!(c.get(format!("{base}/api/export/odp/nope")).header("x-host-token", h).send().await.unwrap().status(), reqwest::StatusCode::NOT_FOUND);

    let r = c.get(format!("{base}/api/export/odp/{}", pres.id)).header("x-host-token", h).send().await.unwrap();
    assert_eq!(r.status(), reqwest::StatusCode::OK);
    assert_eq!(r.headers().get("content-type").unwrap(), "application/vnd.oasis.opendocument.presentation");
    assert!(r.headers().get("content-disposition").unwrap().to_str().unwrap().contains("Route Test.odp"));
    let bytes = r.bytes().await.unwrap();
    assert!(bytes.len() > 100);

    // It's genuinely importable -- the route isn't just handing back some placeholder.
    let reimported = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "x", &media_dir.join("images")).unwrap();
    assert_eq!(reimported.title, "Route Test");
    let os_next::core::models::SlideElement::TextBlock { block, .. } = &reimported.slides[0].elements[0] else { panic!() };
    assert_eq!(block.runs[0].text, "Hi");
}

#[test]
fn test_odp_export_omits_this_apps_own_placeholder_color_and_font_so_other_tools_dont_render_it_invisible() {
    use os_next::core::models::*;
    let tmp = tempfile::tempdir().unwrap();
    let never_styled = SlideElement::TextBlock {
        id: "el_1".to_string(),
        transform: ElementTransform { z_index: 0, ..ElementTransform::default() },
        block: TextBlock { runs: vec![TextRun { text: "plain".to_string(), ..Default::default() }], paragraph_style: TextParagraphStyle::default(), effects: ElementEffects::default(), autofit: false },
    };
    let explicitly_white = SlideElement::TextBlock {
        id: "el_2".to_string(),
        transform: ElementTransform { z_index: 1, ..ElementTransform::default() },
        block: TextBlock {
            runs: vec![TextRun { text: "x".to_string(), color: "#ffffff".to_string(), font_family: "Comic Sans MS".to_string(), ..Default::default() }],
            paragraph_style: TextParagraphStyle::default(), effects: ElementEffects::default(), autofit: false,
        },
    };
    let pres = Presentation {
        id: "p".to_string(), title: "t".to_string(), author: String::new(), theme_name: None,
        slides: vec![Slide { elements: vec![never_styled, explicitly_white], slide_document_version: 1, ..Default::default() }],
    };
    let bytes = os_next::storage::OdpExporter::export_presentation(&pres, tmp.path()).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).unwrap();
    let mut content = String::new();
    std::io::Read::read_to_string(&mut archive.by_name("content.xml").unwrap(), &mut content).unwrap();

    // A run never styled beyond this struct's own defaults doesn't force this app's placeholder
    // color/font into the file at all -- so a real ODF tool's own default (black on white) shows,
    // instead of white-on-white (this exact bug was found by hand: import testdata/odp/fixture.odp
    // through the real app, export it back out, and open the result in real LibreOffice -- "Hello "
    // visibly disappeared).
    let t_styles: Vec<&str> = content.match_indices("style:family=\"text\"").map(|(i, _)| {
        let start = content[..i].rfind("<style:style").unwrap();
        let end = content[i..].find("</style:style>").unwrap() + i + "</style:style>".len();
        &content[start..end]
    }).collect();
    assert_eq!(t_styles.len(), 2, "{t_styles:?}");
    assert!(!t_styles[0].contains("fo:color"), "{}", t_styles[0]);
    assert!(!t_styles[0].contains("style:font-name"), "{}", t_styles[0]);
    // ...but a run that happens to ask for white explicitly, alongside a real/different font,
    // keeps its color -- only the exact (default color, default font) pair together is omitted.
    assert!(t_styles[1].contains("fo:color=\"#ffffff\""), "{}", t_styles[1]);
    assert!(t_styles[1].contains("style:font-name=\"Comic Sans MS\""), "{}", t_styles[1]);

    // Re-importing it still reconstructs this app's own white/default-font look, since the model's
    // own Default is exactly those values -- nothing is lost for a document that stays inside this app.
    let reimported = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "x", &tmp.path().join("images")).unwrap();
    let SlideElement::TextBlock { block, .. } = &reimported.slides[0].elements[0] else { panic!() };
    assert_eq!(block.runs[0].color, TextRun::default().color);
    assert_eq!(block.runs[0].font_family, TextRun::default().font_family);
}

/// A real-world ODP, authored by hand in actual LibreOffice Impress using its "Basic Shapes"/
/// "Symbol Shapes"/"Arrows" gallery (not built via `pyuno` like `testdata/odp/fixture.odp`):
/// `testdata/odp/shape-test.odp` (see that folder's README for where it came from). Its 9 shapes (a callout, a diamond, an
/// MSO-imported blob shape, a trapezoid, a heart, a brace pair, a left-right arrow, a 5-point
/// star, and a "bang"/explosion) all leave fill/stroke *unset on their own style* and inherit
/// from a shared parent style (almost universal real-producer behavior for a shape gallery, not
/// the simpler single-style-no-inheritance case `test_odp_import_reconstructs_shapes_lines_tables_
/// and_groups`'s hand-written XML covers) -- this is what caught `resolve_graphic_style` not
/// walking `style:parent-style-name` before this test was added. It also has a `dr3d:scene`
/// (a real extruded-cube 3D shape, from Impress's "3D Objects" gallery) alongside the 2D shapes,
/// genuinely out of scope (this app's `SlideElement` has no 3D concept at all) and confirmed here
/// to not confuse the page-shape scanner into misparsing anything around it.
#[test]
fn test_odp_import_against_a_real_world_shape_gallery_file() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/odp/shape-test.odp")).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let pres = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "shape-test", &tmp.path().join("media")).expect("a real human-authored file must import");

    let els = &pres.slides[0].elements;
    assert_eq!(els.len(), 9, "all 9 gallery shapes must survive, and the dr3d:scene cube must not be mistaken for one: {:?}", els.iter().map(|e| e.id()).collect::<Vec<_>>());

    use os_next::core::models::SlideElement;
    // Each drawn from the geometry LibreOffice wrote for it (enhanced paths, equations included).
    let expected_kinds = ["callout", "diamond", "mso-spt100", "trapezoid", "heart", "brace-pair", "left-right-arrow", "star", "bang"];
    for (el, expected_kind) in els.iter().zip(expected_kinds) {
        // An outline-only shape is a line; one with shaded parts a group of them.
        let el = match el { SlideElement::Group { children, .. } => &children[0], el => el };
        if expected_kind == "brace-pair" {
            assert!(matches!(el, SlideElement::Line { path: Some(_), .. }), "the brace pair's own explicit draw:fill=\"none\" must stop inheritance, not fall through to the parent's fill: {el:?}");
            continue;
        }
        let SlideElement::Shape { shape_kind, fill_color, path, .. } = el else { panic!("expected a Shape: {el:?}") };
        assert_eq!(shape_kind, "path", "{expected_kind}");
        assert!(path.as_deref().is_some_and(|d| d.starts_with('M')), "{expected_kind}: {path:?}");
        // Every shape here leaves fill unset on its own style and inherits from a shared parent
        // ("standard", #18a303) -- except the brace pair, which really is an explicit outline-only
        // shape (its own style sets draw:fill="none" directly, which must win over the parent's
        // fill rather than being treated as "unset" and inherited through).
        assert_eq!(fill_color.to_lowercase(), "#18a303", "{expected_kind} must inherit the parent style's fill, not come up empty");
    }
}

/// The full round trip for the same real-world file `test_odp_import_against_a_real_world_shape_
/// gallery_file` imports: import it, export this app's own result, and hand *that* to real
/// LibreOffice -- covering something the synthetic `sample_presentation_for_export` data doesn't
/// (every one of its `Shape`s has an explicit literal color; these 9 only have one because
/// `resolve_graphic_style`'s inheritance walk resolved it, and 5 of the 9 are exotic preset types
/// this app doesn't natively render, falling back to `shape_enhanced_path`'s plain-rect glyph).
#[test]
fn test_odp_export_of_a_real_world_shape_gallery_file_is_accepted_by_real_libreoffice() {
    if std::process::Command::new("soffice").arg("--version").output().is_err() {
        eprintln!("skipping: no `soffice` on PATH");
        return;
    }
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/odp/shape-test.odp")).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let pres = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "shape-test", &tmp.path().join("media")).unwrap();
    let out_bytes = os_next::storage::OdpExporter::export_presentation(&pres, &tmp.path().join("media")).unwrap();
    let odp_path = tmp.path().join("roundtrip.odp");
    std::fs::write(&odp_path, &out_bytes).unwrap();

    let profile = tmp.path().join("lo_profile");
    std::fs::create_dir_all(&profile).unwrap();
    let out = std::process::Command::new("soffice")
        .arg("--headless")
        .arg("--invisible")
        .arg("--norestore")
        .arg(format!("-env:UserInstallation=file://{}", profile.display()))
        .arg("--convert-to")
        .arg("png")
        .arg("--outdir")
        .arg(tmp.path())
        .arg(&odp_path)
        .output()
        .expect("soffice must run");
    assert!(out.status.success(), "soffice failed: {}", String::from_utf8_lossy(&out.stderr));
    let png = tmp.path().join("roundtrip.png");
    assert!(png.is_file(), "no PNG produced: {}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::metadata(&png).unwrap().len() > 1000, "suspiciously small PNG: real LibreOffice couldn't have rendered real shapes");
}

/// Every `shape_kind` this app's own editor (`web/src/editor/shape_library.ts`) can draw, placed
/// on one slide, exported, and checked two ways: (1) re-imported by this app's own importer, so a
/// typo in either `shape_enhanced_path` (export) or `map_custom_shape_type` (import) that broke
/// the round trip for any one kind -- most likely to slip in when adding a new one, since they're
/// hand-kept in sync across three files, not generated from one shared list -- shows up as a
/// mismatch here; (2) handed to real LibreOffice, which must still accept the file and render
/// something (confirmed visually when this test was written: every shape distinct and
/// recognizable, see docs/IMPORT_EXPORT_NOTES.md).
#[test]
fn test_every_known_shape_kind_round_trips_and_is_accepted_by_real_libreoffice() {
    use os_next::core::models::*;
    let kinds = [
        "rect", "rounded_rect", "ellipse", "triangle", "diamond", "star", "callout", "trapezoid",
        "left-right-arrow", "parallelogram", "hexagon", "octagon", "cross", "pentagon", "heart",
        "lightning", "left-arrow", "right-arrow", "up-arrow", "down-arrow", "up-down-arrow",
        "quad-arrow", "chevron", "notched-right-arrow", "striped-right-arrow", "triangle-down", "ring",
    ];
    let mut elements = Vec::new();
    for (i, kind) in kinds.iter().enumerate() {
        let col = i % 6;
        let row = i / 6;
        elements.push(SlideElement::Shape {
            id: format!("el_{i}"),
            transform: ElementTransform { x: 0.02 + col as f64 * 0.16, y: 0.03 + row as f64 * 0.2, w: 0.13, h: 0.15, z_index: i as i32, ..Default::default() },
            shape_kind: kind.to_string(),
            fill_color: "#2a7a2a".to_string(),
            stroke_color: None,
            stroke_width: 0.0,
            path: None,
        });
    }
    let pres = Presentation {
        id: "pres_shapes".to_string(),
        title: "Shapes".to_string(),
        author: String::new(),
        theme_name: None,
        slides: vec![Slide { label: Some("Shapes".to_string()), elements, slide_document_version: 1, ..Default::default() }],
    };
    let tmp = tempfile::tempdir().unwrap();
    let bytes = os_next::storage::OdpExporter::export_presentation(&pres, tmp.path()).unwrap();

    let reimported = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "shapes", &tmp.path().join("media")).unwrap();
    assert_eq!(reimported.slides[0].elements.len(), kinds.len(), "{:?}", reimported.slides[0].elements.iter().map(|e| e.id()).collect::<Vec<_>>());
    for (el, expected_kind) in reimported.slides[0].elements.iter().zip(kinds) {
        let SlideElement::Shape { shape_kind, fill_color, .. } = el else { panic!("expected a Shape: {el:?}") };
        assert_eq!(shape_kind, expected_kind, "round trip must reconstruct the exact original shape_kind");
        assert_eq!(fill_color.to_lowercase(), "#2a7a2a");
    }

    if std::process::Command::new("soffice").arg("--version").output().is_err() {
        eprintln!("skipping the real-LibreOffice half: no `soffice` on PATH");
        return;
    }
    let odp_path = tmp.path().join("all_shapes.odp");
    std::fs::write(&odp_path, &bytes).unwrap();
    let profile = tmp.path().join("lo_profile");
    std::fs::create_dir_all(&profile).unwrap();
    let out = std::process::Command::new("soffice")
        .arg("--headless")
        .arg("--invisible")
        .arg("--norestore")
        .arg(format!("-env:UserInstallation=file://{}", profile.display()))
        .arg("--convert-to")
        .arg("png")
        .arg("--outdir")
        .arg(tmp.path())
        .arg(&odp_path)
        .output()
        .expect("soffice must run");
    assert!(out.status.success(), "soffice failed: {}", String::from_utf8_lossy(&out.stderr));
    let png = tmp.path().join("all_shapes.png");
    assert!(png.is_file(), "no PNG produced: {}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::metadata(&png).unwrap().len() > 2000, "suspiciously small PNG: real LibreOffice couldn't have rendered 27 real shapes");
}

/// A `Shape` with `shape_kind: "ring"` must come out as *unfilled* -- the one case where this
/// app's own `fill_color` becomes a stroke, not a fill (see `render_element`'s doc comment on why:
/// real LibreOffice renders two opposite-wound `draw:enhanced-path` subpaths as a solid union, not
/// a hole with a nonzero fill rule, confirmed by actually rendering one). The round-trip-identity
/// test above would not have caught a regression back to a filled ring (fill_color/shape_kind
/// would still match after re-import even if the exported XML made it render solid), so this
/// checks the XML directly instead of only the re-imported model.
#[test]
fn test_ring_shape_exports_as_unfilled_not_a_solid_blob() {
    use os_next::core::models::*;
    let pres = Presentation {
        id: "p".to_string(),
        title: "t".to_string(),
        author: String::new(),
        theme_name: None,
        slides: vec![Slide {
            label: Some("S".to_string()),
            elements: vec![SlideElement::Shape {
                id: "e1".to_string(),
                transform: ElementTransform { x: 0.1, y: 0.1, w: 0.3, h: 0.3, z_index: 0, ..Default::default() },
                shape_kind: "ring".to_string(),
                fill_color: "#cc2222".to_string(),
                stroke_color: None,
                stroke_width: 0.0,
                path: None,
            }],
            slide_document_version: 1,
            ..Default::default()
        }],
    };
    let tmp = tempfile::tempdir().unwrap();
    let bytes = os_next::storage::OdpExporter::export_presentation(&pres, tmp.path()).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).unwrap();
    let mut content = String::new();
    std::io::Read::read_to_string(&mut archive.by_name("content.xml").unwrap(), &mut content).unwrap();
    assert!(content.contains(r#"draw:fill="none""#), "a ring's graphic style must be unfilled: {content}");
    assert!(content.contains(r##"svg:stroke-color="#cc2222""##), "the ring's color must come through as the stroke color: {content}");
    assert!(content.contains(r#"draw:type="ring""#), "draw:type must still identify this as a ring for re-import: {content}");

    // And the re-imported color must come from that stroke, round-tripping the original fill_color.
    let reimported = os_next::storage::OdpImporter::import_odp_bytes(&bytes, "ring", &tmp.path().join("media")).unwrap();
    let SlideElement::Shape { fill_color, .. } = &reimported.slides[0].elements[0] else { panic!() };
    assert_eq!(fill_color.to_lowercase(), "#cc2222");
}

/// A real-world `.pptx` produced by actual LibreOffice Impress (see
/// `testdata/pptx/README.md`), not hand-authored XML -- confirms `Table`/`Group`
/// reconstruction against genuine OOXML, including the two structural facts that
/// file's README calls out (a table's `<p:xfrm>` isn't nested in `<p:spPr>`; a
/// group's `<a:off>`/`<a:ext>` matching its own `<a:chOff>`/`<a:chExt>` in the
/// untouched-group case).
#[test]
fn test_pptx_import_against_a_real_libreoffice_fixture() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/pptx/fixture.pptx")).unwrap();
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("real LibreOffice output must import");

    let els = &pres.slides[0].elements;
    // The empty title/subtitle placeholders draw nothing (no text, no fill, no outline), so they
    // aren't elements; the table and the group are.
    assert_eq!(els.len(), 2, "{:?}", els.iter().map(|e| e.id()).collect::<Vec<_>>());

    use os_next::core::models::SlideElement;
    // The table is a group of its cells: each a text block in its own column and row.
    let SlideElement::Group { children: cells, transform, .. } = &els[0] else { panic!("expected the table: {:?}", els[0]) };
    let cell = |t: &str| cells.iter().find_map(|c| match c { SlideElement::TextBlock { transform, block, .. } if block.runs.iter().any(|r| r.text == t) => Some(transform.clone()), _ => None }).unwrap_or_else(|| panic!("no cell {t}"));
    let (a, b, c) = (cell("R0C0"), cell("R0C1"), cell("R1C0"));
    assert!(b.x > a.x && (b.y - a.y).abs() < 1e-9, "R0C1 right of R0C0");
    assert!(c.y > a.y && (c.x - a.x).abs() < 1e-9, "R1C0 below R0C0");
    cell("R1C1");
    assert!(transform.x > 0.0 && transform.x < 1.0, "{}", transform.x);

    let SlideElement::Group { children, .. } = &els[1] else { panic!("expected the group: {:?}", els[1]) };
    assert_eq!(children.len(), 2, "both rectangles in the group must come through");
    for child in children {
        assert!(matches!(child, SlideElement::Shape { shape_kind, .. } if shape_kind == "rect"));
    }
    // The two children must be at genuinely different positions (the group's own
    // off/ext == chOff/chExt in this fixture, so this is really testing that the
    // GroupRemap identity case didn't collapse both children onto the same spot).
    assert_ne!(children[0].transform().x, children[1].transform().x);
}

/// Hand-authored XML for the shapes/lines/connectors this app's own editor can
/// render, covering exactly the cases `test_pptx_import_against_a_real_libreoffice_
/// fixture` doesn't (that fixture has no connectors, no callouts, no explicit
/// fill/stroke colors, and no nested group) -- attribute names and structure
/// (`a:prstGeom`, `a:solidFill`/`a:srgbClr`, `a:ln`/`a:headEnd`/`a:tailEnd`,
/// `p:cxnSp`) are the same ones confirmed against real LibreOffice output above and
/// in `docs/IMPORT_EXPORT_NOTES.md`, not invented for this test alone.
#[test]
fn test_pptx_import_reconstructs_shapes_lines_connectors_and_nested_groups() {
    use os_next::core::models::SlideElement;

    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree>
    <p:sp>
      <p:spPr><a:xfrm><a:off x="100000" y="100000"/><a:ext cx="500000" cy="400000"/></a:xfrm>
        <a:prstGeom prst="diamond"><a:avLst/></a:prstGeom>
        <a:solidFill><a:srgbClr val="FF00AA"/></a:solidFill>
        <a:ln w="25400"><a:solidFill><a:srgbClr val="112233"/></a:solidFill></a:ln>
      </p:spPr>
    </p:sp>
    <p:sp>
      <p:spPr><a:xfrm><a:off x="700000" y="100000"/><a:ext cx="500000" cy="400000"/></a:xfrm>
        <a:prstGeom prst="wedgeRectCallout"><a:avLst/></a:prstGeom>
        <a:solidFill><a:srgbClr val="00AA55"/></a:solidFill>
      </p:spPr>
    </p:sp>
    <p:sp>
      <p:spPr><a:xfrm><a:off x="100000" y="600000"/><a:ext cx="500000" cy="100000"/></a:xfrm>
        <a:prstGeom prst="line"><a:avLst/></a:prstGeom>
        <a:ln w="38160"><a:solidFill><a:srgbClr val="0000FF"/></a:solidFill>
          <a:headEnd type="none"/><a:tailEnd type="triangle"/>
        </a:ln>
      </p:spPr>
    </p:sp>
    <p:cxnSp>
      <p:spPr><a:xfrm><a:off x="700000" y="600000"/><a:ext cx="500000" cy="300000"/></a:xfrm>
        <a:prstGeom prst="bentConnector3"><a:avLst/></a:prstGeom>
        <a:ln w="12700"><a:solidFill><a:srgbClr val="654321"/></a:solidFill></a:ln>
      </p:spPr>
    </p:cxnSp>
    <p:grpSp>
      <p:grpSpPr><a:xfrm>
        <a:off x="1500000" y="100000"/><a:ext cx="800000" cy="800000"/>
        <a:chOff x="0" y="0"/><a:chExt cx="400000" cy="400000"/>
      </a:xfrm></p:grpSpPr>
      <p:sp>
        <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="200000" cy="200000"/></a:xfrm>
          <a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>
          <a:solidFill><a:srgbClr val="AABBCC"/></a:solidFill>
        </p:spPr>
      </p:sp>
      <p:grpSp>
        <p:grpSpPr><a:xfrm>
          <a:off x="200000" y="200000"/><a:ext cx="200000" cy="200000"/>
          <a:chOff x="200000" y="200000"/><a:chExt cx="200000" cy="200000"/>
        </a:xfrm></p:grpSpPr>
        <p:sp>
          <p:spPr><a:xfrm><a:off x="200000" y="200000"/><a:ext cx="100000" cy="100000"/></a:xfrm>
            <a:prstGeom prst="star5"><a:avLst/></a:prstGeom>
            <a:solidFill><a:srgbClr val="FFEE00"/></a:solidFill>
          </p:spPr>
        </p:sp>
      </p:grpSp>
    </p:grpSp>
  </p:spTree></p:cSld>
</p:sld>"##;

    let bytes = build_single_slide_pptx(slide_xml);
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");
    let els = &pres.slides[0].elements;
    assert_eq!(els.len(), 5, "{:?}", els.iter().map(|e| e.id()).collect::<Vec<_>>());

    // Presets are drawn from their DrawingML definitions, corner to corner of the box.
    let SlideElement::Shape { shape_kind, fill_color, stroke_color, stroke_width, path, .. } = &els[0] else { panic!("expected the diamond: {:?}", els[0]) };
    assert_eq!((shape_kind.as_str(), path.as_deref()), ("path", Some("M 0 50 L 50 0 L 100 50 L 50 100 Z")));
    assert_eq!(fill_color.to_lowercase(), "#ff00aa");
    assert_eq!(stroke_color.as_deref().map(str::to_lowercase).as_deref(), Some("#112233"));
    assert!(*stroke_width > 0.0);

    let SlideElement::Shape { shape_kind, fill_color, path, .. } = &els[1] else { panic!("expected the callout: {:?}", els[1]) };
    assert_eq!(shape_kind, "path");
    // wedgeRectCallout's default tail tip is 20.833% left of and 62.5% below the centre: under the box.
    assert!(path.as_deref().is_some_and(|d| d.contains("L 29.17 112.5")), "{path:?}");
    assert_eq!(fill_color.to_lowercase(), "#00aa55");

    let SlideElement::Line { line_kind, color, start_arrow, end_arrow, .. } = &els[2] else { panic!("expected the plain-sp line: {:?}", els[2]) };
    assert_eq!(line_kind, "straight");
    assert_eq!(color.to_lowercase(), "#0000ff");
    assert!(!*start_arrow, "headEnd type=\"none\" means no start arrow");
    assert!(*end_arrow, "tailEnd type=\"triangle\" means an end arrow");

    let SlideElement::Line { line_kind, color, .. } = &els[3] else { panic!("expected the bent connector: {:?}", els[3]) };
    assert_eq!(line_kind, "elbow", "bentConnectorN maps to this app's elbow line_kind");
    assert_eq!(color.to_lowercase(), "#654321");

    let SlideElement::Group { children, .. } = &els[4] else { panic!("expected the outer group: {:?}", els[4]) };
    assert_eq!(children.len(), 2, "the ellipse and the nested group's own child, both unwrapped to this level");
    let SlideElement::Shape { shape_kind, fill_color, transform: ellipse_t, .. } = &children[0] else { panic!("expected the ellipse: {:?}", children[0]) };
    assert_eq!(shape_kind, "ellipse");
    assert_eq!(fill_color.to_lowercase(), "#aabbcc");
    // Outer group: off=(1500000,100000) ext=(800000,800000) chOff=(0,0) chExt=(400000,400000)
    // -> a uniform 2x scale. Ellipse's own local off/ext=(0,0)/(200000,200000) remap to
    // absolute EMU (1500000,100000)/(400000,400000), normalized against the default
    // 12192000x6858000 EMU slide size (no presentation.xml in this test).
    assert!((ellipse_t.x - 0.123_031_496).abs() < 1e-6, "{}", ellipse_t.x);
    assert!((ellipse_t.y - 0.014_581_511).abs() < 1e-6, "{}", ellipse_t.y);
    assert!((ellipse_t.w - 0.032_808_399).abs() < 1e-6, "{}", ellipse_t.w);
    assert!((ellipse_t.h - 0.058_326_043).abs() < 1e-6, "{}", ellipse_t.h);

    let SlideElement::Group { children: inner_children, .. } = &children[1] else { panic!("expected the nested group: {:?}", children[1]) };
    assert_eq!(inner_children.len(), 1);
    let SlideElement::Shape { shape_kind, fill_color, transform: star_t, .. } = &inner_children[0] else { panic!("expected the star: {:?}", inner_children[0]) };
    assert_eq!(shape_kind, "path");
    assert_eq!(fill_color.to_lowercase(), "#ffee00");
    // This is the number that actually exercises the nested-group fix: the inner
    // group's own off=(200000,200000)/ext=(200000,200000) must FIRST be remapped
    // through the OUTER group's 2x transform (-> absolute off=(1900000,500000),
    // ext=(400000,400000)) before its own chOff/chExt=(200000,200000)/(200000,200000)
    // (read raw, un-remapped) are used to build ITS remap -- giving a second 2x
    // scale on top. The star's local off/ext=(200000,200000)/(100000,100000) then
    // remap to absolute EMU (1900000,500000)/(200000,200000). If the inner group's
    // off/ext were used un-remapped instead (the bug this test exists to catch),
    // the star would land at a visibly different, wrong position.
    assert!((star_t.x - 0.155_839_895).abs() < 1e-6, "{}", star_t.x);
    assert!((star_t.y - 0.072_907_553).abs() < 1e-6, "{}", star_t.y);
    assert!((star_t.w - 0.016_404_199).abs() < 1e-6, "{}", star_t.w);
    assert!((star_t.h - 0.029_163_021).abs() < 1e-6, "{}", star_t.h);
}

/// A small but complete package -- a 4:3 deck with a theme, a master and a layout -- where the
/// slides state almost nothing themselves, the way real PowerPoint decks do. Everything visible
/// must come from the chain: the title's position from the layout, the body's from the master;
/// text colour, font, size, alignment and bullets from the master's text styles and the theme;
/// the background from the master; the master's own decoration painted behind; a theme-styled
/// shape's fill from its `fillRef`. And a 4:3 slide is pillarboxed on the 16:9 canvas.
fn build_inheriting_pptx() -> Vec<u8> {
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;
    let rel = |pairs: &[(&str, &str, &str)]| {
        let rows: String = pairs.iter().map(|(id, ty, target)| format!(r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{ty}" Target="{target}"/>"#)).collect();
        format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rows}</Relationships>"#)
    };
    let parts: Vec<(&str, String)> = vec![
        ("ppt/presentation.xml", format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/><p:sldId id="257" r:id="rId3"/></p:sldIdLst><p:sldSz cx="9144000" cy="6858000"/></p:presentation>"#)),
        ("ppt/_rels/presentation.xml.rels", rel(&[("rId2", "slide", "slides/slide1.xml"), ("rId3", "slide", "slides/slide2.xml")])),
        ("ppt/theme/theme1.xml", format!(r#"<a:theme {NS} name="T"><a:themeElements>
            <a:clrScheme name="T"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:sysClr val="window" lastClr="FFFFFF"/></a:lt1>
              <a:dk2><a:srgbClr val="1F497D"/></a:dk2><a:lt2><a:srgbClr val="EEECE1"/></a:lt2><a:accent1><a:srgbClr val="4F81BD"/></a:accent1><a:accent2><a:srgbClr val="C0504D"/></a:accent2></a:clrScheme>
            <a:fontScheme name="T"><a:majorFont><a:latin typeface="Cambria"/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/></a:minorFont></a:fontScheme>
            </a:themeElements></a:theme>"#)),
        ("ppt/slideMasters/slideMaster1.xml", format!(r#"<p:sldMaster {NS}><p:cSld>
            <p:bg><p:bgPr><a:solidFill><a:schemeClr val="accent2"/></a:solidFill></p:bgPr></p:bg>
            <p:spTree>
              <p:sp><p:nvSpPr><p:cNvPr id="2" name="Title"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="100" cy="100"/></a:xfrm></p:spPr><p:txBody><a:bodyPr anchor="ctr"/><a:p><a:r><a:t>Click to edit</a:t></a:r></a:p></p:txBody></p:sp>
              <p:sp><p:nvSpPr><p:cNvPr id="3" name="Body"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="1600200"/><a:ext cx="8229600" cy="4525963"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:p><a:r><a:t>Click to edit</a:t></a:r></a:p></p:txBody></p:sp>
              <p:sp><p:nvSpPr><p:cNvPr id="4" name="Band"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="6400800"/><a:ext cx="9144000" cy="457200"/></a:xfrm><a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="112233"/></a:solidFill></p:spPr></p:sp>
            </p:spTree></p:cSld>
            <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" hlink="hlink" folHlink="folHlink"/>
            <p:txStyles>
              <p:titleStyle><a:lvl1pPr algn="ctr"><a:defRPr sz="4400"><a:solidFill><a:schemeClr val="tx2"/></a:solidFill><a:latin typeface="+mj-lt"/></a:defRPr></a:lvl1pPr></p:titleStyle>
              <p:bodyStyle><a:lvl1pPr marL="342900" indent="-342900"><a:buFont typeface="Arial"/><a:buChar char="&#8226;"/><a:defRPr sz="3200"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl1pPr>
                <a:lvl2pPr marL="742950"><a:buChar char="&#8211;"/><a:defRPr sz="2800"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill></a:defRPr></a:lvl2pPr></p:bodyStyle>
              <p:otherStyle><a:lvl1pPr><a:defRPr sz="1800"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill></a:defRPr></a:lvl1pPr></p:otherStyle>
            </p:txStyles></p:sldMaster>"#)),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels", rel(&[("rId1", "theme", "../theme/theme1.xml")])),
        ("ppt/slideLayouts/slideLayout1.xml", format!(r#"<p:sldLayout {NS}><p:cSld><p:spTree>
              <p:sp><p:nvSpPr><p:cNvPr id="2" name="Title"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="274638"/><a:ext cx="8229600" cy="1143000"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:p/></p:txBody></p:sp>
              <p:sp><p:nvSpPr><p:cNvPr id="3" name="Content"/><p:cNvSpPr/><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:p/></p:txBody></p:sp>
            </p:spTree></p:cSld></p:sldLayout>"#)),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels", rel(&[("rId1", "slideMaster", "../slideMasters/slideMaster1.xml")])),
        ("ppt/slides/slide1.xml", format!(r#"<p:sld {NS}><p:cSld><p:spTree>
              <p:sp><p:nvSpPr><p:cNvPr id="2" name="Title 1"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:p><a:r><a:rPr lang="en-US"/><a:t>Welcome</a:t></a:r></a:p></p:txBody></p:sp>
              <p:sp><p:nvSpPr><p:cNvPr id="3" name="Content 2"/><p:cNvSpPr/><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr><a:normAutofit fontScale="50000"/></a:bodyPr><a:p><a:r><a:t>Point one</a:t></a:r></a:p><a:p><a:pPr lvl="1"/><a:r><a:t>Sub point</a:t></a:r></a:p></p:txBody></p:sp>
              <p:sp><p:nvSpPr><p:cNvPr id="4" name="Hex"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="100000" y="100000"/><a:ext cx="500000" cy="400000"/></a:xfrm><a:prstGeom prst="hexagon"/></p:spPr>
                <p:style><a:lnRef idx="0"><a:schemeClr val="accent1"/></a:lnRef><a:fillRef idx="1"><a:schemeClr val="accent1"/></a:fillRef><a:effectRef idx="0"><a:schemeClr val="accent1"/></a:effectRef><a:fontRef idx="minor"><a:schemeClr val="lt1"/></a:fontRef></p:style>
                <p:txBody><a:bodyPr/><a:p><a:r><a:t>Line A</a:t></a:r><a:br/><a:r><a:t>Line B</a:t></a:r></a:p></p:txBody></p:sp>
            </p:spTree></p:cSld></p:sld>"#)),
        ("ppt/slides/_rels/slide1.xml.rels", rel(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml")])),
        ("ppt/slides/slide2.xml", format!(r#"<p:sld {NS} showMasterSp="0"><p:cSld>
              <p:bg><p:bgPr><a:gradFill><a:gsLst><a:gs pos="0"><a:schemeClr val="accent1"/></a:gs><a:gs pos="100000"><a:schemeClr val="bg1"><a:lumMod val="50000"/></a:schemeClr></a:gs></a:gsLst><a:lin ang="5400000"/></a:gradFill></p:bgPr></p:bg>
              <p:spTree><p:sp><p:nvSpPr><p:cNvPr id="2" name="Title 1"/><p:cNvSpPr/><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:p><a:r><a:t>Second</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#)),
        ("ppt/slides/_rels/slide2.xml.rels", rel(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml")])),
    ];
    let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    for (name, content) in parts {
        zw.start_file(name, options).unwrap();
        zw.write_all(content.as_bytes()).unwrap();
    }
    zw.finish().unwrap().into_inner()
}

#[test]
fn test_pptx_import_resolves_what_slides_inherit_from_layout_master_and_theme() {
    use os_next::core::models::{SlideBackground, SlideElement, TextBlock};
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&build_inheriting_pptx(), "stem", media_dir.path()).expect("should parse");
    let slide = &pres.slides[0];
    let texts: Vec<(&os_next::core::models::ElementTransform, &TextBlock)> =
        slide.elements.iter().filter_map(|e| match e { SlideElement::TextBlock { transform, block, .. } => Some((transform, block)), _ => None }).collect();
    let text_of = |b: &TextBlock| b.runs.iter().map(|r| r.text.as_str()).collect::<String>();

    // The master's background and its decoration, painted first (behind everything).
    assert_eq!(slide.background.as_deref(), Some("#c0504d"));
    assert!(matches!(&slide.elements[0], SlideElement::Shape { fill_color, .. } if fill_color == "#112233"), "{:?}", slide.elements[0]);

    // 4:3 on a 16:9 canvas: pillarboxed, so the left 1/8 of the canvas is empty.
    let canvas_w = 6858000.0 * 16.0 / 9.0;
    let offset = (canvas_w - 9144000.0) / 2.0;
    assert!(slide.elements.iter().all(|e| e.transform().x >= offset / canvas_w - 1e-9), "nothing in the pillarbox");

    // Title: the layout's position (inside the default insets), the master's title style.
    let (t, title) = texts.iter().find(|(_, b)| text_of(b) == "Welcome").expect("title");
    assert!((t.x - (457200.0 + 91440.0 + offset) / canvas_w).abs() < 1e-9, "x {}", t.x);
    assert!((t.y - (274638.0 + 45720.0) / 6858000.0).abs() < 1e-9, "y {}", t.y);
    let r = &title.runs[0];
    assert_eq!((r.color.as_str(), r.font_family.as_str(), r.font_size_pt), ("#1f497d", "Cambria, Caladea, serif", 66.0));
    assert_eq!(title.paragraph_style.align, "center");
    assert_eq!(title.paragraph_style.vertical_align.as_deref(), Some("middle"), "the master's anchor=ctr");

    // Body: the master's position (the layout leaves it out), bullets per level, fontScale 50%.
    let (b, body) = texts.iter().find(|(_, b)| text_of(b).contains("Point one")).expect("body");
    assert!((b.y - (1600200.0 + 45720.0) / 6858000.0).abs() < 1e-9, "y {}", b.y);
    // Level 2 sits 742950 - 342900 EMU (31.5pt) further in; at the shrunk 14pt an en space is 7pt: 4.5 -> 5.
    assert_eq!(text_of(body), format!("• Point one\n{}– Sub point", "\u{2002}".repeat(5)));
    let size_of = |s: &str| body.runs.iter().find(|r| r.text == s).unwrap().font_size_pt;
    assert_eq!((size_of("Point one"), size_of("Sub point")), (24.0, 21.0));
    assert_eq!(body.runs.iter().find(|r| r.text == "Point one").unwrap().color, "#000000");
    assert_eq!(body.paragraph_style.align, "left");
    assert_eq!(body.paragraph_style.vertical_align.as_deref(), Some("top"));

    // A theme-styled shape: filled from its fillRef, its text white from its fontRef, the line break kept.
    assert!(slide.elements.iter().any(|e| matches!(e, SlideElement::Shape { shape_kind, fill_color, stroke_color, path: Some(d), .. } if shape_kind == "path" && d.starts_with("M 0 50 L ") && fill_color == "#4f81bd" && stroke_color.is_none())));
    let (_, hex_text) = texts.iter().find(|(_, b)| text_of(b).contains("Line A")).expect("shape text");
    assert_eq!(text_of(hex_text), "Line A\nLine B");
    assert_eq!(hex_text.runs[0].color, "#ffffff");

    // Slide 2 hides the master's shapes and has its own gradient (90deg in OOXML is top to bottom).
    let slide2 = &pres.slides[1];
    assert!(!slide2.elements.iter().any(|e| matches!(e, SlideElement::Shape { .. })), "showMasterSp=0");
    match &slide2.background_v2 {
        Some(SlideBackground::Gradient { kind, stops, angle_deg }) => {
            assert_eq!(kind, "linear");
            assert_eq!(*angle_deg, Some(180.0));
            assert_eq!((stops[0].color.as_str(), stops[1].color.as_str()), ("#4f81bd", "#808080"));
        }
        other => panic!("expected a gradient, got {other:?}"),
    }
    assert_eq!(slide2.background.as_deref(), Some("linear-gradient(180deg, #4f81bd 0%, #808080 100%)"));
}

/// Freeforms and connectors draw their actual course: a closed freeform is a path `Shape`, an
/// open one (a hand-drawn arrow) a path `Line` with its arrowheads, and a connector runs corner to
/// corner of its box the way its flips say -- not a horizontal line across the middle.
#[test]
fn test_pptx_import_draws_freeforms_and_connectors_along_their_paths() {
    use os_next::core::models::SlideElement;
    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree>
    <p:sp><p:nvSpPr><p:cNvPr id="2" name="Blob"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
      <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1000000" cy="1000000"/></a:xfrm>
        <a:custGeom><a:pathLst><a:path w="200" h="100"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="200" y="0"/></a:lnTo><a:lnTo><a:pt x="100" y="100"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>
        <a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></p:spPr></p:sp>
    <p:sp><p:nvSpPr><p:cNvPr id="3" name="Hand arrow"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
      <p:spPr><a:xfrm flipH="1"><a:off x="0" y="0"/><a:ext cx="1000000" cy="500000"/></a:xfrm>
        <a:custGeom><a:pathLst><a:path w="100" h="100" fill="none"><a:moveTo><a:pt x="0" y="100"/></a:moveTo><a:cubicBezTo><a:pt x="0" y="0"/><a:pt x="100" y="0"/><a:pt x="100" y="100"/></a:cubicBezTo></a:path></a:pathLst></a:custGeom>
        <a:noFill/><a:ln w="25400"><a:solidFill><a:srgbClr val="0000FF"/></a:solidFill><a:tailEnd type="triangle"/></a:ln></p:spPr></p:sp>
    <p:cxnSp><p:nvCxnSpPr><p:cNvPr id="4" name="Up-right arrow"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr>
      <p:spPr><a:xfrm flipV="1"><a:off x="0" y="0"/><a:ext cx="1000000" cy="1000000"/></a:xfrm><a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom>
        <a:ln w="12700"><a:solidFill><a:srgbClr val="000000"/></a:solidFill><a:headEnd type="arrow"/></a:ln></p:spPr></p:cxnSp>
    <p:cxnSp><p:nvCxnSpPr><p:cNvPr id="5" name="Elbow"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr>
      <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1000000" cy="1000000"/></a:xfrm><a:prstGeom prst="bentConnector3"><a:avLst><a:gd name="adj1" fmla="val 25000"/></a:avLst></a:prstGeom>
        <a:ln><a:solidFill><a:srgbClr val="000000"/></a:solidFill></a:ln></p:spPr></p:cxnSp>
  </p:spTree></p:cSld>
</p:sld>"##;
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&build_single_slide_pptx(slide_xml), "stem", media_dir.path()).expect("should parse");
    let els = &pres.slides[0].elements;
    assert!(matches!(&els[0], SlideElement::Shape { shape_kind, fill_color, path: Some(d), .. }
        if shape_kind == "path" && fill_color == "#ff0000" && d == "M 0 0 L 100 0 L 50 100 Z"), "{:?}", els[0]);
    // Mirrored by flipH; the open path is a line that keeps its arrowhead; 2pt is 2/540 of a 7.5in canvas.
    assert!(matches!(&els[1], SlideElement::Line { color, end_arrow: true, start_arrow: false, path: Some(d), stroke_width, .. }
        if color == "#0000ff" && d == "M 100 100 C 100 0 0 0 0 100" && (*stroke_width - 4.0).abs() < 0.01), "{:?}", els[1]);
    // flipV: from the bottom-left corner up to the top-right, arrowhead at its start.
    assert!(matches!(&els[2], SlideElement::Line { start_arrow: true, path: Some(d), .. } if d == "M 0 100 L 100 0"), "{:?}", els[2]);
    // The elbow turns where adj1 says (25% across).
    assert!(matches!(&els[3], SlideElement::Line { line_kind, path: Some(d), .. } if line_kind == "elbow" && d == "M 0 0 L 25 0 25 100 100 100"), "{:?}", els[3]);
}

/// The deck's title from docProps when it's a real one; the file name when it's a tool default.
#[test]
fn test_pptx_import_ignores_generic_deck_titles() {
    let with_title = |title: &str| {
        use std::io::{Cursor, Write};
        let mut zw = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let o = zip::write::FileOptions::<()>::default();
        zw.start_file("docProps/core.xml", o).unwrap();
        zw.write_all(format!(r#"<cp:coreProperties xmlns:cp="x" xmlns:dc="y"><dc:title>{title}</dc:title></cp:coreProperties>"#).as_bytes()).unwrap();
        zw.start_file("ppt/slides/slide1.xml", o).unwrap();
        zw.write_all(br#"<p:sld><p:cSld><p:spTree/></p:cSld></p:sld>"#).unwrap();
        let bytes = zw.finish().unwrap().into_inner();
        PptxImporter::import_pptx_bytes(&bytes, "Sunday Announcements", tempfile::tempdir().unwrap().path()).unwrap().title
    };
    assert_eq!(with_title("Easter Service"), "Easter Service");
    for generic in ["PowerPoint Presentation", "Slide 1", "Folie 1"] {
        assert_eq!(with_title(generic), "Sunday Announcements", "{generic}");
    }
}

/// A `<p:sp>` with `prst="line"` that *also* carries real text -- legal OOXML
/// (nothing stops a line-preset autoshape from having a `<p:txBody>`), and real
/// text must always win over the line/shape distinction, the same priority this
/// importer already used for text vs. non-text shapes before `Line` existed at
/// all. A version of this importer once checked `prst=="line"` unconditionally
/// before ever looking at the shape's text, silently dropping it for exactly this
/// case -- this test exists to keep that from coming back.
#[test]
fn test_pptx_import_prefers_real_text_over_line_preset_geometry() {
    use os_next::core::models::SlideElement;
    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree>
    <p:sp>
      <p:spPr><a:xfrm><a:off x="100000" y="100000"/><a:ext cx="500000" cy="100000"/></a:xfrm>
        <a:prstGeom prst="line"><a:avLst/></a:prstGeom>
      </p:spPr>
      <p:txBody><a:p><a:r><a:t>Caption on a line shape</a:t></a:r></a:p></p:txBody>
    </p:sp>
  </p:spTree></p:cSld>
</p:sld>"##;
    let bytes = build_single_slide_pptx(slide_xml);
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");
    let SlideElement::TextBlock { block, .. } = &pres.slides[0].elements[0] else { panic!("expected a TextBlock, text must not be dropped: {:?}", pres.slides[0].elements[0]) };
    assert_eq!(block.runs[0].text, "Caption on a line shape");
}

/// A table with a horizontally-merged cell (`gridSpan`/`hMerge`, OOXML's equivalent
/// of ODF's `table:number-columns-spanned`/`table:covered-table-cell`) -- the
/// covered continuation cell must not be counted as a real cell, and every real
/// cell must land in its actual column, not just get appended and the row padded
/// at the end. Two rows on purpose: a merge at the row's *trailing* edge (where
/// appending-and-padding would accidentally look correct) and one *not* at the
/// trailing edge (where it wouldn't -- a real cell after the merge would otherwise
/// shift into the wrong column entirely instead of landing after the covered
/// slot). Both must place every cell by its own real column position.
#[test]
fn test_pptx_import_table_with_merged_cells_placed_by_real_column_not_appended() {
    use os_next::core::models::SlideElement;
    let slide_xml = r##"<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree>
    <p:graphicFrame>
      <p:xfrm><a:off x="100000" y="100000"/><a:ext cx="3000000" cy="1000000"/></p:xfrm>
      <a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table">
        <a:tbl>
          <a:tblGrid><a:gridCol w="1000000"/><a:gridCol w="1000000"/><a:gridCol w="1000000"/></a:tblGrid>
          <a:tr h="500000">
            <a:tc gridSpan="2"><a:txBody><a:p><a:r><a:t>AB</a:t></a:r></a:p></a:txBody></a:tc>
            <a:tc hMerge="1"><a:txBody><a:p/></a:txBody></a:tc>
            <a:tc><a:txBody><a:p><a:r><a:t>C</a:t></a:r></a:p></a:txBody></a:tc>
          </a:tr>
          <a:tr h="500000">
            <a:tc><a:txBody><a:p><a:r><a:t>A</a:t></a:r></a:p></a:txBody></a:tc>
            <a:tc gridSpan="2"><a:txBody><a:p><a:r><a:t>BC</a:t></a:r></a:p></a:txBody></a:tc>
            <a:tc hMerge="1"><a:txBody><a:p/></a:txBody></a:tc>
          </a:tr>
        </a:tbl>
      </a:graphicData></a:graphic>
    </p:graphicFrame>
  </p:spTree></p:cSld>
</p:sld>"##;
    let bytes = build_single_slide_pptx(slide_xml);
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");
    // Cells are placed by their own column; a span is as wide as the columns it covers.
    let SlideElement::Group { children, .. } = &pres.slides[0].elements[0] else { panic!("expected the table group") };
    let cell = |t: &str| children.iter().find_map(|c| match c { SlideElement::TextBlock { transform, block, .. } if block.runs.iter().any(|r| r.text == t) => Some(transform.clone()), _ => None }).unwrap_or_else(|| panic!("no cell {t}"));
    let col = 1_000_000.0 / 12_192_000.0;
    // The table sits 100000 EMU in; text sits inside the cells' default 0.1in margins.
    let inset = (100_000.0 + 91_440.0) / 12_192_000.0;
    for (text, x, w_cols) in [("AB", 0.0, 2.0), ("C", 2.0, 1.0), ("A", 0.0, 1.0), ("BC", 1.0, 2.0)] {
        let t = cell(text);
        assert!((t.x - (x * col + inset)).abs() < 1e-6, "{text}: x {}", t.x);
        assert!((t.w - (w_cols * col - 2.0 * 91_440.0 / 12_192_000.0)).abs() < 1e-6, "{text}: w {}", t.w);
    }
    assert_eq!(children.iter().filter(|c| matches!(c, SlideElement::TextBlock { .. })).count(), 4, "covered cells are not cells");
}

#[test]
fn test_ewsx_export_reimports_through_easyworships_own_files_not_just_our_manifest() {
    use std::io::{Read, Write};
    // An exported .ewsx carries our manifest.json (lossless) *and* EasyWorship's main.db and Schedule.xml.
    // The loader takes the manifest first, so the plain round-trip test never touches the EasyWorship-native
    // paths: strip it (and then main.db) and the import must still recover the content from EW's own files.
    let schedule = Schedule {
        id: "s".into(),
        title: "Sunday".into(),
        items: vec![
            ScheduleItem {
                item_type: "song".into(),
                author_or_ref: "John Newton".into(),
                slides: vec![
                    Slide { text: "Amazing grace how sweet the sound".into(), tag: Some("V1".into()), label: Some("Verse 1".into()), ..Default::default() },
                    Slide { text: "Twas grace that taught my heart".into(), tag: Some("V2".into()), label: Some("Verse 2".into()), ..Default::default() },
                ],
                ..item("song1", "Amazing Grace")
            },
            simple_item("ann", "Announcements", &["Welcome", "Coffee after"]),
        ],
        selected_item_index: None,
        is_modified: false,
        schedule_version: 0,
    };
    let bytes = EwsxManager::save_schedule_to_ewsx_bytes(&schedule).unwrap();
    let names = |b: &[u8]| { let z = zip::ZipArchive::new(std::io::Cursor::new(b)).unwrap(); z.file_names().filter_map(|r| r.ok()).map(String::from).collect::<Vec<_>>() };
    assert!(names(&bytes).iter().any(|n| n == "main.db"), "an .ewsx must carry EasyWorship's main.db: {:?}", names(&bytes));

    let without = |b: &[u8], drop: &[&str]| -> Vec<u8> {
        let mut src = zip::ZipArchive::new(std::io::Cursor::new(b)).unwrap();
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for i in 0..src.len() {
            let mut f = src.by_index(i).unwrap();
            if f.name().is_ok_and(|n| drop.contains(&n.as_ref())) { continue; }
            let mut data = Vec::new();
            f.read_to_end(&mut data).unwrap();
            out.start_file(f.name().unwrap().to_string(), zip::write::FileOptions::<()>::default()).unwrap();
            out.write_all(&data).unwrap();
        }
        out.finish().unwrap().into_inner()
    };
    let texts = |s: &Schedule, title: &str| s.items.iter().find(|i| i.title == title).map(|i| i.slides.iter().map(|sl| sl.text.trim().to_string()).collect::<Vec<_>>());

    // EasyWorship's database alone.
    let from_db = EwsxManager::load_schedule_from_bytes(&without(&bytes, &["manifest.json", "schedule.json"]), "Sunday").expect("main.db import");
    assert_eq!(texts(&from_db, "Amazing Grace"), Some(vec!["Amazing grace how sweet the sound".to_string(), "Twas grace that taught my heart".to_string()]));
    assert_eq!(texts(&from_db, "Announcements").map(|t| t.len()), Some(2));

    // Its Schedule.xml alone (what older EasyWorship versions read).
    let only_xml = without(&bytes, &["manifest.json", "schedule.json", "main.db"]);
    assert_eq!(names(&only_xml), vec!["Schedule.xml".to_string()]);
    let from_xml = EwsxManager::load_schedule_from_bytes(&only_xml, "Sunday").expect("Schedule.xml import");
    assert!(from_xml.items.iter().any(|i| i.title == "Amazing Grace"), "items: {:?}", from_xml.items.iter().map(|i| &i.title).collect::<Vec<_>>());
}

#[test]
fn test_ews_import_of_a_real_easyworship_5_schedule() {
    // testdata/ews/test1.ews: a genuine EasyWorship 5 schedule (testdata/ews/README.md). Until this test,
    // .ews import only looked for uncompressed RTF, found none in a real file, and imported every one as
    // a single placeholder slide named after the file.
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/ews/test1.ews")).unwrap();
    let schedule = EwsxManager::load_schedule_from_bytes(&bytes, "test1").expect("a real .ews must import");
    assert_eq!(schedule.items.len(), 1);
    let song = &schedule.items[0];
    assert_eq!(song.title, "Vi pløjed og vi så'de", "Latin-1 title from the song record");
    assert_eq!(song.author_or_ref, "Matthias Claudius");
    assert_eq!(song.item_type, "song");

    // Four sections, the chorus stored once and sung after every verse.
    let tags: Vec<&str> = song.slides.iter().map(|s| s.tag.as_deref().unwrap()).collect();
    assert_eq!(tags, ["V1", "C1", "V2", "V3"]);
    let order: Vec<&str> = song.arrangement.iter().map(|a| a.section_id.as_str()).collect();
    assert_eq!(order, ["V1", "C1", "V2", "C1", "V3", "C1"]);
    assert_eq!(song.slides[0].text.lines().next(), Some("Vi pløjed og vi så'de"), "lyrics, not the section name, start each slide");
    assert_eq!(song.slides[1].text.lines().next(), Some("Alle gode gaver"));
    assert_eq!(song.slides[0].text.lines().count(), 8);
    // "Den Danske" is the record's song number field (offset 1410), which EasyWorship uses as the CCLI
    // number; the copyright field (358) is empty in this file.
    let ccli = song.slides[0].ccli_metadata.as_ref().expect("the song number rides along for CCLI reporting");
    assert_eq!(ccli.ccli_number.as_deref(), Some("Den Danske"));
    assert_eq!(ccli.copyright, None);
}

/// Real decks from the web (Apache POI's test corpus, kept in `$OS_TEST_DOCS/poi-pptx/`, see
/// docs/workflow.md) -- the files that showed the importer reading only what a slide states
/// outright: most of their text came through white on white, positioned and sized wrongly. Checked
/// against OnlyOffice's rendering of the same files. Skips the files that aren't on this machine.
#[test]
fn test_pptx_import_of_real_world_decks() {
    use os_next::core::models::SlideElement;
    let decks: [(&str, usize); 7] = [
        ("aascu.org_hbcu_leadershipsummit_cooper_.pptx", 16),
        ("aascu.org_workarea_downloadasset.aspx_id=5864.pptx", 34),
        ("ae.ac.uaeu.faculty_nafaachbili_GeomLec1.pptx", 14),
        ("at.ecodesign.www_downloads_Vertiefungsvortrag_elektronik.pptx", 34),
        ("au.asn.aes.www_conferences_2011_presentations_Fri_20Room4Level4_20930_20Maloney.pptx", 28),
        ("ca.ubc.cs.people_~emhill_presentations_HowWeRefactor.pptx", 28),
        ("ececapstonespring2012.pptx", 24),
    ];
    fn runs(els: &[SlideElement], out: &mut Vec<(String, String)>) {
        for e in els {
            match e {
                SlideElement::TextBlock { block, .. } => out.extend(block.runs.iter().filter(|r| !r.text.trim().is_empty()).map(|r| (r.text.clone(), r.color.clone()))),
                SlideElement::Group { children, .. } => runs(children, out),
                _ => {}
            }
        }
    }
    /// Text straight on the slide's background: not over a filled shape or a picture.
    fn bare_runs(els: &[SlideElement]) -> Vec<(String, String)> {
        let mut covers = Vec::new();
        fn collect<'a>(els: &'a [SlideElement], covers: &mut Vec<&'a os_next::core::models::ElementTransform>, texts: &mut Vec<&'a SlideElement>) {
            for e in els {
                match e {
                    SlideElement::Shape { fill_color, transform, .. } if fill_color != "none" => covers.push(transform),
                    SlideElement::Image { transform, .. } | SlideElement::Table { transform, .. } => covers.push(transform),
                    SlideElement::TextBlock { .. } => texts.push(e),
                    SlideElement::Group { children, .. } => collect(children, covers, texts),
                    _ => {}
                }
            }
        }
        let mut texts = Vec::new();
        collect(els, &mut covers, &mut texts);
        let mut out = Vec::new();
        for t in texts {
            let r = t.transform();
            let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            if !covers.iter().any(|c| cx >= c.x && cx <= c.x + c.w && cy >= c.y && cy <= c.y + c.h) {
                runs(std::slice::from_ref(t), &mut out);
            }
        }
        out
    }
    let media_dir = tempfile::tempdir().unwrap();
    for (name, slide_count) in decks {
        let Some(path) = test_doc(&format!("poi-pptx/{name}")) else { continue };
        let pres = PptxImporter::import_pptx_bytes(&std::fs::read(&path).unwrap(), "stem", media_dir.path()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(pres.slides.len(), slide_count, "{name}");
        for (i, slide) in pres.slides.iter().enumerate() {
            // Every slide has a background, and no text is the colour of a solid one (invisible).
            assert!(slide.background_v2.is_some(), "{name} slide {}: no background", i + 1);
            if let Some(os_next::core::models::SlideBackground::Solid(bg)) = &slide.background_v2 {
                for (text, color) in &bare_runs(&slide.elements) {
                    assert_ne!(color, bg, "{name} slide {}: {text:?} is invisible", i + 1);
                }
            }
        }
    }

    // Specifics OnlyOffice shows: the master's olive heading colour, and its bullets; the dark theme's white text.
    if let Some(path) = test_doc("poi-pptx/au.asn.aes.www_conferences_2011_presentations_Fri_20Room4Level4_20930_20Maloney.pptx") {
        let pres = PptxImporter::import_pptx_bytes(&std::fs::read(path).unwrap(), "stem", media_dir.path()).unwrap();
        let mut found = Vec::new();
        runs(&pres.slides[3].elements, &mut found);
        assert!(found.iter().any(|(t, c)| t == "Why marketing?" && c == "#a69500"), "{found:?}");
        assert!(found.iter().any(|(t, _)| t.trim() == "•"), "{found:?}");
        assert_eq!(pres.title, "stem", "its own title is the tool default, \"PowerPoint Presentation\"");
    }
    // Clip art and a drawn figure stored as Windows Metafiles come through as drawings.
    let group_of = |name: &str, slide: usize| test_doc(&format!("poi-pptx/{name}")).map(|path| {
        let pres = PptxImporter::import_pptx_bytes(&std::fs::read(path).unwrap(), "stem", media_dir.path()).unwrap();
        pres.slides[slide - 1].elements.iter().filter_map(|e| match e { SlideElement::Group { children, .. } => Some(children.clone()), _ => None }).flatten().collect::<Vec<_>>()
    });
    if let Some(children) = group_of("aascu.org_hbcu_leadershipsummit_cooper_.pptx", 11) {
        assert!(children.iter().filter(|c| matches!(c, SlideElement::Shape { path: Some(_), .. })).count() > 100, "the student clip art");
    }
    if let Some(children) = group_of("ae.ac.uaeu.faculty_nafaachbili_GeomLec1.pptx", 10) {
        let mut labels = Vec::new();
        runs(&children, &mut labels);
        assert!(labels.iter().any(|(t, _)| t == "Parallel Lines"), "{labels:?}");
        assert!(children.iter().any(|c| matches!(c, SlideElement::Line { path: Some(d), .. } if d.contains(" A "))), "the angle arcs");
    }
    // The slides that needed charts, SmartArt and styled tables (checked against both renderers).
    if let Some(children) = group_of("aascu.org_hbcu_leadershipsummit_cooper_.pptx", 6) {
        let bars = children.iter().filter(|c| matches!(c, SlideElement::Shape { shape_kind, .. } if shape_kind == "rect")).count();
        assert!(bars >= 20, "a percent-stacked chart of 5 categories x 4 series, plus legend swatches: {bars}");
        let mut labels = Vec::new();
        runs(&children, &mut labels);
        assert!(labels.iter().any(|(t, _)| t == "Native American") && labels.iter().any(|(t, _)| t == "100%"), "{labels:?}");
    }
    if let Some(children) = group_of("ae.ac.uaeu.faculty_nafaachbili_GeomLec1.pptx", 9) {
        let mut labels = Vec::new();
        runs(&children, &mut labels);
        assert!(labels.iter().any(|(t, _)| t.starts_with("1- A line can be drawn")), "the SmartArt's saved drawing: {labels:?}");
    }
    if let Some(children) = group_of("au.asn.aes.www_conferences_2011_presentations_Fri_20Room4Level4_20930_20Maloney.pptx", 10) {
        // The table style's header row: dark fill (dk1), white bold text.
        assert!(children.iter().any(|c| matches!(c, SlideElement::Shape { fill_color, .. } if fill_color == "#00215b")), "header fill");
        let mut labels = Vec::new();
        runs(&children, &mut labels);
        assert!(labels.iter().any(|(t, c)| t == "Principle" && c == "#ffffff"), "{labels:?}");
    }
    if let Some(path) = test_doc("poi-pptx/ca.ubc.cs.people_~emhill_presentations_HowWeRefactor.pptx") {
        let pres = PptxImporter::import_pptx_bytes(&std::fs::read(path).unwrap(), "stem", media_dir.path()).unwrap();
        assert_eq!(pres.slides[0].background.as_deref(), Some("#000000"));
        let mut found = Vec::new();
        runs(&pres.slides[0].elements, &mut found);
        assert!(found.iter().any(|(t, c)| t.contains("Refactor, and") && c == "#ffffff"), "{found:?}");
    }
}

/// A deck exercising shape looks and text spacing as real decks write them: fills a placeholder
/// inherits, theme fill styles (`fillRef`) that are gradients, see-through fills, `useBgFill`,
/// preset geometry with shaded parts, master paragraph spacing, and an empty `<p:bg/>`.
fn build_styled_pptx() -> Vec<u8> {
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;
    let rel = |pairs: &[(&str, &str, &str)]| {
        let rows: String = pairs.iter().map(|(id, ty, target)| format!(r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{ty}" Target="{target}"/>"#)).collect();
        format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rows}</Relationships>"#)
    };
    let sp = |id: u32, extra_attrs: &str, sppr: &str, style: &str, text: &str| format!(
        r#"<p:sp{extra_attrs}><p:nvSpPr><p:cNvPr id="{id}" name="S{id}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="{x}" y="100000"/><a:ext cx="1000000" cy="500000"/></a:xfrm>{sppr}</p:spPr>{style}<p:txBody><a:bodyPr/><a:p>{text}</a:p></p:txBody></p:sp>"#,
        x = id as u64 * 1_100_000);
    let accent_ref = |idx: u32| format!(r#"<p:style><a:lnRef idx="0"><a:schemeClr val="accent1"/></a:lnRef><a:fillRef idx="{idx}"><a:schemeClr val="accent1"/></a:fillRef><a:effectRef idx="0"><a:schemeClr val="accent1"/></a:effectRef><a:fontRef idx="minor"><a:schemeClr val="lt1"/></a:fontRef></p:style>"#);
    let parts: Vec<(&str, String)> = vec![
        ("ppt/presentation.xml", format!(r#"<p:presentation {NS}><p:sldIdLst><p:sldId id="256" r:id="rId2"/><p:sldId id="257" r:id="rId3"/></p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>"#)),
        ("ppt/_rels/presentation.xml.rels", rel(&[("rId2", "slide", "slides/slide1.xml"), ("rId3", "slide", "slides/slide2.xml")])),
        ("ppt/theme/theme1.xml", format!(r#"<a:theme {NS} name="T"><a:themeElements>
            <a:clrScheme name="T"><a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="1F497D"/></a:dk2><a:lt2><a:srgbClr val="EEECE1"/></a:lt2><a:accent1><a:srgbClr val="4F81BD"/></a:accent1></a:clrScheme>
            <a:fontScheme name="T"><a:majorFont><a:latin typeface="Calibri"/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/></a:minorFont></a:fontScheme>
            <a:fmtScheme name="T"><a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill>
              <a:gradFill><a:gsLst><a:gs pos="0"><a:schemeClr val="phClr"><a:tint val="50000"/></a:schemeClr></a:gs><a:gs pos="100000"><a:schemeClr val="phClr"><a:shade val="50000"/></a:schemeClr></a:gs></a:gsLst><a:lin ang="5400000"/></a:gradFill>
            </a:fillStyleLst></a:fmtScheme>
            </a:themeElements></a:theme>"#)),
        ("ppt/slideMasters/slideMaster1.xml", format!(r#"<p:sldMaster {NS}><p:cSld>
            <p:bg><p:bgPr><a:solidFill><a:srgbClr val="203040"/></a:solidFill></p:bgPr></p:bg>
            <p:spTree>
              <p:sp><p:nvSpPr><p:cNvPr id="3" name="Body"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="1600200"/><a:ext cx="8229600" cy="4525963"/></a:xfrm><a:solidFill><a:srgbClr val="00CC99"/></a:solidFill></p:spPr><p:txBody><a:bodyPr/><a:p><a:r><a:t>Click</a:t></a:r></a:p></p:txBody></p:sp>
            </p:spTree></p:cSld>
            <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" hlink="hlink" folHlink="folHlink"/>
            <p:txStyles><p:bodyStyle><a:lvl1pPr><a:spcBef><a:spcPct val="20000"/></a:spcBef><a:buNone/><a:defRPr sz="2000"/></a:lvl1pPr></p:bodyStyle></p:txStyles></p:sldMaster>"#)),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels", rel(&[("rId1", "theme", "../theme/theme1.xml")])),
        ("ppt/slideLayouts/slideLayout1.xml", format!(r#"<p:sldLayout {NS}><p:cSld><p:spTree/></p:cSld></p:sldLayout>"#)),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels", rel(&[("rId1", "slideMaster", "../slideMasters/slideMaster1.xml")])),
        ("ppt/slides/slide1.xml", format!(r#"<p:sld {NS}><p:cSld><p:spTree>
              <p:sp><p:nvSpPr><p:cNvPr id="2" name="Body"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/>
                <a:p><a:r><a:t>One</a:t></a:r><a:br/><a:r><a:t>Two</a:t></a:r></a:p><a:p><a:r><a:t>Three</a:t></a:r></a:p></p:txBody></p:sp>
              {grad}{alpha}{bgfill}{can}{oval}
              <p:sp><p:nvSpPr><p:cNvPr id="9" name="List"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="100000" y="5000000"/><a:ext cx="4000000" cy="1000000"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/>
                <a:p><a:pPr marL="342900" indent="-342900"><a:lnSpc><a:spcPts val="3000"/></a:lnSpc><a:buChar char="&#8226;"/></a:pPr><a:r><a:rPr sz="2000"/><a:t>Bullet</a:t></a:r></a:p>
                <a:p><a:pPr><a:buNone/></a:pPr><a:r><a:rPr sz="2000"/><a:t>Plain</a:t></a:r></a:p></p:txBody></p:sp>
            </p:spTree></p:cSld></p:sld>"#,
            grad = sp(3, "", r#"<a:prstGeom prst="rect"/>"#, &accent_ref(2), ""),
            alpha = sp(4, "", r#"<a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="FF0000"><a:alpha val="50000"/></a:srgbClr></a:solidFill>"#, "", ""),
            bgfill = sp(5, r#" useBgFill="1""#, r#"<a:prstGeom prst="rect"/>"#, "", ""),
            can = sp(6, "", r#"<a:prstGeom prst="can"/><a:solidFill><a:srgbClr val="808080"/></a:solidFill><a:ln><a:solidFill><a:srgbClr val="000000"/></a:solidFill></a:ln>"#, "", ""),
            oval = sp(7, "", r#"<a:prstGeom prst="ellipse"/>"#, &accent_ref(1), "<a:r><a:t>In the oval</a:t></a:r>"))),
        ("ppt/slides/_rels/slide1.xml.rels", rel(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml")])),
        ("ppt/slides/slide2.xml", format!(r#"<p:sld {NS}><p:cSld><p:bg/><p:spTree/></p:cSld></p:sld>"#)),
        ("ppt/slides/_rels/slide2.xml.rels", rel(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml")])),
    ];
    let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    for (name, content) in parts {
        zw.start_file(name, options).unwrap();
        zw.write_all(content.as_bytes()).unwrap();
    }
    zw.finish().unwrap().into_inner()
}

#[test]
fn test_pptx_import_paints_shapes_and_spaces_paragraphs_as_the_deck_says() {
    use os_next::core::models::SlideElement;
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&build_styled_pptx(), "stem", media_dir.path()).expect("should parse");
    let els = &pres.slides[0].elements;
    let shape_at = |x_emu: f64| els.iter().find(|e| (e.transform().x - x_emu / 12_192_000.0).abs() < 1e-6 && !matches!(e, SlideElement::TextBlock { .. }))
        .unwrap_or_else(|| panic!("no shape at {x_emu}: {els:?}"));
    let fill_of = |e: &SlideElement| match e { SlideElement::Shape { fill_color, .. } => fill_color.clone(), other => panic!("not a shape: {other:?}") };

    // The body placeholder states no fill: it takes the master placeholder's, drawn behind its text.
    assert_eq!(fill_of(&els[0]), "#00cc99");
    let SlideElement::TextBlock { block: body, .. } = &els[1] else { panic!("{:?}", els[1]) };
    // A line break stays inside its run; only paragraphs are separated by a run of exactly "\n",
    // and the master's 20% space before (of 20pt text, 30pt on this canvas: 6pt) is kept.
    let texts: Vec<&str> = body.runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["One\n", "Two", "\n", "Three"]);
    assert_eq!((body.paragraph_style.space_before_pt, body.paragraph_style.space_after_pt), (6.0, 0.0));

    // fillRef idx=2 is the theme's gradient, in the colour the reference passes in.
    let grad = fill_of(shape_at(3.0 * 1_100_000.0));
    assert!(grad.starts_with("linear-gradient(180deg, #"), "{grad}");
    assert_eq!(fill_of(shape_at(4.0 * 1_100_000.0)), "#ff000080", "50% alpha");
    assert_eq!(fill_of(shape_at(5.0 * 1_100_000.0)), "#203040", "useBgFill takes the slide's background");

    // A can's lid is a lighter part of its own, its outline a separate stroke-only line.
    let SlideElement::Group { children, .. } = shape_at(6.0 * 1_100_000.0) else { panic!("the can should be a group") };
    assert!(children.iter().any(|c| matches!(c, SlideElement::Shape { fill_color, .. } if fill_color == "#808080")));
    assert!(children.iter().any(|c| matches!(c, SlideElement::Shape { fill_color, .. } if fill_color == "#b3b3b3")), "the lighter lid: {children:?}");
    assert!(children.iter().any(|c| matches!(c, SlideElement::Line { color, .. } if color == "#000000")));

    // Text in an ellipse is set in its inscribed rectangle, not the whole box.
    let oval_text = els.iter().find_map(|e| match e { SlideElement::TextBlock { transform, block, .. } if block.runs.iter().any(|r| r.text == "In the oval") => Some(transform), _ => None }).unwrap();
    let oval = shape_at(7.0 * 1_100_000.0).transform();
    assert!(oval_text.x > oval.x + 0.1 * oval.w && oval_text.w < 0.75 * oval.w, "{oval_text:?} in {oval:?}");

    // A list: the bullet is its paragraph's lead (wrapped lines hang after it), a paragraph
    // without one gets an empty lead so every paragraph starts with one, and exact line spacing
    // (30pt per line of 20pt text) is 1.5 lines.
    let list = els.iter().find_map(|e| match e { SlideElement::TextBlock { block, .. } if block.runs.iter().any(|r| r.text == "Plain") => Some(block), _ => None }).unwrap();
    let texts: Vec<&str> = list.runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["\u{2002}\u{2002}\u{2002}• ", "Bullet", "\n", "", "Plain"], "the lead keeps the level's indent");
    assert!(list.paragraph_style.hanging_indent);
    assert_eq!(list.paragraph_style.line_height, 1.5);
    assert!(!body.paragraph_style.hanging_indent, "no leads, no hanging");

    // An empty <p:bg/> states nothing: the master's background shows.
    assert_eq!(pres.slides[1].background.as_deref(), Some("#203040"));
}

#[test]
fn test_pptx_import_tiles_and_recolours_pictures_as_powerpoint_does() {
    use os_next::core::models::{SlideBackground, SlideElement};
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    // A 2x1 picture, red then blue, stated as 96 dpi: 2 px is 19050 EMU wide.
    let mut png = Cursor::new(Vec::new());
    image::RgbaImage::from_fn(2, 1, |x, _| if x == 0 { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 255, 255]) })
        .write_to(&mut png, image::ImageFormat::Png).unwrap();
    let png = png.into_inner();
    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;
    // Tiled at 10000% (each tile 2 x 1 inches over the 13.33 x 7.5 inch slide), mirrored every
    // other tile; a picture recoloured to a white..black duotone (red's brightness is 30%).
    let slide = format!(r#"<p:sld {NS}><p:cSld><p:bg><p:bgPr><a:blipFill><a:blip r:embed="rId2"/><a:tile tx="0" ty="0" sx="10000000" sy="10000000" flip="x" algn="tl"/></a:blipFill></p:bgPr></p:bg><p:spTree>
        <p:pic><p:nvPicPr><p:cNvPr id="2" name="P"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"><a:duotone><a:srgbClr val="FFFFFF"/><a:srgbClr val="000000"/></a:duotone></a:blip><a:stretch/></p:blipFill>
          <p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="457200"/></a:xfrm><a:prstGeom prst="rect"/></p:spPr></p:pic>
      </p:spTree></p:cSld></p:sld>"#);
    let rels = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="../media/image1.png"/></Relationships>"#;
    let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    for (name, content) in [("ppt/slides/slide1.xml", slide.as_bytes()), ("ppt/slides/_rels/slide1.xml.rels", rels.as_bytes()), ("ppt/media/image1.png", &png[..])] {
        zw.start_file(name, options).unwrap();
        zw.write_all(content).unwrap();
    }
    let bytes = zw.finish().unwrap().into_inner();

    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&bytes, "stem", media_dir.path()).expect("should parse");
    let slide = &pres.slides[0];
    let file_of = |p: &str| media_dir.path().join(p.trim_start_matches("/media/images/"));

    // The background is drawn tiled into one canvas-sized picture: tile 1 is red | blue, tile 2
    // mirrored (blue | red), each tile 1920 * 2 / 13.33 = 288 px wide.
    let Some(SlideBackground::Image { file_path, opacity }) = &slide.background_v2 else { panic!("{:?}", slide.background_v2) };
    assert_eq!(*opacity, 1.0);
    let bg = image::open(file_of(file_path)).unwrap().to_rgb8();
    assert_eq!(bg.dimensions(), (1920, 1080));
    let red = |x: u32| { let p = bg.get_pixel(x, 10); p[0] > 200 && p[2] < 60 };
    let blue = |x: u32| { let p = bg.get_pixel(x, 10); p[2] > 200 && p[0] < 60 };
    assert!(red(20) && blue(260), "first tile as is");
    assert!(blue(310) && red(560), "second tile mirrored");

    // The duotone runs from its first colour (dark pixels) to its second (light): white..black puts
    // red (30% bright) 30% of the way to black, blue (11%) 11%.
    let SlideElement::Image { file_path, .. } = &slide.elements[0] else { panic!("{:?}", slide.elements) };
    let pic = image::open(file_of(file_path)).unwrap().to_rgb8();
    let (r, b) = (pic.get_pixel(0, 0)[0] as i32, pic.get_pixel(1, 0)[0] as i32);
    assert!((r - 179).abs() <= 3 && (b - 226).abs() <= 3, "{r} {b}");
}

#[test]
fn test_pptx_import_draws_builtin_table_styles_controls_objects_and_shaped_pictures() {
    use os_next::core::models::SlideElement;
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    let mut png = Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(4, 4, image::Rgba([10, 200, 10, 255])).write_to(&mut png, image::ImageFormat::Png).unwrap();
    let png = png.into_inner();
    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006""#;
    let xfrm = |x: u32| format!(r#"<a:xfrm><a:off x="{x}" y="0"/><a:ext cx="1000000" cy="1000000"/></a:xfrm>"#);
    let slide = format!(r#"<p:sld {NS}><p:cSld><p:spTree>
        <p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="2" name="T"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="2000000"/><a:ext cx="2000000" cy="740000"/></p:xfrm>
          <a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"><a:tableStyleId>{{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}}</a:tableStyleId></a:tblPr>
            <a:tblGrid><a:gridCol w="2000000"/></a:tblGrid><a:tr h="370000"><a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>Head</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc></a:tr><a:tr h="370000"><a:tc><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr/></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>
        <p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="3" name="O"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="3000000" y="2000000"/><a:ext cx="1000000" cy="1000000"/></p:xfrm>
          <a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/presentationml/2006/ole"><mc:AlternateContent><mc:Choice Requires="v"><p:oleObj name="Sheet" r:id="rId9" progId="Excel.Sheet.12"><p:embed/></p:oleObj></mc:Choice>
            <mc:Fallback><p:oleObj name="Sheet" r:id="rId9" progId="Excel.Sheet.12"><p:embed/><p:pic><p:nvPicPr><p:cNvPr id="0" name=""/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/><a:stretch/></p:blipFill><p:spPr>{x3}</p:spPr></p:pic></p:oleObj></mc:Fallback></mc:AlternateContent></a:graphicData></a:graphic></p:graphicFrame>
        <p:pic><p:nvPicPr><p:cNvPr id="4" name="Round"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/><a:stretch/></p:blipFill><p:spPr>{x0}<a:prstGeom prst="ellipse"/></p:spPr></p:pic>
        <p:sp><p:nvSpPr><p:cNvPr id="5" name="Filled"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{x1}<a:prstGeom prst="triangle"/><a:blipFill><a:blip r:embed="rId2"/></a:blipFill></p:spPr></p:sp>
      </p:spTree></p:cSld>
      <p:controls><mc:AlternateContent><mc:Choice Requires="v"><p:control spid="1" name="Button" r:id="rId9"/></mc:Choice><mc:Fallback><p:control name="Button" r:id="rId9"><p:pic><p:nvPicPr><p:cNvPr id="6" name="Button"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/><a:stretch/></p:blipFill><p:spPr>{x5}</p:spPr></p:pic></p:control></mc:Fallback></mc:AlternateContent></p:controls></p:sld>"#,
        x0 = xfrm(0), x1 = xfrm(1_100_000), x3 = xfrm(3_000_000), x5 = xfrm(5_000_000));
    let rels = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="../media/image1.png"/></Relationships>"#;
    let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
    let options = FileOptions::<()>::default().compression_method(zip::CompressionMethod::Stored);
    for (name, content) in [("ppt/slides/slide1.xml", slide.as_bytes()), ("ppt/slides/_rels/slide1.xml.rels", rels.as_bytes()), ("ppt/media/image1.png", &png[..])] {
        zw.start_file(name, options).unwrap();
        zw.write_all(content).unwrap();
    }
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&zw.finish().unwrap().into_inner(), "stem", media_dir.path()).expect("should parse");
    let els = &pres.slides[0].elements;

    // The deck names PowerPoint's default table style without defining it: the built-in one
    // (Medium Style 2 - Accent 1) still applies -- its header row is bold. (This deck has no theme
    // for its accent fills to resolve against.)
    let SlideElement::Group { children, .. } = &els[0] else { panic!("{:?}", els[0]) };
    assert!(children.iter().any(|c| matches!(c, SlideElement::TextBlock { block, .. } if block.runs.iter().any(|r| r.text == "Head" && r.bold))), "{children:?}");

    let image_at = |x: f64| els.iter().find_map(|e| match e { SlideElement::Image { transform, mask_shape, .. } if (transform.x - x / 12_192_000.0).abs() < 1e-6 => Some(mask_shape.clone()), _ => None });
    assert_eq!(image_at(3_000_000.0), Some(None), "the embedded object's preview from its fallback");
    assert!(image_at(0.0).flatten().is_some_and(|m| m.starts_with("polygon(") && m.matches('%').count() > 60), "cropped to an ellipse");
    assert!(image_at(1_100_000.0).flatten().is_some_and(|m| m == "polygon(0% 100%, 50% 0%, 100% 100%)"), "a triangle filled with the picture: {:?}", image_at(1_100_000.0));
    assert_eq!(image_at(5_000_000.0), Some(None), "the ActiveX control's picture");
}

#[test]
fn test_pptx_import_table_cell_borders_are_drawn_side_by_side() {
    use os_next::core::models::SlideElement;
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
    let line = |tag: &str| format!(r#"<{tag} w="25400"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></{tag}>"#);
    let slide = format!(r#"<p:sld {NS}><p:cSld><p:spTree>
        <p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="2" name="T"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="2000000" cy="740000"/></p:xfrm>
          <a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr/>
            <a:tblGrid><a:gridCol w="2000000"/></a:tblGrid>
            <a:tr h="370000"><a:tc><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr>{bottom}</a:tcPr></a:tc></a:tr>
            <a:tr h="370000"><a:tc><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr>{l}{r}{t}{b}</a:tcPr></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>
      </p:spTree></p:cSld></p:sld>"#,
        bottom = line("a:lnB"), l = line("a:lnL"), r = line("a:lnR"), t = line("a:lnT"), b = line("a:lnB"));
    let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
    zw.start_file("ppt/slides/slide1.xml", FileOptions::<()>::default()).unwrap();
    zw.write_all(slide.as_bytes()).unwrap();
    let media_dir = tempfile::tempdir().unwrap();
    let pres = PptxImporter::import_pptx_bytes(&zw.finish().unwrap().into_inner(), "stem", media_dir.path()).expect("should parse");
    let SlideElement::Group { children, .. } = &pres.slides[0].elements[0] else { panic!() };

    // The first cell states only its bottom: one line, not a box around it.
    let lines: Vec<_> = children.iter().filter_map(|c| match c { SlideElement::Line { transform, color, .. } => Some((transform.y, transform.h, color.clone())), _ => None }).collect();
    assert_eq!(lines.len(), 1, "{children:?}");
    assert_eq!(lines[0].1, 0.0, "a horizontal line");
    assert_eq!(lines[0].2, "#ff0000");
    // The second states all four alike: one outlined box.
    assert_eq!(children.iter().filter(|c| matches!(c, SlideElement::Shape { stroke_color: Some(s), fill_color, .. } if s == "#ff0000" && fill_color == "none")).count(), 1, "{children:?}");
}

#[test]
fn test_pptx_import_survives_groups_nested_far_past_any_real_deck() {
    use std::io::{Cursor, Write};
    use zip::write::FileOptions;
    use zip::ZipWriter;

    const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
    let depth = 500;
    let open = r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="1" name="g"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>"#.repeat(depth);
    let close = "</p:grpSp>".repeat(depth);
    let slide = format!(r#"<p:sld {NS}><p:cSld><p:spTree>{open}{close}</p:spTree></p:cSld></p:sld>"#);
    let mut zw = ZipWriter::new(Cursor::new(Vec::new()));
    zw.start_file("ppt/slides/slide1.xml", FileOptions::<()>::default()).unwrap();
    zw.write_all(slide.as_bytes()).unwrap();
    let media_dir = tempfile::tempdir().unwrap();
    // On a thread with a modest stack, as a server worker has: it must return, not overflow.
    let bytes = zw.finish().unwrap().into_inner();
    let dir = media_dir.path().to_path_buf();
    let done = std::thread::Builder::new().stack_size(2 * 1024 * 1024).spawn(move || PptxImporter::import_pptx_bytes(&bytes, "stem", &dir).map(|p| p.slides.len()).ok()).unwrap().join();
    assert_eq!(done.ok().flatten(), Some(1));
}

#[test]
fn test_odp_import_survives_absurd_nesting() {
    // Thousands of groups in groups, lists in lists and spans in spans (about 100 KB each): read by
    // recursion, this used to overflow the stack, which aborts the whole server.
    let deep = |open: &str, close: &str, middle: &str| format!("{}{}{}", open.repeat(4000), middle, close.repeat(4000));
    let groups = deep("<draw:g>", "</draw:g>", r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="5cm" svg:height="2cm"><draw:text-box><text:p>deep</text:p></draw:text-box></draw:frame>"#);
    let lists = deep("<text:list><text:list-item>", "</text:list-item></text:list>", "<text:p>listed</text:p>");
    let spans = deep("<text:span>", "</text:span>", "spanned");
    let content_xml = format!(r##"<?xml version="1.0"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
  xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
  xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0">
<office:body><office:presentation>
  <draw:page draw:name="page1">{groups}
    <draw:frame svg:x="1cm" svg:y="4cm" svg:width="10cm" svg:height="2cm"><draw:text-box>{lists}<text:p>{spans}</text:p><text:p>shallow</text:p></draw:text-box></draw:frame>
  </draw:page>
</office:presentation></office:body>
</office:document-content>"##);
    let zip_bytes = make_zip(&[
        ("mimetype", b"application/vnd.oasis.opendocument.presentation"),
        ("content.xml", content_xml.as_bytes()),
    ]);
    // A small stack, as on the server's worker threads: without the nesting limit this overflows.
    let pres = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || {
            let tmp = tempfile::tempdir().unwrap();
            os_next::storage::OdpImporter::import_odp_bytes(&zip_bytes, "Deep", &tmp.path().join("media/images")).map_err(|e| e.to_string())
        })
        .unwrap()
        .join()
        .expect("the import thread must not crash")
        .expect("a deeply nested file still imports");
    assert_eq!(pres.slides.len(), 1);
    assert!(pres.slides[0].text.contains("shallow"), "what is within reach still comes in: {:?}", pres.slides[0].text);
}

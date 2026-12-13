//! Integration tests against the `os_next` library, one module per area. One test binary
//! (`cargo test --test core_tests`), so splitting these out doesn't add link time.

use os_next::core::models::{ScriptureItem, ScriptureVerse};
use std::sync::Arc;
use os_next::core::commands::ShowCommand;
use os_next::core::engine::ShowEngine;
use os_next::core::event_log::EventLog;
use os_next::core::events::ShowEvent;
use os_next::core::models::{ArrangementEntry, Presentation, Schedule, ScheduleItem, Slide, SlideBackground, SlideElement, Song, Theme, ToScheduleItem};
use os_next::media::asset_graph::AssetGraph;
use os_next::storage::db::Database;
use os_next::storage::ewsx::EwsxManager;
use os_next::storage::freeshow_import::parse_scripture_reference;
use os_next::storage::freeshow_show_import::FreeShowShowImporter;
use os_next::storage::openlp_import::OpenLPImporter;
use os_next::storage::pptx_import::PptxImporter;

mod bible_import;
mod bundles;
mod engine;
mod easyworship_import;
mod ewpx_import;
mod importers;
mod licensed;
mod network;
mod packaging;
mod console_lock;
mod pd_songs;
mod read_bench;
mod plugins;
mod restart;
mod routes;
mod storage;

/// Points every keyring call in this test binary at one throwaway file instead of the OS keyring
/// of the machine running the tests, where the real app keeps entries of the same names (a plugin's
/// API keys, the licensed-passage key, the TLS key). Set in-process (src/storage/keyring.rs,
/// `use_test_keyring_file`); the file lives in cargo's `target/tmp`, one per run, and the files of
/// earlier runs are cleared. Runs when the test binary loads (`ISOLATE_KEYRING_AT_LOAD`), before any
/// test -- so a test that reaches the keyring some other way than these helpers is covered too.
/// Idempotent; `base_app_state`, `open_db` and `open_db_with_dirs` still call it.
fn isolate_keyring() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
        // Files of earlier runs whose process is gone -- never one still running alongside (two
        // `cargo test`s, an IDE runner, nextest's process per test).
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let Some(rest) = name.strip_prefix("core_tests_keyring_") else { continue };
                let pid: Option<u32> = rest.split(|c: char| !c.is_ascii_digit()).next().and_then(|p| p.parse().ok());
                if pid.is_some_and(|pid| pid != std::process::id() && !process_alive(pid)) {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
        os_next::storage::keyring::use_test_keyring_file(dir.join(format!("core_tests_keyring_{}.json", std::process::id())));
    });
}

/// Whether a process is still running (Linux: its /proc entry; elsewhere assumed running, so
/// nothing is removed).
fn process_alive(pid: u32) -> bool {
    if cfg!(target_os = "linux") {
        std::path::Path::new(&format!("/proc/{pid}")).exists()
    } else {
        true
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd", target_os = "macos", windows)))]
compile_error!("core_tests isolates the keyring with a load-time constructor; add this platform's section to ISOLATE_KEYRING_AT_LOAD");

/// `isolate_keyring` run as the test binary loads, before the harness starts any test (an
/// initializer in the platform's load-time constructor section, as the `ctor` crate does).
#[used]
#[cfg_attr(any(target_os = "linux", target_os = "android", target_os = "freebsd"), link_section = ".init_array")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
#[cfg_attr(windows, link_section = ".CRT$XCU")]
static ISOLATE_KEYRING_AT_LOAD: extern "C" fn() = {
    extern "C" fn isolate_at_load() {
        isolate_keyring();
    }
    isolate_at_load
};

/// `Database::new` for this test binary. A library on disk reaches the keyring for its
/// licensed-passage key (sealing, reading or purging a passage), so open one only through this
/// (or `open_db_with_dirs`), which isolates the keyring first; an in-memory one never touches it.
fn open_db(path: impl AsRef<std::path::Path>) -> rusqlite::Result<Database> {
    isolate_keyring();
    Database::new(path)
}

/// `Database::new_with_dirs`, likewise.
fn open_db_with_dirs(path: impl AsRef<std::path::Path>, bibles: impl AsRef<std::path::Path>, songs: impl AsRef<std::path::Path>) -> rusqlite::Result<Database> {
    isolate_keyring();
    Database::new_with_dirs(path, bibles, songs)
}

/// An `AppState` with the defaults nearly every test wants (an empty engine, a throwaway
/// broadcast channel, no HTTPS, no display, a fresh plugin manager, port 8080). A test overrides
/// only what it cares about: `AppState { host_session_token: "x".into(), ..base_app_state(db) }`.
fn base_app_state(db: Database) -> os_next::api::ws::AppState {
    isolate_keyring();
    let engine = Arc::new(ShowEngine::new(Arc::new(EventLog::with_initial_sequence(5000, 0))));
    os_next::api::ws::AppState {
        engine,
        db,
        asset_graph: Arc::new(AssetGraph::new("web")),
        web_dir: std::path::PathBuf::from("web"),
        media_dir: std::path::PathBuf::from("web"),
        data_dir: std::path::PathBuf::from("."),
        skip_first_time_setup: true,
        tx: tokio::sync::broadcast::channel(16).0,
        last_broadcast_schedule_version: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        notifications: Arc::new(os_next::api::notifications::NotificationBus::new()),
        display_manager: None,
        plugin_tokens: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        host_session_token: "test_host_session_token".to_string(),
        server_port: 8080,
        https_port: None,
        https_enabled: false,
        pairing_sessions: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        active_console: Arc::new(std::sync::Mutex::new(None)),
        pending_pairing_token_delivery: Arc::new(std::sync::Mutex::new(std::collections::HashSet::new())),
        security_header_settings: Arc::new(std::sync::RwLock::new(Default::default())),
        update_status: Arc::new(std::sync::Mutex::new(None)),
        plugin_release_key: os_next::network::updater::RELEASE_PUBLIC_KEY_B64.to_string(),
    }
}

/// Serves `state`'s router on `listener` in the background. Bind the listener first when the state
/// needs to know its port (`server_port`).
fn serve(listener: tokio::net::TcpListener, state: os_next::api::ws::AppState) {
    let router = os_next::api::create_router(state);
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
}

/// A blank presentation item: every field at its default except `id` and `title`. Tests state only what
/// they care about: `ScheduleItem { item_type: "song".into(), slides: …, ..item("a", "A") }`.
fn item(id: &str, title: &str) -> ScheduleItem {
    ScheduleItem {
        id: id.to_string(),
        title: title.to_string(),
        item_type: "presentation".to_string(),
        author_or_ref: String::new(),
        slides: Vec::new(),
        background: None, theme_name: None,
        is_expanded: false,
        is_section_header: false, subtitle: None, notes: None,
        arrangement: Vec::new(),
        default_slide_duration_seconds: None,
        slideshow_loop: false,
        licensed: None,
    }
}

/// `item` with one plain slide per text.
fn simple_item(id: &str, title: &str, texts: &[&str]) -> ScheduleItem {
    ScheduleItem { slides: texts.iter().map(|t| Slide { text: t.to_string(), ..Default::default() }).collect(), ..item(id, title) }
}

// ---------------------------------------------------------------------------------------------
// Installing and removing plugins from a package (POST /api/plugins/install, DELETE /api/plugins/:id)
// ---------------------------------------------------------------------------------------------

fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::FileOptions::<()>::default().compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            w.start_file(*name, opts).unwrap();
            w.write_all(data).unwrap();
        }
        w.finish().unwrap();
    }
    buf.into_inner()
}

// ---------------------------------------------------------------------------------------------
// Plugin signing phase 3: the release key, the revocation list, key rotation
// (uses the throwaway keys in testdata/signing/, see its README)
// ---------------------------------------------------------------------------------------------

struct TestKey {
    sk: minisign::SecretKey,
    b64: String,
}

fn test_key(name: &str) -> TestKey {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/signing");
    let sk = minisign::SecretKeyBox::from_string(&std::fs::read_to_string(dir.join(format!("{name}.key"))).unwrap()).unwrap().into_unencrypted_secret_key().unwrap();
    let pk_text = std::fs::read_to_string(dir.join(format!("{name}.pub"))).unwrap();
    let b64 = pk_text.lines().nth(1).unwrap().trim().to_string();
    TestKey { sk, b64 }
}

/// A real-world document that can't be committed (someone's own content, e.g. a church's announcement
/// deck): looked up in `$OS_TEST_DOCS`, default `~/Documents/OpenSanctuary-test-docs` (docs/workflow.md,
/// "Real-world test documents"). `None` -- and the caller skips -- when it isn't on this machine (CI).
fn test_doc(name: &str) -> Option<std::path::PathBuf> {
    let dir = std::env::var("OS_TEST_DOCS").map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Documents/OpenSanctuary-test-docs"));
    let path = dir.join(name);
    if path.exists() { Some(path) } else { eprintln!("skipping: {} not present ($OS_TEST_DOCS)", path.display()); None }
}

#[test]
fn the_keyring_is_isolated_before_any_helper_runs() {
    // Asked without touching any keyring: the load-time initializer has set this run's file (no
    // helper is called here, and the test doesn't write, so a missing initializer can't reach the
    // real keyring through it).
    let expected = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("core_tests_keyring_{}.json", std::process::id()));
    assert_eq!(os_next::storage::keyring::test_keyring_file(), Some(expected.as_path()));
}

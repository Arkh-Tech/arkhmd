//! Session-only diagnostics: synthetic owned payloads, no disk, IPC or WebView.
use std::{hint::black_box, path::Path, time::Instant};

use super::{Documents, OpenedDocument};

fn fixture(name: &str, text_bytes: usize) -> OpenedDocument {
    (
        name.into(),
        (format!("<p>{}</p>", "a".repeat(text_bytes)), Vec::new()),
    )
}

#[test]
fn session_moves_payload_and_snapshots_are_independent() {
    let mut session = Documents::default();
    let document = fixture("a.md", 1024 * 1024);
    let address = document.1.0.as_ptr();
    session.insert("a.md".into(), document, None).unwrap();
    let bytes = session.bytes;
    assert_eq!(session.entries[0].document.1.0.as_ptr(), address);
    assert!(session.select(Path::new("a.md")));
    assert_eq!(session.entries[0].document.1.0.as_ptr(), address);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.2, session.entries[0].document);
    assert_ne!(snapshot.2.1.0.as_ptr(), address);
    assert_eq!(session.bytes, bytes);
    session.close_id(1).unwrap();
    assert!(session.entries.is_empty());
    assert_eq!(session.bytes, 0);
    // An in-flight owned response can legitimately outlive a closed entry.
    assert_eq!(snapshot.2.1.0.len(), 1024 * 1024 + 7);
}

#[test]
#[ignore = "explicit session benchmark; no timing assertions"]
fn session_memory_baseline() {
    const COUNT: usize = 6;
    const SWITCHES: usize = 60;
    const TEXT_BYTES: usize = 2_620_281;
    let mut session = Documents::default();
    let paths: Vec<_> = (0..COUNT).map(|i| format!("fixture-{i}.md")).collect();
    let documents: Vec<_> = paths.iter().map(|name| fixture(name, TEXT_BYTES)).collect();
    let html_bytes = documents[0].1.0.len();
    let start = Instant::now();
    for (path, document) in paths.iter().zip(documents) {
        session
            .insert(path.as_str().into(), document, None)
            .unwrap();
    }
    println!(
        "SESSION insert n={COUNT} html_bytes_each={html_bytes} logical_bytes={} elapsed_ms={:.3} legacy_discarded_html_bytes={}",
        session.bytes,
        start.elapsed().as_secs_f64() * 1000.0,
        COUNT * html_bytes
    );
    let start = Instant::now();
    for i in 0..SWITCHES {
        assert!(black_box(session.select(Path::new(&paths[i % COUNT]))));
    }
    println!(
        "SESSION select_path n={SWITCHES} elapsed_ms={:.3} legacy_discarded_html_bytes={}",
        start.elapsed().as_secs_f64() * 1000.0,
        SWITCHES * html_bytes
    );
    let start = Instant::now();
    for i in 0..SWITCHES {
        session.select_id((i % COUNT + 1) as u32).unwrap();
        drop(black_box(session.snapshot()));
    }
    println!(
        "SESSION select_id_snapshot n={SWITCHES} elapsed_ms={:.3} response_html_bytes={}",
        start.elapsed().as_secs_f64() * 1000.0,
        SWITCHES * html_bytes
    );
    let start = Instant::now();
    for id in 1..=COUNT as u32 {
        session.close_id(id).unwrap();
    }
    assert!(session.entries.is_empty());
    assert_eq!(session.bytes, 0);
    println!(
        "SESSION close n={COUNT} logical_bytes={} elapsed_ms={:.3}",
        session.bytes,
        start.elapsed().as_secs_f64() * 1000.0
    );
}

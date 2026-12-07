//! Session limit and repeated-cycle checks; synthetic payloads, no filesystem.
use std::{path::Path, time::Instant};

use super::{Documents, MAX_OPEN_DOCUMENTS, MAX_SESSION_BYTES, OpenedDocument, payload_bytes};

fn fixture(html_bytes: usize) -> OpenedDocument {
    ("stress.md".into(), ("x".repeat(html_bytes), Vec::new()))
}

#[test]
#[ignore = "explicit session stress test"]
fn actual_count_and_byte_limits_preserve_session() {
    let mut session = Documents::default();
    for i in 0..MAX_OPEN_DOCUMENTS {
        session
            .insert(format!("{i}.md").into(), fixture(1), None)
            .unwrap();
    }
    let bytes = session.bytes;
    let before = session.snapshot();
    assert!(session.insert("extra.md".into(), fixture(1), None).is_err());
    assert_eq!(session.snapshot(), before);
    assert_eq!(session.bytes, bytes);
    assert!(session.select(Path::new("0.md")));
    for id in 1..=MAX_OPEN_DOCUMENTS as u32 {
        session.close_id(id).unwrap();
    }
    assert_eq!(session.bytes, 0);
    assert!(session.entries.is_empty());
    println!("STRESS session count={MAX_OPEN_DOCUMENTS} extra rejected final_bytes=0");

    // Each synthetic HTML payload stays below the individual 16 MiB ceiling.
    // Fill to the exact logical limit, including path/name overhead.
    let mut session = Documents::default();
    for i in 0..7 {
        session
            .insert(format!("{i}.md").into(), fixture(8 * 1024 * 1024), None)
            .unwrap();
    }
    let path = Path::new("last.md");
    let overhead = payload_bytes(path, &fixture(0));
    let remaining = MAX_SESSION_BYTES - session.bytes - overhead;
    session
        .insert(path.into(), fixture(remaining), None)
        .unwrap();
    assert_eq!(session.bytes, MAX_SESSION_BYTES);
    let id = session.entries.last().unwrap().id;
    let address = session.entries.last().unwrap().document.1.0.as_ptr();
    assert!(session.insert("extra.md".into(), fixture(1), None).is_err());
    assert!(
        session
            .replace_active(id, fixture(remaining + 1), None)
            .is_err()
    );
    assert_eq!(session.active, Some(7));
    assert_eq!(session.entries.len(), 8);
    assert_eq!(session.bytes, MAX_SESSION_BYTES);
    assert_eq!(
        session.entries.last().unwrap().document.1.0.as_ptr(),
        address
    );
    assert!(session.select(Path::new("0.md")));
    for id in 1..=8 {
        session.close_id(id).unwrap();
    }
    assert_eq!(session.bytes, 0);
    assert!(session.entries.is_empty());
    println!("STRESS session byte_limit={MAX_SESSION_BYTES} insert/reload rejected final_bytes=0");
}

#[test]
#[ignore = "explicit session stress test"]
fn repeated_open_select_close_cycles() {
    let start = Instant::now();
    let mut session = Documents::default();
    let mut last_id = 0;
    for _ in 0..20 {
        for i in 0..6 {
            session
                .insert(format!("{i}.md").into(), fixture(256 * 1024), None)
                .unwrap();
            let id = session.entries.last().unwrap().id;
            assert!(id > last_id);
            last_id = id;
        }
        let ids: Vec<_> = session.entries.iter().map(|entry| entry.id).collect();
        for &id in ids.iter().rev() {
            session.select_id(id).unwrap();
            assert_eq!(session.snapshot().1, Some(id));
        }
        for id in ids {
            session.close_id(id).unwrap();
            assert!(session.select_id(id).is_err());
        }
        assert!(session.entries.is_empty());
        assert_eq!(session.active, None);
        assert_eq!(session.bytes, 0);
    }
    println!(
        "STRESS cycles=20 opens=120 logical_bytes=0 elapsed_ms={:.3}",
        start.elapsed().as_secs_f64() * 1000.0
    );
}

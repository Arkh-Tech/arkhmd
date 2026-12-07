//! Bounded, read-only search over text extracted from the sanitized reader DOM.
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_BLOCKS: usize = 100_000;
const MAX_QUERY: usize = 256;
const MAX_MATCHES: usize = 1000;
static SEARCHING: AtomicBool = AtomicBool::new(false);

// Block index, start and end UTF-16 offsets (DOM Text offsets).
pub(crate) type Hit = (usize, usize, usize);
pub(crate) type SearchResult = (Vec<Hit>, bool);

fn search(blocks: &[String], query: &str) -> Result<SearchResult, String> {
    if query.chars().count() > MAX_QUERY || query.contains('\0') {
        return Err("Pesquisa inválida ou muito longa.".into());
    }
    if blocks.len() > MAX_BLOCKS || blocks.iter().map(String::len).sum::<usize>() > MAX_BYTES {
        return Err("Documento excede o limite da pesquisa.".into());
    }
    if query.trim().is_empty() {
        return Ok((Vec::new(), false));
    }
    let needle: String = query.chars().flat_map(char::to_lowercase).collect();
    let mut hits = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        // Record scalar boundaries before lowercasing: lowercase can expand a
        // scalar (e.g. İ), and astral characters occupy two UTF-16 units.
        let mut folded = String::with_capacity(block.len());
        let mut boundaries = Vec::new();
        let mut offset = 0;
        for ch in block.chars() {
            boundaries.push((folded.len(), offset));
            folded.extend(ch.to_lowercase());
            offset += ch.len_utf16();
        }
        boundaries.push((folded.len(), offset));
        for (start, _) in folded.match_indices(&needle) {
            let end = start + needle.len();
            let (Ok(a), Ok(b)) = (
                boundaries.binary_search_by_key(&start, |point| point.0),
                boundaries.binary_search_by_key(&end, |point| point.0),
            ) else {
                continue;
            };
            if hits.len() == MAX_MATCHES {
                return Ok((hits, true));
            }
            hits.push((index, boundaries[a].1, boundaries[b].1));
        }
    }
    Ok((hits, false))
}

struct SearchGuard;

impl Drop for SearchGuard {
    fn drop(&mut self) {
        SEARCHING.store(false, Ordering::Release);
    }
}

#[tauri::command]
pub(crate) async fn search_document(
    blocks: Vec<String>,
    query: String,
) -> Result<SearchResult, String> {
    if SEARCHING.swap(true, Ordering::AcqRel) {
        return Err("Já existe uma pesquisa em andamento.".into());
    }
    let guard = SearchGuard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        search(&blocks, &query)
    })
    .await
    .map_err(|_| "Não foi possível concluir a pesquisa.")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_and_utf16_offsets() {
        let blocks = vec!["😀 ÁRVORE árvore".into(), "Árvore".into()];
        assert_eq!(
            search(&blocks, "árvore").unwrap(),
            (vec![(0, 3, 9), (0, 10, 16), (1, 0, 6)], false)
        );
        assert_eq!(search(&["İX".into()], "x").unwrap().0, vec![(0, 1, 2)]);
        assert!(search(&["İ".into()], "i").unwrap().0.is_empty());
        assert!(search(&["Á".into()], "a").unwrap().0.is_empty());
    }

    #[test]
    fn literal_nonoverlapping_and_no_cross_block_matches() {
        let blocks = vec!["aaaa [x]".into(), "end".into()];
        assert_eq!(search(&blocks, "aa").unwrap().0, vec![(0, 0, 2), (0, 2, 4)]);
        assert_eq!(search(&blocks, "[x]").unwrap().0, vec![(0, 5, 8)]);
        assert!(search(&blocks, "[x]end").unwrap().0.is_empty());
        assert!(search(&blocks, " ").unwrap().0.is_empty());
    }

    #[test]
    fn limits_and_truncation() {
        assert!(!search(&["a".repeat(MAX_MATCHES)], "a").unwrap().1);
        let (hits, truncated) = search(&["a".repeat(MAX_MATCHES + 1)], "a").unwrap();
        assert_eq!(hits.len(), MAX_MATCHES);
        assert!(truncated);
        assert!(search(&[], &"a".repeat(MAX_QUERY + 1)).is_err());
        assert!(search(&["a".repeat(MAX_BYTES + 1)], "a").is_err());
        assert!(search(&vec![String::new(); MAX_BLOCKS + 1], "a").is_err());
    }
}

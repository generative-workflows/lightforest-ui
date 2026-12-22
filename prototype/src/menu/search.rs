//! Rank leaf labels or full paths, preserving application keys.
use std::collections::HashMap;
use std::hash::Hash;

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Bounded edit distance to a prefix, including adjacent transpositions.
fn errors(term: &str, word: &str) -> Option<i32> {
    if word.contains(term) {
        return Some(0);
    }
    let t: Vec<_> = term.chars().take(101).collect();
    if !(3..=100).contains(&t.len()) || !t[..2].contains(&word.chars().next()?) {
        return None;
    }
    let limit = 1 + t.len() / 8;
    let w: Vec<_> = word.chars().take(t.len() + limit).collect();
    if w.len() + limit < t.len() {
        return None;
    }
    let mut prev: Vec<_> = (0..=w.len()).collect();
    let mut older = prev.clone();
    let mut next = prev.clone();
    for (i, a) in t.iter().enumerate() {
        next[0] = i + 1;
        for (j, b) in w.iter().enumerate() {
            let mut cost = (prev[j] + usize::from(a != b)).min(1 + prev[j + 1].min(next[j]));
            if i > 0 && j > 0 && a == &w[j - 1] && b == &t[i - 1] {
                cost = cost.min(older[j - 1] + 1)
            }
            next[j + 1] = cost;
        }
        std::mem::swap(&mut older, &mut prev);
        std::mem::swap(&mut prev, &mut next);
    }
    let distance = *prev[t.len() - limit..].iter().min()?;
    (distance <= limit).then_some(distance as i32)
}

fn score(terms: &[String], label: &str) -> Option<i32> {
    let parts = words(label);
    let mut used = vec![false; parts.len()];
    let mut total = 0;
    let mut previous = 0;
    for term in terms {
        let mut initials = term.chars().peekable();
        let mut matched = Vec::new();
        let mut best = None;
        for (i, word) in parts.iter().enumerate() {
            if used[i] {
                continue;
            }
            if initials.peek().copied() == word.chars().next() {
                initials.next();
                matched.push(i)
            }
            let rank = if word.starts_with(term) {
                10
            } else if let Some(n) = errors(term, word) {
                3 - n
            } else {
                continue;
            };
            let rank = rank - i32::from(i < previous);
            if best.is_none_or(|(old, _)| rank > old) {
                best = Some((rank, i))
            }
        }
        if initials.peek().is_none() && best.is_none_or(|(v, _)| v < 4) {
            for i in matched {
                used[i] = true;
                previous = i;
            }
            total += 4;
        } else {
            let (rank, index) = best?;
            total += rank;
            used[index] = true;
            previous = index;
        }
    }
    Some(total)
}

/// A blank search preserves order. Recent keys (newest first) break ties.
pub fn search<K: Eq + Hash + Clone>(
    items: &[(K, impl AsRef<str>)],
    query: &str,
    recent: &[K],
) -> Vec<K> {
    let terms = words(query);
    if terms.is_empty() {
        return items.iter().map(|(key, _)| key.clone()).collect();
    }
    let order: HashMap<_, _> = recent.iter().enumerate().map(|(i, k)| (k, i)).collect();
    let mut ranked: Vec<_> = items
        .iter()
        .filter_map(|(key, text)| {
            let label = text.as_ref();
            Some((
                (
                    -score(&terms, label)?,
                    order.get(key).copied().unwrap_or(recent.len()),
                    label.len(),
                ),
                key,
            ))
        })
        .collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, k)| k.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_transposed_and_recent() {
        let entries = [(1, "Add Cube"), (2, "Add Custom"), (3, "Delete Shape")];
        assert_eq!(search(&entries, "ad cu", &[2]), [2, 1]);
        assert_eq!(search(&entries, "cbue", &[]), [1]);
        assert_eq!(search(&entries, "ds", &[]), [3]);
        assert_eq!(search(&entries, "", &[3]), [1, 2, 3]);
        assert!(search(&entries, "cu cu", &[]).is_empty())
    }
}

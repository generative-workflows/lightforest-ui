//! Virtual paths use "/" within a single host-supplied library.
//! No file I/O, OS path resolution or permissions are implied.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone)]
pub struct FileIndex(BTreeMap<String, BTreeSet<String>>);
#[derive(Default)]
pub struct FileFilter<'a> {
    pub search: &'a str,
    pub extensions: &'a [&'a str],
    pub hidden: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidPath;

impl FileIndex {
    /// Collect valid paths. Use add to inspect each rejected path.
    pub fn new(paths: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        let mut index = Self::default();
        for path in paths {
            let _ = index.add(path.as_ref());
        }
        index
    }
    /// A trailing slash defines an empty directory. Duplicate paths coalesce.
    pub fn add(&mut self, path: &str) -> Result<(), InvalidPath> {
        let names = path.trim_end_matches('/').split('/');
        if names.clone().any(|part| matches!(part, "" | "." | "..")) {
            return Err(InvalidPath);
        }
        let mut parent = String::new();
        for name in names {
            let child = join(&parent, name);
            self.0.entry(parent).or_default().insert(name.to_owned());
            parent = child;
        }
        if path.ends_with('/') {
            self.0.entry(parent).or_default();
        }
        Ok(())
    }
    pub fn directory(&self, path: &str) -> bool {
        path.is_empty() || self.0.contains_key(path)
    }
    /// Build only the expanded subtrees. Search automatically discloses
    /// matching descendants without changing the stored expansion set.
    pub fn tree(
        &self,
        root: &str,
        expanded: &BTreeSet<String>,
        filter: FileFilter<'_>,
    ) -> Tree<String> {
        let mut rows = Vec::new();
        let mut parents: Vec<(usize, String)> = vec![(0, root.to_owned())];
        let search = filter.search.to_lowercase();
        while let Some((depth, path)) = parents.pop() {
            let is_dir = self.directory(&path);
            let name = path.rsplit('/').next().unwrap_or_default();
            if depth > 0 {
                if name.starts_with('.') && !filter.hidden {
                    continue;
                }
                let open = expanded.contains(&path) || !search.is_empty();
                if !is_dir {
                    if !path.to_lowercase().contains(&search) {
                        continue;
                    }
                    if !filter.extensions.is_empty()
                        && !name.rsplit_once('.').is_some_and(|(_, ext)| {
                            filter
                                .extensions
                                .iter()
                                .any(|suffix| suffix.eq_ignore_ascii_case(ext))
                        })
                    {
                        continue;
                    }
                }
                let icon = if is_dir {
                    "folder"
                } else {
                    match name.rsplit('.').next() {
                        Some("wav" | "flac" | "mp3") => "waveform",
                        Some("png" | "jpg" | "webp") => "picture",
                        Some("apng" | "mov" | "mp4") => "film",
                        Some("luau") => "script",
                        _ => "files",
                    }
                };
                rows.push(TreeRow {
                    key: path.clone(),
                    title: name.to_owned().into(),
                    detail: None,
                    glyph: crate::theme::glyph(icon).map(Into::into),
                    depth: depth - 1,
                    open: is_dir.then_some(open),
                });
                if !open {
                    continue;
                }
            }
            if let Some(entries) = self.0.get(&path) {
                // Push files before folders so folders are popped first.
                for folders in [false, true] {
                    for name in entries.iter().rev() {
                        let child = join(&path, name);
                        if self.directory(&child) == folders {
                            parents.push((depth + 1, child))
                        }
                    }
                }
            }
        }
        if !search.is_empty() {
            let mut last = None;
            rows.reverse();
            rows.retain(|r| {
                if r.open.is_none()
                    || last.is_some_and(|depth| depth > r.depth)
                    || r.title.to_lowercase().contains(&search)
                {
                    last = Some(r.depth);
                    true
                } else {
                    false
                }
            });
            rows.reverse();
        }
        Tree::from_rows(rows)
    }
}
pub fn join(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_an_invalid_path_before_adding_any_folders() {
        let mut index = FileIndex::default();
        assert_eq!(index.add("music/../bad"), Err(InvalidPath));
        assert!(!index.directory("music"));
        assert_eq!(index.add("music/track.wav"), Ok(()));
        assert!(index.directory("music"));
    }
    #[test]
    fn filters_keep_ancestors_and_distinguish_same_named_leaves() {
        let files = FileIndex::new([
            "a/b/loop.wav",
            "other/loop.wav",
            "a/loop.png",
            "a/.loop.wav",
            "empty/",
            "../invalid",
        ]);
        let open = BTreeSet::new();
        let t = files.tree(
            "",
            &open,
            FileFilter {
                search: "Loop",
                extensions: &["WAV"],
                hidden: false,
            },
        );
        assert_eq!(
            t.visible().map(String::as_str).collect::<Vec<_>>(),
            ["a", "a/b", "a/b/loop.wav", "other", "other/loop.wav"]
        );
        assert_eq!(
            files
                .tree("", &open, FileFilter::default())
                .visible()
                .count(),
            3
        );
        assert!(files.directory("empty"));
    }
}

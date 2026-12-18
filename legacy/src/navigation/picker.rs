use super::Action;
use std::collections::BTreeSet;

/// Only describes the host request. The library never opens or writes a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FileMode {
    #[default]
    Open,
    Multiple,
    Directory,
    Save,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileRequest {
    Open(Vec<String>),
    Directory(String),
    Save(String),
}

#[derive(Default)]
pub struct FilePicker {
    mode: FileMode,
    expanded: BTreeSet<String>,
    preview: Option<String>,
    folder: String,
    name: String,
    selected: BTreeSet<String>,
}
impl FilePicker {
    pub fn expanded(&self) -> &BTreeSet<String> {
        &self.expanded
    }
    pub fn expanded_mut(&mut self) -> &mut BTreeSet<String> {
        &mut self.expanded
    }
    pub fn preview(&self) -> Option<&str> {
        self.preview.as_deref()
    }
    pub fn folder(&self) -> &str {
        &self.folder
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
    pub fn mode(&self) -> FileMode {
        self.mode
    }
    pub fn set_mode(&mut self, mode: FileMode) {
        self.mode = mode;
        self.selected.clear();
        if let Some(path) = &self.preview {
            self.selected.insert(path.clone());
        }
    }
    pub fn selection(&self) -> &BTreeSet<String> {
        &self.selected
    }
    pub fn handle(&mut self, event: Action<String>) -> Option<FileRequest> {
        let activate = matches!(event, Action::Activate(_));
        match event {
            Action::Disclose(path, open) => {
                if open {
                    self.expanded.insert(path.clone());
                } else {
                    self.expanded.remove(&path);
                }
                self.folder = path;
                self.preview = None;
            }
            Action::Select(path) | Action::Activate(path) => {
                let (parent, name) = path.rsplit_once('/').unwrap_or(("", &path));
                self.folder = parent.to_owned();
                self.name = name.to_owned();
                if self.mode != FileMode::Multiple {
                    self.selected.clear()
                }
                if !self.selected.insert(path.clone()) && !activate {
                    self.selected.remove(&path);
                }
                self.preview = Some(path);
                if activate && self.mode == FileMode::Open {
                    return self.submit();
                }
            }
        }
        None
    }
    pub fn submit(&self) -> Option<FileRequest> {
        Some(match self.mode {
            FileMode::Directory => FileRequest::Directory(self.folder.clone()),
            FileMode::Open => FileRequest::Open(vec![self.preview.clone()?]),
            FileMode::Multiple if !self.selected.is_empty() => {
                FileRequest::Open(self.selected.iter().cloned().collect())
            }
            FileMode::Save => {
                let name = self.name.trim();
                if matches!(name, "" | "." | "..") || name.contains(['/', '\\', '\0']) {
                    return None;
                }
                FileRequest::Save(super::files::join(&self.folder, name))
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choose_several_then_request_a_save_without_mutating_files() {
        let mut p = FilePicker::default();
        p.set_mode(FileMode::Multiple);
        for name in ["a/f.wav", "b/f.wav", "a/f.wav"] {
            p.handle(Action::Select(name.into()));
        }
        assert_eq!(p.submit(), Some(FileRequest::Open(vec!["b/f.wav".into()])));
        p.set_mode(FileMode::Directory);
        assert_eq!(p.submit(), Some(FileRequest::Directory("a".into())));
        p.set_mode(FileMode::Save);
        p.name = "new.wav".into();
        assert_eq!(p.submit(), Some(FileRequest::Save("a/new.wav".into())));
        p.name = "../bad".into();
        assert_eq!(p.submit(), None);
    }
}

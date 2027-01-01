//! System file pickers. Desktop uses `rfd`; phones have no picker wired yet, so a
//! pick returns nothing and the rest of the app carries on.

use std::path::{Path, PathBuf};

/// A file or folder picker, matching the handful of `rfd::FileDialog` calls the UI makes.
#[derive(Default)]
pub struct FileDialog {
    title: Option<String>,
    file_name: Option<String>,
    directory: Option<PathBuf>,
    filters: Vec<(String, Vec<String>)>,
}

impl FileDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
        self.file_name = Some(name.into());
        self
    }

    pub fn set_directory(mut self, directory: impl AsRef<Path>) -> Self {
        self.directory = Some(directory.as_ref().to_path_buf());
        self
    }

    pub fn add_filter(mut self, name: impl Into<String>, extensions: &[impl AsRef<str>]) -> Self {
        self.filters.push((name.into(), extensions.iter().map(|e| e.as_ref().to_owned()).collect()));
        self
    }

    pub fn pick_file(self) -> Option<PathBuf> {
        self.pick(Pick::File).and_then(|mut v| v.pop())
    }

    pub fn pick_files(self) -> Option<Vec<PathBuf>> {
        self.pick(Pick::Files)
    }

    pub fn pick_folder(self) -> Option<PathBuf> {
        self.pick(Pick::Folder).and_then(|mut v| v.pop())
    }

    pub fn save_file(self) -> Option<PathBuf> {
        self.pick(Pick::Save).and_then(|mut v| v.pop())
    }

    fn pick(self, kind: Pick) -> Option<Vec<PathBuf>> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let mut dialog = rfd::FileDialog::new();
            if let Some(title) = &self.title {
                dialog = dialog.set_title(title);
            }
            if let Some(name) = &self.file_name {
                dialog = dialog.set_file_name(name);
            }
            if let Some(dir) = &self.directory {
                dialog = dialog.set_directory(dir);
            }
            for (name, exts) in &self.filters {
                let refs: Vec<&str> = exts.iter().map(String::as_str).collect();
                dialog = dialog.add_filter(name, &refs);
            }
            match kind {
                Pick::File => dialog.pick_file().map(|p| vec![p]),
                Pick::Files => dialog.pick_files(),
                Pick::Folder => dialog.pick_folder().map(|p| vec![p]),
                Pick::Save => dialog.save_file().map(|p| vec![p]),
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (self, kind);
            None
        }
    }
}

enum Pick {
    File,
    Files,
    Folder,
    Save,
}

/// Startup error on desktop. Phones log instead: there is no `rfd` message box.
pub fn show_error(title: &str, description: &str) {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(title)
            .set_description(description)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        log::error!("{title}: {description}");
    }
}

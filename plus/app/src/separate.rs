// SPDX-License-Identifier: GPL-3.0-only

//! A page as an app of its own. The launcher shows what has a file here, so that file is the setting too.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{Own, Page};

/// Where the launcher looks.
pub fn data() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME").filter(|data| !data.is_empty());
    data.map_or_else(
        || {
            std::env::home_dir()
                .unwrap_or_default()
                .join(".local/share")
        },
        PathBuf::from,
    )
}

fn entry(data: &Path, own: &Own) -> PathBuf {
    data.join(format!("applications/{}.desktop", own.id))
}

pub fn is_on(data: &Path, own: &Own) -> bool {
    entry(data, own).exists()
}

pub fn set(data: &Path, page: &Page, on: bool) -> io::Result<()> {
    let Some(own) = &page.own else {
        return Ok(());
    };
    let entry = entry(data, own);
    let icons = data.join("icons/hicolor/scalable/apps");
    let icon = icons.join(format!("{}.svg", own.id));
    if !on {
        for file in [entry, icon] {
            match fs::remove_file(file) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
                _ => {}
            }
        }
        return Ok(());
    }
    // The name of the running file gets an addition when an update replaced it.
    let program = std::env::current_exe()?.with_file_name("kosmic");
    fs::create_dir_all(&icons)?;
    fs::write(&icon, own.logo)?;
    fs::create_dir_all(data.join("applications"))?;
    // With its whole path, the icon is there right away. The dock looks for new names only when it starts.
    fs::write(
        entry,
        format!(
            "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec=\"{}\" {}\nIcon={}\n\
             Categories=Settings;DesktopSettings;\nStartupWMClass={}\n",
            page.title,
            own.about,
            program.display(),
            page.name,
            icon.display(),
            own.id,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PAGES, Part};

    #[test]
    fn a_page_can_be_an_app() {
        let data = std::env::temp_dir().join(format!("kosmic-separate-{}", std::process::id()));
        let pages = || {
            PAGES
                .iter()
                .filter_map(|page| Some((page, page.own.as_ref()?)))
        };
        assert_eq!(pages().count(), 2);
        for (page, own) in pages() {
            assert!(!is_on(&data, own));
            set(&data, page, true).unwrap();
            assert!(is_on(&data, own));
            let entry = data.join(format!("applications/{}.desktop", own.id));
            let entry = fs::read_to_string(entry).unwrap();
            let value = |key: &str| {
                let line = entry.lines().find_map(|line| line.strip_prefix(key));
                line.unwrap_or_else(|| panic!("no {key} in {entry}"))
            };
            assert_eq!(value("Name="), page.title);
            assert_eq!(value("StartupWMClass="), own.id);
            let program = std::env::current_exe().unwrap().with_file_name("kosmic");
            let exec = format!("\"{}\" {}", program.display(), page.name);
            assert_eq!(value("Exec="), exec);
            assert_eq!(fs::read(value("Icon=")).unwrap(), own.logo);
        }
        for (page, own) in pages() {
            set(&data, page, false).unwrap();
            assert!(!is_on(&data, own));
            set(&data, page, false).unwrap(); // someone else was faster
        }
        for folder in ["applications", "icons/hicolor/scalable/apps"] {
            assert_eq!(fs::read_dir(data.join(folder)).unwrap().count(), 0);
        }
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn animations_are_only_in_kosmic() {
        let data = std::env::temp_dir().join(format!("kosmic-only-{}", std::process::id()));
        set(&data, &PAGES[Part::Animations as usize], true).unwrap();
        assert!(!data.exists());
    }
}

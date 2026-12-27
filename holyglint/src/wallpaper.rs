// SPDX-License-Identifier: GPL-3.0-only

//! The desktop's current wallpaper, small, for the preview.

use std::path::{Path, PathBuf};

use cosmic::{
    cosmic_config::{Config, ConfigGet},
    widget::image::Handle,
};
use serde::Deserialize;

/// Twice the size it has in the preview, so it stays sharp on scaled screens
const SIZE: (u32, u32) = (840, 472);

/// Part of cosmic-bg's `Source`. Plain colors and gradients are not read and leave the preview dark.
#[derive(Deserialize)]
enum Source {
    Path(PathBuf),
}

/// COSMIC notes here which picture each monitor shows right now, slideshows included.
// shortcut: takes the first monitor, find out which one the app is on if people with several ask
pub fn current() -> Option<PathBuf> {
    let state = Config::new_state("com.system76.CosmicBackground", 1).ok()?;
    let shown: Vec<(String, Source)> = state.get("wallpapers").ok()?;
    shown.into_iter().next().map(|(_, Source::Path(path))| path)
}

/// Loads the picture and cuts it to the preview's shape, like COSMIC's "Zoom" does.
/// Slow for big pictures, so call it outside the interface's thread.
pub fn load(path: &Path) -> Option<Handle> {
    let picture = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .resize_to_fill(SIZE.0, SIZE.1, image::imageops::FilterType::Triangle)
        .into_rgba8();
    Some(Handle::from_rgba(SIZE.0, SIZE.1, picture.into_raw()))
}

pub fn resized(picture: &Handle, [width, height]: [u32; 2]) -> Option<Handle> {
    let Handle::Rgba {
        width: old_width,
        height: old_height,
        pixels,
        ..
    } = picture
    else {
        return None;
    };
    let old: image::ImageBuffer<image::Rgba<u8>, _> =
        image::ImageBuffer::from_raw(*old_width, *old_height, &pixels[..])?;
    let filter = image::imageops::FilterType::Triangle;
    let new = image::imageops::resize(&old, width, height, filter);
    Some(Handle::from_rgba(width, height, new.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_pictures_fit_and_broken_ones_are_skipped() {
        let folder = std::env::temp_dir().join(format!("holyglint-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // the ending is wrong on purpose, wallpapers from the web often are
        let tall = folder.join("tall.jpg");
        image::RgbImage::new(30, 200)
            .save_with_format(&tall, image::ImageFormat::Png)
            .unwrap();
        let broken = folder.join("broken.png");
        std::fs::write(&broken, "not a picture").unwrap();

        let loaded = load(&tall);
        let small = resized(loaded.as_ref().unwrap(), [301, 169]);
        let failed = [
            load(&broken),
            load(&folder.join("missing.png")),
            load(&folder),
        ];
        std::fs::remove_dir_all(&folder).unwrap();

        assert!(
            matches!(loaded, Some(Handle::Rgba { width, height, .. }) if (width, height) == SIZE)
        );
        assert!(failed.iter().all(Option::is_none));
        assert!(
            matches!(small, Some(Handle::Rgba { width: 301, height: 169, pixels, .. }) if pixels.len() == 301 * 169 * 4)
        );
    }
}

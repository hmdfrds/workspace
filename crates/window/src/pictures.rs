//! Pictures in a text (R1): `![what it shows](picture:3)` shows picture 3 of the workspace.
//!
//! A picture from the web is never loaded. The text may come from an AI that copied it from anywhere, and the address
//! of a picture can carry away what that AI has read.
//!
//! Proof: `tests/window.rs` shows one; the tests below cover what a paste contains.

use crate::backend::ask;
use gpui_kit::*;
use std::{collections::HashMap, io::Cursor, path::Path, sync::Arc};
use workspace_api::{
    Refusal,
    pictures::{AddPicture, Bytes, Format, GetPicture, LARGEST, SCHEME},
};

/// The pictures that were shown since the window opened. They never change, so each is read once.
#[derive(Default)]
struct Shown(HashMap<u32, Found>);

enum Found {
    OnItsWay,
    Here(Arc<Image>),
    Missing(SharedString),
}

impl Global for Shown {}

/// Where the picture at an address in a text comes from.
pub fn source(address: &SharedUri) -> ImageSource {
    let id = address.strip_prefix(SCHEME).and_then(|id| id.parse().ok());
    ImageSource::from(move |window: &mut Window, cx: &mut App| match id {
        Some(id) => show(id, window, cx),
        None => Some(Err(ImageCacheError::Asset("Pictures from the web are not loaded.".into()))),
    })
}

/// `None` while it is on its way. The window is drawn again when it is there.
fn show(id: u32, window: &mut Window, cx: &mut App) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
    match cx.default_global::<Shown>().0.get(&id) {
        Some(Found::Here(image)) => return image.clone().use_render_image(window, cx).map(Ok),
        Some(Found::Missing(why)) => return Some(Err(ImageCacheError::Asset(why.clone()))),
        Some(Found::OnItsWay) => return None,
        None => {}
    }
    cx.default_global::<Shown>().0.insert(id, Found::OnItsWay);
    let answer = ask(&GetPicture { id }, cx);
    window
        .spawn(cx, async move |cx| {
            let found = match answer.await {
                Ok(Bytes(data)) => match Format::of(&data) {
                    Some(format) => Found::Here(Arc::new(Image::from_bytes(drawn_as(format), data))),
                    None => Found::Missing("This is not a picture.".into()),
                },
                Err(refusal) => Found::Missing(refusal.text.into()),
            };
            let _ = cx.update(|window, cx| {
                cx.default_global::<Shown>().0.insert(id, found);
                window.refresh();
            });
        })
        .detach();
    None
}

fn drawn_as(format: Format) -> ImageFormat {
    match format {
        Format::Png => ImageFormat::Png,
        Format::Jpeg => ImageFormat::Jpeg,
        Format::Gif => ImageFormat::Gif,
        Format::Webp => ImageFormat::Webp,
    }
}

/// A picture that was pasted or chosen, with the words that describe it.
#[derive(Debug, PartialEq, Eq)]
pub struct New {
    pub shows: String,
    pub data: Vec<u8>,
}

impl New {
    /// `None` for a file that is no picture or cannot be read.
    #[expect(clippy::disallowed_methods, reason = "a file Firda chose or dropped on this computer")]
    pub fn from_file(path: &Path) -> Option<Self> {
        let size = std::fs::metadata(path).ok()?.len();
        // One byte more is enough for the store to say that it is too large.
        let is_sane = usize::try_from(size).is_ok_and(|size| size <= LARGEST + 1);
        let data = if is_sane { std::fs::read(path).ok()? } else { return None };
        Format::of(&data)?;
        let name = path.file_stem().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        // These would end the description early.
        Some(Self { shows: name.replace(['[', ']', '\\'], " "), data })
    }

    /// The pictures in a paste. Empty when it is text, which the editor then takes as usual.
    pub fn from_clipboard(item: &ClipboardItem) -> Vec<Self> {
        let is_text = item.entries().iter().any(|entry| matches!(entry, ClipboardEntry::String(_)));
        if is_text {
            return Vec::new();
        }
        let pictures = item.entries().iter().flat_map(|entry| match entry {
            ClipboardEntry::Image(image) => {
                let shows = "Picture".to_owned();
                as_png(image).map(|data| Self { shows, data }).into_iter().collect()
            }
            ClipboardEntry::ExternalPaths(paths) => {
                paths.paths().iter().filter_map(|path| Self::from_file(path)).collect::<Vec<_>>()
            }
            ClipboardEntry::String(_) => Vec::new(),
        });
        pictures.collect()
    }

    /// Keeps it. The answer is what to write into the text.
    pub fn keep(self, cx: &mut App) -> Task<Result<String, Refusal>> {
        let id = ask(&AddPicture { data: Bytes(self.data) }, cx);
        cx.background_spawn(async move { Ok(format!("![{}]({SCHEME}{})", self.shows, id.await?)) })
    }
}

/// Some programs on Windows copy a picture as a bitmap without compression: 33 MB for a large screen.
fn as_png(picture: &Image) -> Option<Vec<u8>> {
    if picture.format != ImageFormat::Bmp {
        return Some(picture.bytes.clone());
    }
    let bitmap = image::load_from_memory_with_format(&picture.bytes, image::ImageFormat::Bmp).ok()?;
    let mut png = Cursor::new(Vec::new());
    bitmap.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(png.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    // gpui brings a `test` of its own, for tests with a window.
    use std::prelude::v1::test;

    fn bitmap() -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image::RgbImage::new(40, 30).write_to(&mut bytes, image::ImageFormat::Bmp).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn a_pasted_screenshot_is_a_picture_and_text_is_not() {
        let screenshot = ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Bmp, bitmap()));
        let found = New::from_clipboard(&screenshot);
        assert_eq!(found.len(), 1);
        assert_eq!(Format::of(&found[0].data), Some(Format::Png), "it is kept compressed");
        assert!(New::from_clipboard(&ClipboardItem::new_string("text".to_owned())).is_empty());
    }

    #[test]
    #[expect(clippy::disallowed_methods, reason = "files of the test")]
    fn a_file_is_a_picture_by_its_content() {
        let folder = tempfile::tempdir().unwrap();
        let (real, fake) = (folder.path().join("Login [new].png"), folder.path().join("fake.png"));
        std::fs::write(&real, b"\x89PNG\r\n\x1a\n").unwrap();
        std::fs::write(&fake, "hello").unwrap();
        assert_eq!(New::from_file(&real).unwrap().shows, "Login  new ");
        assert_eq!(New::from_file(&fake), None);
        assert_eq!(New::from_file(&folder.path().join("missing.png")), None);
    }
}

//! Pictures in a text (R1). `![what it shows](picture:3)` names one; the picture itself is kept in the workspace, so
//! it is in every backup and on every computer that opens the file.
//!
//! An AI can look at a picture, and only Firda adds one.

use crate::call::{Access, Call};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What the address of a picture in a text starts with.
pub const SCHEME: &str = "picture:";

/// In bytes. A whole large screen as PNG takes 1 to 5 MB, and every daily copy of the workspace has all pictures.
pub const LARGEST: usize = 10 * 1024 * 1024;

/// Bytes as base64, because the requests are lines of JSON.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct Bytes(pub Vec<u8>);

impl From<Bytes> for String {
    fn from(bytes: Bytes) -> Self {
        STANDARD.encode(bytes.0)
    }
}

impl TryFrom<String> for Bytes {
    type Error = base64::DecodeError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        STANDARD.decode(text).map(Self)
    }
}

/// Every one of these can be shown by the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Gif,
    Webp,
}

impl Format {
    /// Its name on the web, which a model asks for.
    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
        }
    }

    /// By the first bytes, which every file of a format has. A file name can say anything.
    pub fn of(bytes: &[u8]) -> Option<Self> {
        match bytes {
            [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => Some(Self::Png),
            [0xff, 0xd8, 0xff, ..] => Some(Self::Jpeg),
            [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some(Self::Gif),
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(Self::Webp),
            _ => None,
        }
    }
}

/// Keeps a picture and answers with its number. The same picture again gets the number it has.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
pub struct AddPicture {
    pub data: Bytes,
}

impl Call for AddPicture {
    type Reply = u32;
    const NAME: &'static str = "add_picture";
    const ACCESS: Access = Access::Owner;
    const ABOUT: &'static str = "Keeps a picture, so that a text can show it.";
}

#[derive(Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetPicture {
    pub id: u32,
}

impl Call for GetPicture {
    type Reply = Bytes;
    const NAME: &'static str = "get_picture";
    const ACCESS: Access = Access::Everyone;
    const ABOUT: &'static str = "Shows you a picture. A text that has one says so: ![what it shows](picture:3) is the \
        picture with the id 3.";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_travels_as_text() {
        let call = AddPicture { data: Bytes(vec![0, 1, 254, 255]) };
        let line = serde_json::to_string(&call).unwrap();
        assert_eq!(line, r#"{"data":"AAH+/w=="}"#);
        assert!(serde_json::from_str::<AddPicture>(&line).unwrap().data == call.data);
        assert!(serde_json::from_str::<AddPicture>(r#"{"data":"?"}"#).is_err());
    }

    #[test]
    fn a_format_is_known_by_its_first_bytes() {
        assert_eq!(Format::of(b"\x89PNG\r\n\x1a\nrest"), Some(Format::Png));
        assert_eq!(Format::of(b"RIFF\x01\x02\x03\x04WEBPVP8 "), Some(Format::Webp));
        assert_eq!(Format::of(b"<svg onload='x'>"), None);
        assert_eq!(Format::of(b""), None);
    }
}

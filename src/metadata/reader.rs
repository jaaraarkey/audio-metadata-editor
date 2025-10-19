use id3::{Tag, TagLike};
use std::error::Error;

pub fn read_metadata(file_path: &str) -> Result<(Option<String>, Option<String>, Option<String>), Box<dyn Error>> {
    let tag = Tag::read_from_path(file_path)?;

    let artist = tag.artist().map(|s| s.to_string());
    let album = tag.album().map(|s| s.to_string());
    let title = tag.title().map(|s| s.to_string());

    Ok((artist, album, title))
}
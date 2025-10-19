use id3::{Tag, TagLike};
use std::error::Error;

pub fn set_artist(file_path: &str, artist: &str) -> Result<(), Box<dyn Error>> {
    let mut tag = Tag::read_from_path(file_path)?;
    tag.set_artist(artist);
    tag.write_to_path(file_path, id3::Version::Id3v24)?;
    Ok(())
}

pub fn remove_source_urls(file_path: &str) -> Result<(), Box<dyn Error>> {
    let mut tag = Tag::read_from_path(file_path)?;

    let url_frames = vec![
        "WXXX",
        "WOAS",
        "WOAR",
        "WORS",
        "WPAY",
        "WPUB",
    ];

    for frame_id in &url_frames {
        tag.remove(frame_id);
    }

    let frames_to_check: Vec<String> = tag.frames()
        .filter_map(|frame| {
            let content = format!("{:?}", frame.content());
            if content.to_lowercase().contains("source") || 
               content.to_lowercase().contains("url") {
                Some(frame.id().to_string())
            } else {
                None
            }
        })
        .collect();

    for frame_id in frames_to_check {
        tag.remove(&frame_id);
    }

    tag.write_to_path(file_path, id3::Version::Id3v24)?;
    Ok(())
}
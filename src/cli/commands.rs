use audiotags::Tag as AudioTag;
use id3::{Tag, TagLike};
use rfd::FileDialog;
use std::io::{self, Write};
use std::path::PathBuf;

/// Detect audio file format based on extension
fn get_file_format(file_path: &str) -> AudioFormat {
    let path = std::path::Path::new(file_path);
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("mp3") => AudioFormat::Mp3,
        Some("wav") => AudioFormat::Wav,
        Some("flac") => AudioFormat::Flac,
        Some("m4a") | Some("mp4") => AudioFormat::M4a,
        Some("ogg") => AudioFormat::Ogg,
        _ => AudioFormat::Unknown,
    }
}

#[derive(Debug, PartialEq)]
enum AudioFormat {
    Mp3,
    Wav,
    Flac,
    M4a,
    Ogg,
    Unknown,
}

pub fn show_artist_and_source_url(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let format = get_file_format(file_path);

    println!("🎵 File: {}", file_path);
    println!("📁 Format: {:?}", format);

    match format {
        AudioFormat::Mp3 => show_mp3_metadata(file_path),
        AudioFormat::Wav | AudioFormat::Flac | AudioFormat::M4a | AudioFormat::Ogg => {
            show_generic_metadata(file_path)
        }
        AudioFormat::Unknown => {
            // Try both approaches
            match show_mp3_metadata(file_path) {
                Ok(_) => Ok(()),
                Err(_) => show_generic_metadata(file_path),
            }
        }
    }
}

fn show_mp3_metadata(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let tag = Tag::read_from_path(file_path)?;
    println!("Artist: {:?}", tag.artist());

    // Look for Source URL in various possible frames
    println!("\n=== Source URL Search ===");
    let mut found_source = false;

    // Show ALL frames for debugging
    println!("🔍 All metadata frames:");
    for frame in tag.frames() {
        let frame_id = frame.id();
        let content = format!("{:?}", frame.content());
        // Truncate very long content (like image data) for readability
        let display_content = if content.len() > 200 {
            format!("{}...", &content[..200])
        } else {
            content.clone()
        };
        println!("  {}: {}", frame_id, display_content);

        // Check for URL-related frames or frames containing "source" or "suno"
        // But only if they contain actual content (not empty)
        let has_content = match frame.content() {
            id3::Content::Link(url) => !url.is_empty(),
            id3::Content::Text(text) => !text.is_empty(),
            id3::Content::ExtendedText(ext_text) => {
                !ext_text.value.is_empty() || !ext_text.description.is_empty()
            }
            id3::Content::Comment(comment) => !comment.text.is_empty(),
            _ => true, // Other content types, assume they have content if they exist
        };

        // Only flag as problematic source if it contains suno.com specifically
        // Don't flag jaar.io URLs or generic "Source URL" descriptions as problematic
        if has_content
            && (content.to_lowercase().contains("suno.com") ||
                (content.to_lowercase().contains("suno") && !content.to_lowercase().contains("jaar.io"))
            ) {
            println!("🔗 FOUND SOURCE INFO - {}: {}", frame_id, content);
            found_source = true;
        }
    }

    // Additional comprehensive scan for any "suno" references
    println!("\n🔍 Deep scan for any 'suno' references:");
    let mut deep_suno_found = false;
    for frame in tag.frames() {
        let content_debug = format!("{:?}", frame.content()).to_lowercase();
        if content_debug.contains("suno") && !content_debug.contains("jaar.io") {
            println!("  ⚠️  'suno' found in {}: {}", frame.id(), 
                if content_debug.len() > 300 { 
                    format!("{}...", &content_debug[..300]) 
                } else { 
                    content_debug 
                }
            );
            deep_suno_found = true;
        }
    }
    if !deep_suno_found {
        println!("  ✅ No 'suno' references found in any frames");
    }

    if !found_source {
        println!("No Source URL found");
    }

    // Cross-check with audiotags crate to see if it finds different metadata
    println!("\n🔍 Cross-checking with audiotags crate...");
    match AudioTag::new().read_from_path(file_path) {
        Ok(audiotag) => {
            let fields_to_check = vec![
                ("Title", audiotag.title().map(|s| s.to_string())),
                ("Artist", audiotag.artist().map(|s| s.to_string())),
                ("Album", audiotag.album_title().map(|s| s.to_string())),
                ("Album Artist", audiotag.album_artist().map(|s| s.to_string())),
                ("Comment", audiotag.comment().map(|s| s.to_string())),
                ("Genre", audiotag.genre().map(|s| s.to_string())),
                ("Composer", audiotag.composer().map(|s| s.to_string())),
            ];

            let mut audiotags_suno_found = false;
            for (field_name, field_value) in fields_to_check {
                if let Some(value) = field_value {
                    if value.to_lowercase().contains("suno") && !value.to_lowercase().contains("jaar.io") {
                        println!("  ⚠️  'suno' found in {} via audiotags: {}", field_name, value);
                        audiotags_suno_found = true;
                    }
                }
            }
            
            if !audiotags_suno_found {
                println!("  ✅ No 'suno' references found via audiotags crate either");
            }
        }
        Err(e) => {
            println!("  ℹ️  audiotags crate could not read file: {}", e);
        }
    }

    Ok(())
}

fn show_generic_metadata(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    match AudioTag::new().read_from_path(file_path) {
        Ok(tag) => {
            println!("Artist: {:?}", tag.artist());
            println!("Album: {:?}", tag.album_title());
            println!("Title: {:?}", tag.title());

            println!("\n=== Source URL Search ===");
            // For non-MP3 formats, we have limited access to raw metadata
            // but we can check common fields

            let mut found_source = false;

            // Check if any text fields contain source URLs
            if let Some(album) = tag.album_title() {
                if album.to_lowercase().contains("suno") || album.to_lowercase().contains("source")
                {
                    println!("🔗 FOUND SOURCE INFO in Album: {}", album);
                    found_source = true;
                }
            }

            if let Some(comment) = tag.comment() {
                if comment.to_lowercase().contains("suno")
                    || comment.to_lowercase().contains("source")
                {
                    println!("🔗 FOUND SOURCE INFO in Comment: {}", comment);
                    found_source = true;
                }
            }

            if !found_source {
                println!("No Source URL found in standard fields");
            }

            Ok(())
        }
        Err(_) => {
            // If audiotags can't read the format, show limited info
            println!("Artist: Not available");
            println!("Album: Not available");
            println!("Title: Not available");

            println!("\n=== Source URL Search ===");
            println!("⚠️  Limited metadata support for this audio format");
            println!(
                "This file format may require specialized tools for complete metadata editing"
            );
            println!(
                "The program can still attempt to process it, but may not find all metadata fields"
            );

            Ok(())
        }
    }
}

/// Replace suno.com references with jaar.io
fn replace_suno_with_jaar(text: &str) -> String {
    text.replace("suno.com", "jaar.io")
}

/// Remove cover art from audio file metadata
pub fn remove_cover_art(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!("🖼️ Removing cover art from: {}", file_path);
    
    let mut tag = Tag::read_from_path(file_path)?;
    
    // Count how many APIC frames we're removing
    let apic_count = tag.frames().filter(|f| f.id() == "APIC").count();
    
    if apic_count > 0 {
        // Remove all APIC (Attached Picture) frames
        tag.remove("APIC");
        
        // Save the changes
        tag.write_to_path(file_path, id3::Version::Id3v24)?;
        
        println!("✅ Removed {} cover art frame(s)", apic_count);
    } else {
        println!("ℹ️ No cover art found to remove");
    }
    
    Ok(())
}

pub fn edit_artist_and_replace_suno_with_jaar(
    file_path: &str,
    new_artist: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let format = get_file_format(file_path);

    match format {
        AudioFormat::Mp3 => edit_mp3_metadata(file_path, new_artist),
        AudioFormat::Wav | AudioFormat::Flac | AudioFormat::M4a | AudioFormat::Ogg => {
            edit_generic_metadata(file_path, new_artist)
        }
        AudioFormat::Unknown => {
            // Try MP3 first, then generic
            match edit_mp3_metadata(file_path, new_artist) {
                Ok(_) => Ok(()),
                Err(_) => edit_generic_metadata(file_path, new_artist),
            }
        }
    }
}

pub fn edit_source_url(
    file_path: &str,
    new_source_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let format = get_file_format(file_path);

    match format {
        AudioFormat::Mp3 => edit_mp3_source_url(file_path, new_source_url),
        AudioFormat::Wav | AudioFormat::Flac | AudioFormat::M4a | AudioFormat::Ogg => {
            edit_generic_source_url(file_path, new_source_url)
        }
        AudioFormat::Unknown => {
            // Try MP3 first, then generic
            match edit_mp3_source_url(file_path, new_source_url) {
                Ok(_) => Ok(()),
                Err(_) => edit_generic_source_url(file_path, new_source_url),
            }
        }
    }
}

fn edit_mp3_metadata(file_path: &str, new_artist: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut tag = Tag::read_from_path(file_path)?;

    // Change artist
    println!(
        "📝 Changing artist from {:?} to '{}'",
        tag.artist(),
        new_artist
    );
    tag.set_artist(new_artist);

    // Replace Source URL frames with jaar.io
    println!("� Replacing suno.com URLs with jaar.io...");

    // Show all frame IDs before removal
    let frame_ids: Vec<String> = tag.frames().map(|f| f.id().to_string()).collect();
    println!("🔍 Current frames: {}", frame_ids.join(", "));

    // Common URL frame types and other source-related frames
    let url_frames = vec![
        "WXXX", // User defined URL link frame
        "WOAS", // Official audio source webpage
        "WOAR", // Official artist/performer webpage
        "WORS", // Official Internet radio station homepage
        "WPAY", // Payment
        "WPUB", // Publishers official webpage
        "COMM", // Comments (might contain source info)
        "TXXX", // User defined text information (might contain source)
        "TPOS", // Part of set (sometimes misused for source)
        "TPUB", // Publisher
        "TCOP", // Copyright
        "TENC", // Encoded by
        "TSRC", // International Standard Recording Code
    ];

    let mut cleared_count = 0;

    // Replace suno.com with jaar.io in URL frames
    let frames_to_replace: Vec<(String, id3::Content)> = url_frames
        .iter()
        .filter_map(|frame_id| {
            if let Some(frame) = tag.get(frame_id) {
                let content = frame.content();
                let should_replace = match content {
                    id3::Content::Link(url) => url.contains("suno.com"),
                    id3::Content::ExtendedText(ext_text) => {
                        ext_text.value.contains("suno.com") || ext_text.description.contains("suno.com")
                    }
                    id3::Content::Comment(comment) => comment.text.contains("suno.com"),
                    id3::Content::Text(text) => text.contains("suno.com"),
                    _ => false,
                };

                if should_replace {
                    Some((frame_id.to_string(), content.clone()))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect();

    for (frame_id, content) in frames_to_replace {
        println!("  ➜ Replacing suno.com with jaar.io in frame: {}", frame_id);
        tag.remove(&frame_id);

        // Add frame with jaar.io replacement based on type
        match frame_id.as_str() {
            "WOAS" | "WOAR" | "WORS" | "WPAY" | "WPUB" => {
                // Standard URL frames
                if let id3::Content::Link(url) = content {
                    let new_url = replace_suno_with_jaar(&url);
                    use id3::{Content, Frame};
                    let new_frame = Frame::with_content(&frame_id, Content::Link(new_url));
                    tag.add_frame(new_frame);
                }
            }
            "TXXX" => {
                // Extended text frames
                if let id3::Content::ExtendedText(ext_text) = content {
                    let new_value = replace_suno_with_jaar(&ext_text.value);
                    let new_description = replace_suno_with_jaar(&ext_text.description);
                    use id3::frame::{Content, ExtendedText};
                    use id3::Frame;
                    let new_frame = Frame::with_content(
                        "TXXX",
                        Content::ExtendedText(ExtendedText {
                            description: new_description,
                            value: new_value,
                        }),
                    );
                    tag.add_frame(new_frame);
                }
            }
            "COMM" => {
                // Comment frames
                if let id3::Content::Comment(comment) = content {
                    let new_text = replace_suno_with_jaar(&comment.text);
                    use id3::frame::{Comment, Content};
                    use id3::Frame;
                    let new_frame = Frame::with_content(
                        "COMM",
                        Content::Comment(Comment {
                            lang: comment.lang.clone(),
                            description: comment.description.clone(),
                            text: new_text,
                        }),
                    );
                    tag.add_frame(new_frame);
                }
            }
            _ => {
                // Other text frames
                if let id3::Content::Text(text) = content {
                    let new_text = replace_suno_with_jaar(&text);
                    use id3::{Content, Frame};
                    let new_frame = Frame::with_content(&frame_id, Content::Text(new_text));
                    tag.add_frame(new_frame);
                }
            }
        }
        cleared_count += 1;
    }

    // No additional aggressive clearing needed since we've already replaced suno.com with jaar.io

    println!("� Replaced {} URL-related frames total", cleared_count);

    // Additional pass: Replace any remaining suno.com references with jaar.io in text fields
    println!("🔄 Replacing any remaining suno.com references with jaar.io...");
    let mut cleaned_text_count = 0;

    // Check for remaining suno references in text-based frames that weren't handled above
    let remaining_frames_to_clean: Vec<(String, id3::Content)> = tag
        .frames()
        .filter_map(|frame| {
            let content = frame.content();
            let has_suno = match content {
                id3::Content::Text(text) => text.to_lowercase().contains("suno") && !text.to_lowercase().contains("jaar.io"),
                id3::Content::ExtendedText(ext_text) => {
                    (ext_text.value.to_lowercase().contains("suno") || ext_text.description.to_lowercase().contains("suno")) 
                    && !ext_text.value.to_lowercase().contains("jaar.io")
                }
                id3::Content::Comment(comment) => {
                    comment.text.to_lowercase().contains("suno") && !comment.text.to_lowercase().contains("jaar.io")
                }
                _ => false,
            };

            if has_suno {
                Some((frame.id().to_string(), content.clone()))
            } else {
                None
            }
        })
        .collect();

    for (frame_id, content) in remaining_frames_to_clean {
        println!("  ➜ Replacing suno.com with jaar.io in text frame: {}", frame_id);
        tag.remove(&frame_id);

        // Re-add the frame with proper content type and cleaned data
        match content {
            id3::Content::Text(text) => {
                let clean_text = replace_suno_with_jaar(&text);
                use id3::{Content, Frame};
                let clean_frame = Frame::with_content(&frame_id, Content::Text(clean_text));
                tag.add_frame(clean_frame);
            }
            id3::Content::ExtendedText(ext_text) => {
                let clean_value = replace_suno_with_jaar(&ext_text.value);
                let clean_description = replace_suno_with_jaar(&ext_text.description);
                use id3::frame::{Content, ExtendedText};
                use id3::Frame;
                let clean_frame = Frame::with_content(
                    &frame_id,
                    Content::ExtendedText(ExtendedText {
                        description: clean_description,
                        value: clean_value,
                    }),
                );
                tag.add_frame(clean_frame);
            }
            id3::Content::Comment(comment) => {
                let clean_text = replace_suno_with_jaar(&comment.text);
                use id3::frame::{Comment, Content};
                use id3::Frame;
                let clean_frame = Frame::with_content(
                    &frame_id,
                    Content::Comment(Comment {
                        lang: comment.lang.clone(),
                        description: comment.description.clone(),
                        text: clean_text,
                    }),
                );
                tag.add_frame(clean_frame);
            }
            _ => {} // Skip other content types
        }
        cleaned_text_count += 1;
    }

    if cleaned_text_count > 0 {
        println!(
            "🔄 Replaced suno.com with jaar.io in {} text fields",
            cleaned_text_count
        );
    }

    // Save changes
    tag.write_to_path(file_path, id3::Version::Id3v24)?;
    println!("✅ Changes saved to: {}", file_path);

    Ok(())
}

fn edit_generic_metadata(
    file_path: &str,
    new_artist: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match AudioTag::new().read_from_path(file_path) {
        Ok(mut tag) => {
            // Change artist
            println!(
                "📝 Changing artist from {:?} to '{}'",
                tag.artist(),
                new_artist
            );
            tag.set_artist(new_artist);

            // For non-MP3 formats, we have limited ability to clean source URLs
            // We can clear common fields that might contain source info
            println!("🗑️ Cleaning source URL from standard fields...");

            let mut cleaned_count = 0;

            // Clear album field if it contains source info
            if let Some(album) = tag.album_title() {
                if album.to_lowercase().contains("suno") || album.to_lowercase().contains("source")
                {
                    println!("  ➜ Clearing source info from album field");
                    tag.set_album_title("");
                    cleaned_count += 1;
                }
            }

            // Clear comment field if it contains source info
            if let Some(comment) = tag.comment() {
                if comment.to_lowercase().contains("suno")
                    || comment.to_lowercase().contains("source")
                {
                    println!("  ➜ Clearing source info from comment field");
                    tag.set_comment("".to_string());
                    cleaned_count += 1;
                }
            }

            println!("🗑️ Cleared {} fields total", cleaned_count);

            // Save changes
            tag.write_to_path(file_path)?;
            println!("✅ Changes saved to: {}", file_path);

            Ok(())
        }
        Err(e) => {
            println!("⚠️  Cannot edit this file format: {}", e);
            println!("🚫 WAV files have limited metadata support in this tool");
            println!("💡 For WAV metadata editing, consider using:");
            println!("   • Dedicated audio editing software (Audacity, etc.)");
            println!("   • Specialized metadata tools");
            println!("   • Converting to MP3/FLAC format first");
            println!("✅ This tool works best with: MP3, FLAC, M4A, OGG formats");
            Ok(())
        }
    }
}

fn edit_mp3_source_url(
    file_path: &str,
    new_source_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut tag = Tag::read_from_path(file_path)?;

    println!("🔗 Setting source URL to: '{}'", new_source_url);

    // Remove existing source URL frames first
    let url_frames = vec![
        "WXXX", // User defined URL link frame
        "WOAS", // Official audio source webpage
        "WOAR", // Official artist/performer webpage
        "WORS", // Official Internet radio station homepage
    ];

    for frame_id in &url_frames {
        tag.remove(frame_id);
    }

    // Add the new source URL as a user-defined URL link frame
    if !new_source_url.is_empty() {
        use id3::frame::ExtendedText;
        use id3::{Content, Frame};

        // For TXXX frames, we use ExtendedText for description + value
        let extended_text = ExtendedText {
            description: "Source URL".to_string(),
            value: new_source_url.to_string(),
        };
        let url_frame = Frame::with_content("TXXX", Content::ExtendedText(extended_text));
        tag.add_frame(url_frame);

        // Also add as a standard web link if it's a valid URL
        if new_source_url.starts_with("http") {
            let link_frame = Frame::with_content("WOAS", Content::Link(new_source_url.to_string()));
            tag.add_frame(link_frame);
            println!("✅ Added source URL to TXXX and WOAS frames");
        } else {
            println!("✅ Added source URL to TXXX frame");
        }
    } else {
        println!("✅ Removed all source URL frames");
    }

    // Save changes
    tag.write_to_path(file_path, id3::Version::Id3v24)?;
    println!("✅ Changes saved to: {}", file_path);

    Ok(())
}

fn edit_generic_source_url(
    file_path: &str,
    new_source_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match AudioTag::new().read_from_path(file_path) {
        Ok(mut tag) => {
            println!(
                "🔗 Setting source URL in comment field: '{}'",
                new_source_url
            );

            // For non-MP3 formats, we can store source URL in the comment field
            if !new_source_url.is_empty() {
                let comment = format!("Source: {}", new_source_url);
                tag.set_comment(comment);
                println!("✅ Added source URL to comment field");
            } else {
                tag.set_comment("".to_string());
                println!("✅ Cleared comment field");
            }

            // Save changes
            tag.write_to_path(file_path)?;
            println!("✅ Changes saved to: {}", file_path);

            Ok(())
        }
        Err(e) => {
            println!("⚠️  Cannot edit this file format: {}", e);
            println!("🚫 WAV files have limited metadata support in this tool");
            println!("💡 For WAV metadata editing, consider using:");
            println!("   • Dedicated audio editing software (Audacity, etc.)");
            println!("   • Specialized metadata tools");
            println!("   • Converting to MP3/FLAC format first");
            println!("✅ This tool works best with: MP3, FLAC, M4A, OGG formats");
            Ok(())
        }
    }
}

/// Opens a file dialog to select an audio file
pub fn select_audio_file() -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Supported Audio Files", &["mp3", "flac", "m4a", "ogg"])
        .add_filter("MP3 Files", &["mp3"])
        .add_filter(
            "All Audio Files (inc. limited support)",
            &["mp3", "flac", "m4a", "ogg", "wav"],
        )
        .add_filter("All Files", &["*"])
        .set_title("Select Audio File for Metadata Editing")
        .pick_file()
}

/// Interactive mode for file selection and operations
pub fn interactive_mode() -> Result<(), Box<dyn std::error::Error>> {
    println!("🎵 Audio Metadata Editor - Interactive Mode");
    println!("==========================================");

    loop {
        println!("\nChoose an option:");
        println!("1. Browse for file using file dialog");
        println!("2. Enter file path manually");
        println!("3. Exit");

        print!("Enter your choice (1-3): ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim() {
            "1" => {
                println!("📁 Opening file dialog...");
                if let Some(file_path) = select_audio_file() {
                    handle_selected_file(&file_path.to_string_lossy())?;
                } else {
                    println!("❌ No file selected.");
                }
            }
            "2" => {
                print!("Enter the path to your audio file: ");
                io::stdout().flush()?;

                let mut file_path = String::new();
                io::stdin().read_line(&mut file_path)?;
                let file_path = file_path.trim();

                if !file_path.is_empty() {
                    handle_selected_file(file_path)?;
                } else {
                    println!("❌ Invalid file path.");
                }
            }
            "3" => {
                println!("👋 Goodbye!");
                break;
            }
            _ => {
                println!("❌ Invalid option. Please choose 1, 2, or 3.");
            }
        }
    }

    Ok(())
}

/// Handle operations on a selected file
fn handle_selected_file(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // First, show current metadata
    println!("\n📋 Current metadata:");
    if let Err(e) = show_artist_and_source_url(file_path) {
        println!("❌ Error reading file: {}", e);
        return Ok(());
    }

    loop {
        println!("\nWhat would you like to do?");
        println!("1. Change artist and replace suno.com with jaar.io");
        println!("2. Edit source URL only");
        println!("3. Remove cover art");
        println!("4. Just view metadata (done above)");
        println!("5. Select another file");

        print!("Enter your choice (1-5): ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim() {
            "1" => {
                print!("Enter the new artist name: ");
                io::stdout().flush()?;

                let mut new_artist = String::new();
                io::stdin().read_line(&mut new_artist)?;
                let new_artist = new_artist.trim();

                if !new_artist.is_empty() {
                    println!("\n🔄 Making changes...");
                    edit_artist_and_replace_suno_with_jaar(file_path, new_artist)?;

                    println!("\n📋 Updated metadata:");
                    show_artist_and_source_url(file_path)?;
                } else {
                    println!("❌ Artist name cannot be empty.");
                }
                break;
            }
            "2" => {
                print!("Enter the new source URL (or leave empty to remove): ");
                io::stdout().flush()?;

                let mut new_url = String::new();
                io::stdin().read_line(&mut new_url)?;
                let new_url = new_url.trim();

                println!("\n🔄 Setting source URL...");
                edit_source_url(file_path, new_url)?;

                println!("\n📋 Updated metadata:");
                show_artist_and_source_url(file_path)?;
                break;
            }
            "3" => {
                println!("\n🔄 Removing cover art...");
                remove_cover_art(file_path)?;

                println!("\n📋 Updated metadata:");
                show_artist_and_source_url(file_path)?;
                break;
            }
            "4" => {
                println!("✅ Metadata displayed above.");
                break;
            }
            "5" => {
                break;
            }
            _ => {
                println!("❌ Invalid option. Please choose 1, 2, 3, 4, or 5.");
            }
        }
    }

    Ok(())
}

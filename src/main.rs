use audio_metadata_editor::cli::commands::{
    edit_artist_and_replace_suno_with_jaar, edit_source_url, interactive_mode,
    show_artist_and_source_url, remove_cover_art,
};
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage:");
        println!(
            "  {} interactive                     - Interactive mode with file picker",
            args[0]
        );
        println!(
            "  {} show <file.mp3>                 - Show artist and source URL",
            args[0]
        );
        println!(
            "  {} edit <file.mp3> <new_artist>    - Change artist and replace suno.com with jaar.io",
            args[0]
        );
        println!(
            "  {} url <file.mp3> <new_url>        - Set source URL",
            args[0]
        );
        println!(
            "  {} remove-cover <file.mp3>         - Remove cover art",
            args[0]
        );
        return Ok(());
    }

    let command = &args[1];

    match command.as_str() {
        "interactive" => {
            interactive_mode()?;
        }
        "show" => {
            if args.len() < 3 {
                println!("Usage: {} show <file.mp3>", args[0]);
                return Ok(());
            }
            show_artist_and_source_url(&args[2])?;
        }
        "edit" => {
            if args.len() < 4 {
                println!("Usage: {} edit <file.mp3> <new_artist>", args[0]);
                return Ok(());
            }
            let file_path = &args[2];
            let new_artist = &args[3];

            // Show current state
            println!("📋 Current state:");
            show_artist_and_source_url(file_path)?;

            // Make changes
            println!("\n🔄 Making changes...");
            edit_artist_and_replace_suno_with_jaar(file_path, new_artist)?;

            // Show final state
            println!("\n📋 Final state:");
            show_artist_and_source_url(file_path)?;
        }
        "url" => {
            if args.len() < 4 {
                println!("Usage: {} url <file.mp3> <new_url>", args[0]);
                return Ok(());
            }
            let file_path = &args[2];
            let new_url = &args[3];

            // Show current state
            println!("📋 Current state:");
            show_artist_and_source_url(file_path)?;

            // Make changes
            println!("\n🔄 Setting source URL...");
            edit_source_url(file_path, new_url)?;

            // Show final state
            println!("\n📋 Final state:");
            show_artist_and_source_url(file_path)?;
        }
        "remove-cover" => {
            if args.len() < 3 {
                println!("Usage: {} remove-cover <file.mp3>", args[0]);
                return Ok(());
            }
            let file_path = &args[2];

            // Show current state
            println!("📋 Current state:");
            show_artist_and_source_url(file_path)?;

            // Remove cover art
            println!("\n🔄 Removing cover art...");
            remove_cover_art(file_path)?;

            // Show final state
            println!("\n📋 Final state:");
            show_artist_and_source_url(file_path)?;
        }
        _ => {
            println!("Unknown command: {}", command);
            println!("Use 'interactive', 'show', 'edit', 'url', or 'remove-cover'");
        }
    }

    Ok(())
}

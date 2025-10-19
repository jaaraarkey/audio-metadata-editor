# Audio Metadata Editor - Development Documentation

## Project Overview

Audio Metadata Editor is a Rust-based command-line application designed to read, display, and modify metadata in audio files. The tool specializes in detecting and replacing suno.com source URLs with jaar.io equivalents while providing comprehensive metadata management capabilities.

## Architecture

### Core Components

```
src/
├── main.rs              # Entry point and CLI argument parsing
├── lib.rs              # Library exports and module declarations
└── cli/
    ├── mod.rs          # CLI module declarations
    └── commands.rs     # Core functionality and interactive mode
```

### Key Dependencies

- **id3** (v1.16): Primary library for MP3 ID3v2 metadata manipulation
- **rfd** (v0.14): Cross-platform native file dialog for interactive mode
- **audiotags** (v0.5): Multi-format audio metadata support and validation

## Features Implementation

### 1. Interactive Mode (`interactive_mode()`)
- Native file dialog integration using `rfd` crate
- Menu-driven interface for file operations
- Real-time metadata display and editing

### 2. Metadata Display (`show_artist_and_source_url()`)
- Comprehensive frame enumeration and display
- Specialized source URL detection and flagging
- Cross-validation using multiple parsing libraries
- Deep content scanning for embedded references

### 3. Artist Editing with URL Replacement (`edit_artist_and_replace_suno_with_jaar()`)
- Targeted frame replacement preserving metadata structure
- Intelligent suno.com to jaar.io URL transformation
- Support for multiple frame types (WXXX, WOAS, WOAR, TXXX, COMM, etc.)
- Comprehensive logging of all modifications

### 4. Cover Art Management (`remove_cover_art()`)
- Complete APIC frame removal
- Useful for eliminating embedded source references in image metadata
- File integrity preservation during removal

### 5. Source URL Management (`edit_source_url()`)
- Direct URL field modification
- Support for setting, updating, or removing source URLs
- Validation and format preservation

## Metadata Processing Strategy

### Frame Types Processed

| Frame Type | Description | Processing |
|------------|-------------|------------|
| **WXXX** | User-defined URL links | Full content replacement |
| **WOAS** | Official audio source webpage | URL domain replacement |
| **WOAR** | Official artist webpage | URL domain replacement |
| **WORS** | Official radio station homepage | URL domain replacement |
| **WPAY** | Payment information | URL domain replacement |
| **WPUB** | Publisher webpage | URL domain replacement |
| **TXXX** | User-defined text | Content and description scanning |
| **COMM** | Comment frames | Text content replacement |
| **TPUB** | Publisher information | Text content replacement |
| **TENC** | Encoded by | Text content replacement |
| **TSRC** | Recording code | Text content replacement |
| **APIC** | Attached pictures | Optional complete removal |

### Replacement Logic

The core replacement function `replace_suno_with_jaar()` performs simple string replacement:
```rust
fn replace_suno_with_jaar(text: &str) -> String {
    text.replace("suno.com", "jaar.io")
}
```

This preserves:
- URL structure and parameters
- Protocol schemes (http/https)
- Path components and query strings
- Fragment identifiers

### Audio Format Support

| Format | Library Used | Read Support | Write Support | Notes |
|--------|-------------|--------------|---------------|--------|
| **MP3** | `id3` | ✅ Full | ✅ Full | Primary target, ID3v2.4 |
| **FLAC** | `audiotags` | ✅ Full | ✅ Good | Vorbis comments |
| **M4A** | `audiotags` | ✅ Full | ✅ Good | iTunes metadata |
| **OGG** | `audiotags` | ✅ Full | ✅ Good | Vorbis comments |
| **WAV** | `audiotags` | ⚠️ Limited | ❌ None | Minimal metadata |

## Command-Line Interface

### Available Commands

```bash
# Interactive mode with file browser
cargo run interactive

# Display current metadata and source URL status
cargo run show <file>

# Change artist and replace suno.com URLs with jaar.io
cargo run edit <file> <new_artist>

# Set or modify source URL directly
cargo run url <file> <new_url>

# Remove cover art completely
cargo run remove-cover <file>
```

### Error Handling

The application uses Rust's `Result<T, Box<dyn std::error::Error>>` pattern throughout for comprehensive error handling:

- File access errors (permissions, not found)
- Metadata parsing errors (corrupted files, unsupported formats)
- Write operation failures (read-only files, disk space)
- User input validation (invalid paths, empty strings)

## Testing Strategy

### Manual Testing Scenarios

1. **Format Compatibility**
   - Test with MP3, FLAC, M4A, OGG files
   - Verify WAV limitation handling
   - Test with files containing various metadata structures

2. **Source URL Detection**
   - Files with suno.com URLs in different frame types
   - Files with jaar.io URLs (should not be flagged as problematic)
   - Files with no source URLs
   - Files with complex metadata structures

3. **Edge Cases**
   - Empty metadata fields
   - Unicode characters in metadata
   - Very large files
   - Files with multiple source URL references
   - Corrupted or incomplete metadata

4. **Cross-Platform Testing**
   - File path handling on Windows, macOS, Linux
   - File dialog behavior across platforms
   - Unicode filename support

### Validation Methods

1. **Internal Validation**: Multiple library cross-check using `id3` and `audiotags`
2. **External Validation**: Testing with online metadata viewers (e.g., metadata2go.com)
3. **Audio Integrity**: Ensuring audio content remains unaffected
4. **Metadata Completeness**: Verifying all target frames are processed

## Performance Considerations

- **Memory Usage**: Metadata-only processing keeps memory footprint low
- **File I/O**: Single read/write cycle per operation minimizes disk access
- **Processing Speed**: Direct frame manipulation without full file rewrite
- **Scalability**: Suitable for batch processing of multiple files

## Security Considerations

- **File Validation**: Format checking before processing
- **Path Security**: Sanitized file path handling
- **Memory Safety**: Rust's ownership model prevents buffer overflows
- **Input Validation**: Metadata field validation before writing

## Future Enhancement Opportunities

1. **Batch Processing**: Multi-file operations
2. **Metadata Templates**: Predefined metadata sets
3. **Backup/Restore**: Automatic metadata backup before changes
4. **GUI Interface**: Graphical user interface for non-CLI users
5. **Plugin System**: Extensible processing for additional transformations
6. **Configuration Files**: User preferences and default settings

## Build and Distribution

### Local Development
```bash
cargo build          # Debug build
cargo build --release # Optimized build
cargo test           # Run tests
cargo fmt            # Format code
cargo clippy         # Lint checking
```

### Release Process
- Automated CI/CD through GitHub Actions
- Multi-platform builds (Linux, Windows, macOS)
- Automated security audits
- Version tagging and release asset generation

This documentation provides a comprehensive overview of the Audio Metadata Editor project architecture, implementation details, and development considerations.
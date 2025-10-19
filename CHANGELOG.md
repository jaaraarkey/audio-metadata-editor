# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2025-10-19

### Added
- Initial release of Audio Metadata Editor
- Interactive mode with file browser dialog
- Support for MP3, FLAC, M4A, and OGG audio formats
- Comprehensive metadata display with source URL detection
- Artist editing with automatic suno.com to jaar.io replacement
- Cover art removal functionality
- Command-line interface with multiple operation modes
- Deep scanning for source URL references in all metadata fields
- Cross-validation using multiple metadata parsing libraries

### Features
- `interactive` - Interactive file browser mode
- `show` - Display current metadata and source URLs
- `edit` - Change artist and replace suno.com URLs with jaar.io
- `url` - Set or modify source URLs
- `remove-cover` - Remove cover art from audio files

### Technical Details
- Uses `id3` crate for MP3 ID3v2 metadata manipulation
- Uses `audiotags` crate for multi-format support and cross-validation
- Uses `rfd` crate for native file dialog integration
- Comprehensive frame processing for URL-related metadata
- Preserves file integrity while cleaning metadata

### What Gets Processed
- Source URL frames (WXXX, WOAS, WOAR, WORS, WPAY, WPUB)
- Extended text frames (TXXX) with source information
- Comment fields (COMM) with source URLs
- Publisher and encoding information (TPUB, TENC, TSRC)
- Cover art frames (APIC) - optional removal
- All text fields containing suno.com references

### Replacement Logic
- Automatically replaces "suno.com" with "jaar.io" in URLs
- Preserves URL structure and parameters
- Maintains metadata field types and formatting
- Provides comprehensive logging of all changes
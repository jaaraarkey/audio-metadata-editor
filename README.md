# Audio Metadata Editor

This project is a command-line application for reading and editing metadata in audio files. It specializes in removing source URLs (particularly from suno.com) while allowing users to view and modify metadata such as artist, album, and title.

## Features

- **Interactive Mode**: File browser for easy audio file selection
- **Show Metadata**: Display current metadata and detect source URLs
- **Edit Metadata**: Change artist name and comprehensively remove source URLs
- **Cover Art Removal**: Remove cover art that may contain embedded source references
- **Comprehensive Source Detection**: Deep scan for source URLs in all metadata fields
- **Multi-format Support**: Works with MP3, FLAC, M4A, and OGG files

## Supported Audio Formats

| Format | Read Support | Edit Support | Notes |
|--------|-------------|-------------|--------|
| **MP3** | ✅ Full | ✅ Full | Complete ID3 metadata support |
| **FLAC** | ✅ Full | ✅ Good | Standard metadata fields |
| **M4A** | ✅ Full | ✅ Good | iTunes-compatible metadata |
| **OGG** | ✅ Full | ✅ Good | Vorbis comment support |
| **WAV** | ⚠️ Limited | ❌ None | WAV has minimal metadata support |

**Note**: WAV files have very limited metadata capabilities. For best results, convert WAV files to MP3 or FLAC format before editing metadata.

## Installation

To build and run the project, ensure you have Rust installed on your machine. You can install Rust by following the instructions at [rust-lang.org](https://www.rust-lang.org/).

Clone the repository and navigate to the project directory:

```bash
git clone <repository-url>
cd audio-metadata-editor
```

Then, build the project using Cargo:

```bash
cargo build
```

## Usage

The application supports four modes of operation:

### Interactive Mode (Recommended)

Launch the interactive file browser:

```bash
cargo run interactive
```

This opens a file dialog where you can browse and select audio files. The interactive mode provides options to:

1. **Change artist and replace suno.com with jaar.io** - Full metadata cleanup with URL replacement
2. **Edit source URL only** - Set, modify, or remove just the source URL
3. **Remove cover art** - Delete cover art that may contain embedded source references
4. **View metadata** - Display current metadata without changes
5. **Select another file** - Browse for a different audio file

### Show Metadata

To display the metadata of an audio file and check for source URLs:

```bash
cargo run show <audio_file>
```

Example:
```bash
cargo run show "my_song.mp3"
```

### Edit Metadata

To change the artist and automatically replace suno.com URLs with jaar.io:

```bash
cargo run edit <audio_file> <new_artist>
```

Example:
```bash
cargo run edit "my_song.mp3" "New Artist Name"
```

### Set Source URL

To set or modify just the source URL without changing other metadata:

```bash
cargo run url <audio_file> <new_url>
```

Examples:
```bash
# Set a source URL
cargo run url "my_song.mp3" "https://mysource.com/track"

# Remove source URL (empty string)
cargo run url "my_song.mp3" ""
```

### Remove Cover Art

To remove cover art from an audio file (useful if source references are embedded in image metadata):

```bash
cargo run remove-cover <audio_file>
```

Example:
```bash
cargo run remove-cover "my_song.mp3"
```

## What Gets Processed

The tool specifically targets and processes:

- **Source URL frames** (WXXX, WOAS, WOAR, WORS, WPAY, WPUB)
- **Text containing "suno.com"** - automatically replaced with "jaar.io"
- **Extended text frames** (TXXX) with source information
- **Comment fields** (COMM) with source URLs
- **Publisher and encoding information** (TPUB, TENC, TSRC)
- **Cover art frames** (APIC) - can be completely removed
- **Custom fields** containing suno.com references

**Important**: Instead of just removing suno.com references, the tool now **replaces** them with equivalent jaar.io URLs, preserving the URL structure while changing the domain.

## Cache Clearing

After editing metadata, you may want to clear system caches:

**macOS**: 
```bash
sudo mdutil -E /
```

**Windows**: Restart Windows Explorer or use third-party tools

**Linux**: Clear thumbnail caches manually or restart file manager

## Contributing

Contributions are welcome! Please open an issue or submit a pull request for any improvements or bug fixes.

## License

This project is licensed under the MIT License. See the LICENSE file for more details.
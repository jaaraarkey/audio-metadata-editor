# Contributing to Audio Metadata Editor

Thank you for considering contributing to Audio Metadata Editor! This document provides guidelines for contributing to the project.

## How to Contribute

### Reporting Bugs

1. **Check existing issues** first to avoid duplicates
2. **Use the bug report template** when creating new issues
3. **Include detailed information**:
   - Audio file format and example file (if possible)
   - Operating system and version
   - Rust version (`rustc --version`)
   - Command used and expected vs actual behavior
   - Full error message or unexpected output

### Suggesting Features

1. **Check existing feature requests** to avoid duplicates
2. **Describe the use case** - explain why this feature would be useful
3. **Provide examples** of how the feature would work
4. **Consider compatibility** with existing functionality

### Code Contributions

1. **Fork the repository** and create a feature branch
2. **Follow Rust conventions**:
   - Use `cargo fmt` to format code
   - Use `cargo clippy` to catch common issues
   - Add documentation for public functions
   - Include tests for new functionality

3. **Test thoroughly**:
   - Test with different audio file formats (MP3, FLAC, M4A, OGG)
   - Test edge cases (empty metadata, unusual characters, large files)
   - Ensure existing functionality still works

4. **Update documentation**:
   - Update README.md if adding new features
   - Update CHANGELOG.md with your changes
   - Add docstrings to new functions

5. **Submit a pull request**:
   - Provide a clear description of changes
   - Reference any related issues
   - Include before/after examples if applicable

## Development Setup

1. **Install Rust** (latest stable version)
2. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd audio-metadata-editor
   ```

3. **Build and test**:
   ```bash
   cargo build
   cargo test
   cargo run -- interactive  # Test interactive mode
   ```

4. **Format and lint**:
   ```bash
   cargo fmt
   cargo clippy
   ```

## Code Style

- Follow standard Rust formatting (`cargo fmt`)
- Use descriptive variable and function names
- Add comments for complex logic
- Prefer explicit error handling over `unwrap()`
- Use `Result<T, Box<dyn std::error::Error>>` for functions that can fail

## Testing

- Add unit tests for new functionality
- Test with sample audio files of different formats
- Ensure error handling works properly
- Test both command-line and interactive modes

## Metadata Handling Guidelines

- **Preserve file integrity** - never corrupt audio data
- **Handle encoding properly** - support Unicode in metadata
- **Validate inputs** - check file formats and metadata fields
- **Log changes clearly** - users should know what was modified
- **Support rollback** - consider backup mechanisms for important operations

## Audio Format Considerations

- **MP3**: Full ID3v2 support, primary target format
- **FLAC**: Standard Vorbis comments, good support
- **M4A**: iTunes-compatible metadata, good support  
- **OGG**: Vorbis comments, good support
- **WAV**: Limited metadata support, document limitations

## Documentation

- Keep README.md up to date with new features
- Update help text for new command-line options
- Include examples in documentation
- Document any breaking changes clearly

## Questions?

Feel free to open an issue for questions about contributing, development setup, or architectural decisions.

Thank you for helping improve Audio Metadata Editor! 🎵
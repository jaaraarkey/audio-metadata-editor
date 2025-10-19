# Security Policy

## Supported Versions

We provide security updates for the following versions:

| Version | Supported          |
| ------- | ------------------ |
| 1.0.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability in Audio Metadata Editor, please report it responsibly:

1. **Do not** create a public issue for security vulnerabilities
2. **Email** security concerns to: [your-email@domain.com]
3. **Include** detailed information about the vulnerability
4. **Provide** steps to reproduce if possible

### What to Include

- Description of the vulnerability and its potential impact
- Steps to reproduce the issue
- Any proof-of-concept code (if applicable)
- Suggested fixes or mitigations (if you have any)

### Response Timeline

- **Initial response**: Within 48 hours
- **Assessment**: Within 7 days
- **Fix timeline**: Depends on severity, typically 2-4 weeks

## Security Considerations

### File Handling

This application processes audio files and their metadata. Security considerations include:

- **File validation**: The application validates file formats before processing
- **Path traversal**: File paths are sanitized to prevent directory traversal attacks
- **Memory safety**: Rust's memory safety features protect against buffer overflows
- **Input validation**: Metadata fields are validated before processing

### Dependencies

We regularly update dependencies to address known security vulnerabilities:

- Monitor security advisories for Rust crates
- Update dependencies when security patches are available
- Use `cargo audit` to check for known vulnerabilities

### Metadata Privacy

When processing audio files, consider:

- **Sensitive information**: Metadata may contain personal information
- **File paths**: Be cautious with file paths in error messages or logs
- **Backup considerations**: Consider secure deletion of temporary files

### Safe Usage Guidelines

For users:

1. **Backup files** before processing important audio files
2. **Verify sources** when downloading audio files from the internet
3. **Run in sandboxed environments** when processing untrusted files
4. **Update regularly** to get the latest security fixes

### Known Limitations

- The application processes metadata only, not audio content
- File validation is based on extensions and basic format checks
- Some metadata fields may contain executable content (not executed by this app)

## Disclosure Policy

If a security vulnerability is confirmed:

1. We will work on a fix immediately
2. A new version will be released as soon as possible
3. The vulnerability will be disclosed publicly after the fix is available
4. Credit will be given to the reporter (unless they prefer anonymity)

Thank you for helping keep Audio Metadata Editor secure! 🔒
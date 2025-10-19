// This file contains integration tests for the audio metadata editor application. 
// It ensures that various components work together as expected.

#[cfg(test)]
mod integration_tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn test_show_command() {
        let output = Command::new("cargo")
            .args(&["run", "--", "show", "tests/test_files/sample.mp3"])
            .output()
            .expect("Failed to execute command");

        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("File: tests/test_files/sample.mp3"));
        assert!(stdout.contains("Artist:"));
    }

    #[test]
    fn test_edit_command() {
        let output = Command::new("cargo")
            .args(&["run", "--", "edit", "tests/test_files/sample.mp3", "New Artist"])
            .output()
            .expect("Failed to execute command");

        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("✅ Changes saved to: tests/test_files/sample.mp3"));

        // Verify the changes
        let verify_output = Command::new("cargo")
            .args(&["run", "--", "show", "tests/test_files/sample.mp3"])
            .output()
            .expect("Failed to execute command");

        let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
        assert!(verify_stdout.contains("Artist: Some Artist"));
        assert!(verify_stdout.contains("New Artist"));
    }
}
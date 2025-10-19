// This file contains functions for handling file operations, such as reading from and writing to files, ensuring proper file handling for audio metadata.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

pub fn read_file_to_string<P: AsRef<Path>>(path: P) -> Result<String, io::Error> {
    let mut file = fs::File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

pub fn write_string_to_file<P: AsRef<Path>>(path: P, contents: &str) -> Result<(), io::Error> {
    let mut file = fs::File::create(path)?;
    file.write_all(contents.as_bytes())?;
    Ok(())
}

pub fn file_exists<P: AsRef<Path>>(path: P) -> bool {
    Path::new(path.as_ref()).exists()
}
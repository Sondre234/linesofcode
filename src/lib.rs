use std::fmt::Display;
use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn num_files_in_dir(path: &str) -> Result<usize, std::io::Error> {
    let file_count = fs::read_dir(path)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .count();

    Ok(file_count)
}

pub fn each_file(path: &str) -> Result<Vec<String>, std::io::Error> {
    let mut files: Vec<String> = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path;

        if entry.file_type()?.is_file() {
            path = entry.path().display().to_string();
            files.push(path);
        }
    }
    Ok(files)
}

pub fn total_num_lines_in_folder(path: &str) -> Result<usize, std::io::Error> {
    let mut total_lines: usize = 0;
    let num_files = num_files_in_dir(path)?;
    let x = each_file(path)?;
    for i in 0..num_files {
        let curr = x.get(i).unwrap();
        let file = File::open(curr).expect("open file");
        let reader = BufReader::new(file);
        let num_lines = reader.lines().count();
        println!("Current File: {}", curr);
        total_lines += num_lines;
    }

    Ok(total_lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn num_files() {
        let result = num_files_in_dir("src");
        assert_eq!(result.unwrap(), 1);
    }

    #[test]
    fn test() {
        let x = each_file("src").expect("TODO: panic message");
        assert_eq!("src\\new_file.rs", x.get(1).unwrap())
    }

    #[test]
    fn tot_lines() {
        let x = total_num_lines_in_folder("src");
        println!("{:?}", x);
    }
}

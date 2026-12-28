//!
//! Utilities
//!

use std::{
    fmt::Debug,
    fs::File,
    io::{BufRead, BufReader, Lines},
    str::FromStr,
};

pub fn get_input_lines(input_path: &str) -> impl Iterator<Item = String> {
    let file = File::open(input_path).unwrap();
    let reader = BufReader::new(file);
    reader.lines().map(|line| line.unwrap())
}

pub fn get_input_lines_parsed<T>(input_path: &str) -> impl Iterator<Item = T>
where
    T: FromStr,
    <T as FromStr>::Err: Debug,
{
    get_input_lines(input_path).map(|line| {
        line.parse().unwrap_or_else(|e| panic!("failed to parse: {:?}", e))
    })
}

pub fn get_input_lines_chars(input: &str) -> impl Iterator<Item = Vec<char>> {
    get_input_lines(input).map(|s| s.chars().collect())
}

pub fn get_input_lines_chars_parsed<T>(
    input: &str,
) -> impl Iterator<Item = Vec<T>>
where
    T: TryFrom<char>,
    <T as TryFrom<char>>::Error: Debug,
{
    get_input_lines(input).map(|s| {
        s.chars()
            .map(|ch| {
                ch.try_into()
                    .unwrap_or_else(|e| panic!("failed to parse: {:?}", e))
            })
            .collect()
    })
}

/*
    DIY replacement for into_chars() available on nightly

    Slightly less efficient for large strings, doesn't matter for AoC.
*/

trait MyIntoChars: Sized {
    fn my_into_vec(self) -> Vec<char>;
    fn my_into_chars(self) -> impl Iterator<Item = char> {
        self.my_into_vec().into_iter()
    }
}

impl MyIntoChars for String {
    fn my_into_vec(self) -> Vec<char> {
        self.chars().collect()
    }
}

pub fn get_input_chars(input_path: &str) -> impl Iterator<Item = char> {
    let file = File::open(input_path).unwrap();

    // Use of .into_chars() :-)
    // I had to switch to nightly to get this feature
    let reader = BufReader::new(file);
    reader.lines().flat_map(|line| line.unwrap().my_into_chars())
}

pub fn get_input_chars_parsed<T>(input_path: &str) -> impl Iterator<Item = T>
where
    T: TryFrom<char>,
    <T as TryFrom<char>>::Error: Debug,
{
    get_input_chars(input_path).map(|c| {
        c.try_into().unwrap_or_else(|e| panic!("failed to parse: {:?}", e))
    })
}

/*
    Input 2D blocks, separated by newlines
*/

#[derive(Debug)]
pub struct BlockReader {
    buf_lines: Lines<BufReader<File>>,
}

impl BlockReader {
    pub fn new(path: &str) -> Self {
        let file = File::open(path).unwrap();
        Self { buf_lines: BufReader::new(file).lines() }
    }
}

impl Iterator for BlockReader {
    type Item = Vec<String>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut result = Vec::new();
        for line in self.buf_lines.by_ref() {
            let line = line.unwrap_or_else(|e| {
                panic!("failed to parse line: {:?}", e);
            });
            if line.is_empty() {
                return Some(result);
            }
            result.push(line);
        }
        if result.is_empty() {
            return None;
        }
        Some(result)
    }
}

pub fn get_input_char_blocks(
    input_path: &str,
) -> impl Iterator<Item = Vec<Vec<char>>> {
    let reader = BlockReader::new(input_path);
    reader.map(|v| v.into_iter().map(|s| s.my_into_vec()).collect())
}

pub fn get_input_char_blocks_parsed<T>(
    input_path: &str,
) -> impl Iterator<Item = Vec<Vec<T>>>
where
    T: TryFrom<char>,
    <T as TryFrom<char>>::Error: Debug,
{
    let reader = BlockReader::new(input_path);
    reader.map(|v| {
        v.into_iter()
            .map(|s| {
                s.my_into_chars()
                    .map(|c| {
                        c.try_into().unwrap_or_else(|e| {
                            panic!("failed to parse: {:?}", e)
                        })
                    })
                    .collect()
            })
            .collect()
    })
}

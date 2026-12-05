//!
//! Utilities
//!

use std::{
    fmt::Debug,
    fs::File,
    io::{BufRead, BufReader},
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

pub fn get_input_chars(input_path: &str) -> impl Iterator<Item = char> {
    let file = File::open(input_path).unwrap();

    // Use of .into_chars() :-)
    // I had to switch to nightly to get this feature
    let reader = BufReader::new(file);
    reader.lines().flat_map(|line| line.unwrap().into_chars())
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

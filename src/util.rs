//!
//! Utilities
//!

use std::{
    fmt::Debug,
    fs::File,
    io::{BufRead, BufReader},
    str::FromStr,
};

pub fn get_input<T>(input_path: &str) -> impl Iterator<Item = T>
where
    T: FromStr,
    <T as FromStr>::Err: Debug,
{
    let file = File::open(input_path).unwrap();
    let reader = BufReader::new(file);
    reader.lines().map(|line| {
        line.unwrap()
            .parse()
            .unwrap_or_else(|e| panic!("failed to parse: {:?}", e))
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

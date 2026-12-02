use std::{fs, io};

pub fn input_reader(filename: &str) -> io::BufReader<fs::File> {
    let input_path = "input/".to_owned()
        + filename
            .to_owned()
            .split("-")
            .next()
            .unwrap()
            .to_owned()
            .split("/")
            .last()
            .unwrap();
    let reader = io::BufReader::new(fs::File::open(input_path).unwrap());
    reader
}

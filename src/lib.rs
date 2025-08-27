use std::fs::File;
use rodio::{Decoder};
use rand::prelude::*;

const SAMPLE_PROB: f64 = 0.3;

pub fn play_music(path: &str, shuffle: bool) {
    let stream_handle = rodio::OutputStreamBuilder::open_default_stream().expect("Open default audio stream");
    let sink = rodio::Sink::connect_new(&stream_handle.mixer());
    let mut dir: std::fs::ReadDir;

    loop {
        dir = std::fs::read_dir(path).unwrap();
        while let Some(entry) = dir.next() {
            match entry {
                Ok(entry) => {
                    let check = (accept() & shuffle) | !shuffle;
                    if check { 
                        let file = File::open(entry.path()).unwrap();
                        let source = Decoder::try_from(file).unwrap();
                        sink.append(source);
                        sink.sleep_until_end();
                    }
                } 
                Err(_) => continue, // Skip file
            }
        }
    }
}


fn accept()-> bool {
    let mut rng = rand::rng();
    rng.random_bool(SAMPLE_PROB)
}

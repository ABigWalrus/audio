use std::fs::File;
use std::io::BufReader;

fn main() {
    let sink_handle =
        rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
    let file = BufReader::new(File::open("assets/examples/sample-15s.wav").unwrap());

    let _player = rodio::play(&sink_handle.mixer(), file).unwrap();

    std::thread::sleep(std::time::Duration::from_secs(15));
}

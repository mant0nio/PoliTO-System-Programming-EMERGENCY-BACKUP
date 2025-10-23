use rodio::{Source, OutputStream, Sink};

pub fn play_sound() {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();
    
    // Higher frequency (880 Hz = A5 note), shorter duration, lower volume
    let source = rodio::source::SineWave::new(880.0)
        .take_duration(std::time::Duration::from_millis(150))
        .fade_in(std::time::Duration::from_millis(10))
        .amplify(0.05); // Reduce volume to 5%
    
    sink.append(source);
    sink.sleep_until_end();
} 
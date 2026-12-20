use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;

const XP_MP3_BYTES: &[u8] = include_bytes!("../assets/minecraft_xp.mp3");

pub fn play_xp_sound() {
    std::thread::spawn(|| {
        let Ok((_stream, stream_handle)) = OutputStream::try_default() else {
            return;
        };
        let Ok(sink) = Sink::try_new(&stream_handle) else {
            return;
        };
        let Ok(source) = Decoder::new(Cursor::new(XP_MP3_BYTES)) else {
            return;
        };
        sink.set_volume(0.35);
        sink.append(source);
        sink.sleep_until_end();
    });
}

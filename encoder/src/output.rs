use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use crate::frame_gen::FrameGen;

pub fn write_frames(path: &Path, frame_gen: &mut FrameGen, frames: usize) -> io::Result<()> {
    let mut file = File::create(path)?;

    for _ in 0..frames {
        let frame = frame_gen.next_frame();
        file.write_all(&frame)?;
    }

    file.flush()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::write_frames;
    use crate::constants::FRAME_BYTES;
    use crate::frame_gen::FrameGen;

    #[test]
    fn writes_expected_file_size() {
        let mut frame_gen = FrameGen::new();
        let path = std::env::temp_dir().join(format!(
            "bs_analog_audio_encoder_test_{}.bin",
            std::process::id()
        ));

        write_frames(&path, &mut frame_gen, 3).unwrap();

        let metadata = fs::metadata(&path).unwrap();
        assert_eq!(metadata.len(), (FRAME_BYTES * 3) as u64);

        fs::remove_file(path).unwrap();
    }
}

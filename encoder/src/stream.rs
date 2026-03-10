use std::io::{self, Write};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::frame_gen::FrameGen;
use crate::transport::write_frame;

pub fn stream_n_frames<W: Write>(
    writer: &mut W,
    frame_gen: &mut FrameGen,
    frames: usize,
    frame_period: Option<Duration>,
) -> io::Result<()> {
    let mut next_deadline = Instant::now();

    for _ in 0..frames {
        let frame = frame_gen.next_frame();
        write_frame(writer, &frame)?;

        if let Some(period) = frame_period {
            next_deadline += period;
            if let Some(remaining) = next_deadline.checked_duration_since(Instant::now()) {
                sleep(remaining);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::stream_n_frames;
    use crate::constants::FRAME_BYTES;
    use crate::frame_gen::FrameGen;

    #[test]
    fn streaming_n_frames_writes_expected_size() {
        let mut sink = Vec::new();
        let mut frame_gen = FrameGen::new();

        stream_n_frames(&mut sink, &mut frame_gen, 4, None).unwrap();

        assert_eq!(sink.len(), FRAME_BYTES * 4);
    }
}

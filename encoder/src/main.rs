use bs_analog_audio_encoder::cli::{Destination, parse_args};
use bs_analog_audio_encoder::frame_gen::FrameGen;
use bs_analog_audio_encoder::output::write_frames;
use bs_analog_audio_encoder::stream::stream_n_frames;
use bs_analog_audio_encoder::transport::open_uart_writer;

fn main() {
    let args = match parse_args(std::env::args()) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            eprintln!("usage: framegen --frames <N> (--out <PATH> | --serial-port <PORT> [--baud <RATE>] [--pace-ms <MS>])");
            std::process::exit(2);
        }
    };

    let mut frame_gen = FrameGen::new();

    match args.destination {
        Destination::File(path) => {
            if let Err(error) = write_frames(&path, &mut frame_gen, args.frames) {
                eprintln!("failed to write frames: {error}");
                std::process::exit(1);
            }
        }
        Destination::Serial {
            port,
            baud,
            frame_period,
        } => {
            let mut serial = match open_uart_writer(&port, baud) {
                Ok(port) => port,
                Err(error) => {
                    eprintln!("failed to open serial port: {error}");
                    std::process::exit(1);
                }
            };

            if let Err(error) =
                stream_n_frames(&mut serial, &mut frame_gen, args.frames, frame_period)
            {
                eprintln!("failed to stream frames: {error}");
                std::process::exit(1);
            }
        }
    }
}

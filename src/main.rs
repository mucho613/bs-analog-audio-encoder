use bs_analog_audio_encoder::cli::parse_args;
use bs_analog_audio_encoder::frame_gen::FrameGen;
use bs_analog_audio_encoder::output::write_frames;

fn main() {
    let args = match parse_args(std::env::args()) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            eprintln!("usage: framegen --frames <N> --out <PATH>");
            std::process::exit(2);
        }
    };

    let mut frame_gen = FrameGen::new();

    if let Err(error) = write_frames(&args.out, &mut frame_gen, args.frames) {
        eprintln!("failed to write frames: {error}");
        std::process::exit(1);
    }
}

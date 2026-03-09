use std::io::{self, Write};
use std::time::Duration;

pub const DEFAULT_UART_BAUD: u32 = 3_000_000;

pub fn open_uart_writer(port_name: &str, baud_rate: u32) -> io::Result<Box<dyn serialport::SerialPort>> {
    serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(100))
        .open()
        .map_err(io::Error::other)
}

pub fn write_frame<W: Write>(writer: &mut W, frame: &[u8; crate::constants::FRAME_BYTES]) -> io::Result<()> {
    writer.write_all(frame)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::write_frame;

    #[test]
    fn write_frame_writes_256_bytes() {
        let frame = [0xAA; 256];
        let mut sink = Vec::new();

        write_frame(&mut sink, &frame).unwrap();

        assert_eq!(sink.len(), 256);
        assert!(sink.iter().all(|byte| *byte == 0xAA));
    }

    #[test]
    fn write_frame_propagates_error() {
        struct FailingWriter;

        impl io::Write for FailingWriter {
            fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("fail"))
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let frame = [0u8; 256];
        let error = write_frame(&mut FailingWriter, &frame).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::Other);
    }
}

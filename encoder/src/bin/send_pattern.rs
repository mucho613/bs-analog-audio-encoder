use std::io::Write;

use bs_analog_audio_encoder::transport::{DEFAULT_UART_BAUD, open_uart_writer};

#[derive(Debug, PartialEq, Eq)]
struct CliArgs {
    serial_port: String,
    baud: u32,
    byte: u8,
    count: usize,
}

fn parse_byte(value: &str) -> Result<u8, String> {
    if let Some(hex) = value.strip_prefix("0x").or_else(|| value.strip_prefix("0X")) {
        u8::from_str_radix(hex, 16).map_err(|_| format!("invalid value for --byte: {value}"))
    } else {
        value
            .parse::<u8>()
            .map_err(|_| format!("invalid value for --byte: {value}"))
    }
}

fn parse_args<I>(args: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut serial_port = None;
    let mut baud = None;
    let mut byte = None;
    let mut count = None;
    let mut iter = args.into_iter();
    let _program_name = iter.next();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--serial-port" => {
                serial_port = Some(
                    iter.next()
                        .ok_or_else(|| "missing value for --serial-port".to_string())?,
                );
            }
            "--baud" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --baud".to_string())?;
                baud = Some(
                    value
                        .parse::<u32>()
                        .map_err(|_| format!("invalid value for --baud: {value}"))?,
                );
            }
            "--byte" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --byte".to_string())?;
                byte = Some(parse_byte(&value)?);
            }
            "--count" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --count".to_string())?;
                count = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| format!("invalid value for --count: {value}"))?,
                );
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }

    Ok(CliArgs {
        serial_port: serial_port
            .ok_or_else(|| "missing required argument --serial-port".to_string())?,
        baud: baud.unwrap_or(DEFAULT_UART_BAUD),
        byte: byte.ok_or_else(|| "missing required argument --byte".to_string())?,
        count: count.unwrap_or(1),
    })
}

fn write_pattern<W: Write>(writer: &mut W, byte: u8, count: usize) -> std::io::Result<()> {
    let chunk = [byte; 4096];
    let mut remaining = count;

    while remaining != 0 {
        let write_len = remaining.min(chunk.len());
        writer.write_all(&chunk[..write_len])?;
        remaining -= write_len;
    }

    writer.flush()
}

fn main() {
    let args = match parse_args(std::env::args()) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            eprintln!("usage: send_pattern --serial-port <PORT> [--baud <RATE>] --byte <VALUE> [--count <N>]");
            std::process::exit(2);
        }
    };

    let mut serial = match open_uart_writer(&args.serial_port, args.baud) {
        Ok(port) => port,
        Err(error) => {
            eprintln!("failed to open serial port: {error}");
            std::process::exit(1);
        }
    };

    if let Err(error) = write_pattern(&mut serial, args.byte, args.count) {
        eprintln!("failed to send pattern: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{CliArgs, parse_args, parse_byte, write_pattern};
    use bs_analog_audio_encoder::transport::DEFAULT_UART_BAUD;

    #[test]
    fn parses_hex_byte() {
        assert_eq!(parse_byte("0x1E").unwrap(), 0x1E);
    }

    #[test]
    fn parses_decimal_byte() {
        assert_eq!(parse_byte("30").unwrap(), 30);
    }

    #[test]
    fn parses_args_with_defaults() {
        let args = vec![
            "send_pattern".to_string(),
            "--serial-port".to_string(),
            "COM5".to_string(),
            "--byte".to_string(),
            "0x1E".to_string(),
        ];

        assert_eq!(
            parse_args(args).unwrap(),
            CliArgs {
                serial_port: "COM5".to_string(),
                baud: DEFAULT_UART_BAUD,
                byte: 0x1E,
                count: 1,
            }
        );
    }

    #[test]
    fn writes_requested_count() {
        let mut sink = Vec::new();

        write_pattern(&mut sink, 0x1E, 5).unwrap();

        assert_eq!(sink, vec![0x1E; 5]);
    }
}

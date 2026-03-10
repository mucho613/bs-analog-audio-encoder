use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub struct CliArgs {
    pub frames: usize,
    pub destination: Destination,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Destination {
    File(PathBuf),
    Serial {
        port: String,
        baud: u32,
        frame_period: Option<Duration>,
    },
}

pub fn parse_args<I>(args: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut frames = None;
    let mut out = None;
    let mut serial_port = None;
    let mut baud = None;
    let mut pace_ms = None;
    let mut iter = args.into_iter();
    let _program_name = iter.next();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--frames" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --frames".to_string())?;
                let parsed = value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid value for --frames: {value}"))?;
                frames = Some(parsed);
            }
            "--out" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --out".to_string())?;
                out = Some(PathBuf::from(value));
            }
            "--serial-port" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --serial-port".to_string())?;
                serial_port = Some(value);
            }
            "--baud" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --baud".to_string())?;
                let parsed = value
                    .parse::<u32>()
                    .map_err(|_| format!("invalid value for --baud: {value}"))?;
                baud = Some(parsed);
            }
            "--pace-ms" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --pace-ms".to_string())?;
                let parsed = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid value for --pace-ms: {value}"))?;
                pace_ms = Some(parsed);
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }

    let destination = match (out, serial_port) {
        (Some(path), None) => Destination::File(path),
        (None, Some(port)) => Destination::Serial {
            port,
            baud: baud.unwrap_or(crate::transport::DEFAULT_UART_BAUD),
            frame_period: pace_ms.map(Duration::from_millis),
        },
        (Some(_), Some(_)) => {
            return Err("specify either --out or --serial-port, not both".to_string());
        }
        (None, None) => {
            return Err("missing destination: specify --out or --serial-port".to_string());
        }
    };

    if baud.is_some() && !matches!(destination, Destination::Serial { .. }) {
        return Err("--baud requires --serial-port".to_string());
    }

    if pace_ms.is_some() && !matches!(destination, Destination::Serial { .. }) {
        return Err("--pace-ms requires --serial-port".to_string());
    }

    Ok(CliArgs {
        frames: frames.ok_or_else(|| "missing required argument --frames".to_string())?,
        destination,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::{CliArgs, Destination, parse_args};
    use crate::transport::DEFAULT_UART_BAUD;

    #[test]
    fn parses_file_args() {
        let args = vec![
            "framegen".to_string(),
            "--frames".to_string(),
            "10".to_string(),
            "--out".to_string(),
            "frames.bin".to_string(),
        ];

        assert_eq!(
            parse_args(args).unwrap(),
            CliArgs {
                frames: 10,
                destination: Destination::File(PathBuf::from("frames.bin")),
            }
        );
    }

    #[test]
    fn parses_serial_args_with_default_baud() {
        let args = vec![
            "framegen".to_string(),
            "--frames".to_string(),
            "10".to_string(),
            "--serial-port".to_string(),
            "COM5".to_string(),
        ];

        assert_eq!(
            parse_args(args).unwrap(),
            CliArgs {
                frames: 10,
                destination: Destination::Serial {
                    port: "COM5".to_string(),
                    baud: DEFAULT_UART_BAUD,
                    frame_period: None,
                },
            }
        );
    }

    #[test]
    fn parses_serial_args_with_pacing() {
        let args = vec![
            "framegen".to_string(),
            "--frames".to_string(),
            "10".to_string(),
            "--serial-port".to_string(),
            "COM5".to_string(),
            "--pace-ms".to_string(),
            "1".to_string(),
        ];

        assert_eq!(
            parse_args(args).unwrap(),
            CliArgs {
                frames: 10,
                destination: Destination::Serial {
                    port: "COM5".to_string(),
                    baud: DEFAULT_UART_BAUD,
                    frame_period: Some(Duration::from_millis(1)),
                },
            }
        );
    }

    #[test]
    fn rejects_baud_without_serial_port() {
        let args = vec![
            "framegen".to_string(),
            "--frames".to_string(),
            "10".to_string(),
            "--baud".to_string(),
            "3000000".to_string(),
            "--out".to_string(),
            "frames.bin".to_string(),
        ];

        assert!(parse_args(args).is_err());
    }

    #[test]
    fn rejects_pacing_without_serial_port() {
        let args = vec![
            "framegen".to_string(),
            "--frames".to_string(),
            "10".to_string(),
            "--pace-ms".to_string(),
            "1".to_string(),
            "--out".to_string(),
            "frames.bin".to_string(),
        ];

        assert!(parse_args(args).is_err());
    }

    #[test]
    fn rejects_unknown_arg() {
        let args = vec!["framegen".to_string(), "--unknown".to_string()];
        assert!(parse_args(args).is_err());
    }
}

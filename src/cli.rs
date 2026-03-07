use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub struct CliArgs {
    pub frames: usize,
    pub out: PathBuf,
}

pub fn parse_args<I>(args: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut frames = None;
    let mut out = None;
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
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }

    Ok(CliArgs {
        frames: frames.ok_or_else(|| "missing required argument --frames".to_string())?,
        out: out.ok_or_else(|| "missing required argument --out".to_string())?,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{CliArgs, parse_args};

    #[test]
    fn parses_required_args() {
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
                out: PathBuf::from("frames.bin"),
            }
        );
    }

    #[test]
    fn rejects_unknown_arg() {
        let args = vec!["framegen".to_string(), "--unknown".to_string()];
        assert!(parse_args(args).is_err());
    }
}

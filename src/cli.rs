//! Argument parsing for the streaming hash tool.

pub const DEFAULT_CHUNK: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub path: String,
    pub chunk: usize,
}

fn parse_chunk(value: &str) -> Result<usize, String> {
    let chunk = value
        .parse::<usize>()
        .map_err(|_| format!("invalid chunk size: {value}"))?;
    if chunk == 0 {
        return Err("chunk size must be greater than zero".to_string());
    }
    Ok(chunk)
}

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut path: Option<String> = None;
    let mut chunk = DEFAULT_CHUNK;
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        if arg == "--chunk" {
            index += 1;
            let value = args
                .get(index)
                .ok_or_else(|| "--chunk needs a value".to_string())?;
            chunk = parse_chunk(value)?;
        } else if let Some(value) = arg.strip_prefix("--chunk=") {
            chunk = parse_chunk(value)?;
        } else if arg.starts_with('-') && arg != "-" {
            return Err(format!("unknown option: {arg}"));
        } else if path.is_none() {
            path = Some(arg.clone());
        } else {
            return Err("only one input path is supported".to_string());
        }
        index += 1;
    }

    let path = path.ok_or_else(|| "missing input path".to_string())?;
    Ok(Options { path, chunk })
}

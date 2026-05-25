use std::io::{self, BufRead, BufReader};
use std::fs::File;
use std::process;
use clap::Parser;


#[derive(Parser, Debug)]
#[command(about = "Filter log lines by level")]
struct Args {
    /// Path to log file (reads stdin if omitted)
    file: Option<String>,

    /// Filter to only lines at this level (TRACE, DEBUG, INFO, WARN, ERROR)
    #[arg(long)]
    level: Option<String>,
}


#[derive(Debug, PartialEq)]
enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug)]
struct LogLine {
    pub timestamp: String,
    pub level: LogLevel,
    pub message: String,
}

#[derive(Debug)]
enum ParseError {
    Empty,
    MissingFields,
    UnknownLevel(String),
}

fn parse_level(s: &str) -> Result<LogLevel, ParseError> {
    match s {
        "TRACE" => Ok(LogLevel::Trace),
        "DEBUG" => Ok(LogLevel::Debug),
        "INFO"  => Ok(LogLevel::Info),
        "WARN"  => Ok(LogLevel::Warn),
        "ERROR" => Ok(LogLevel::Error),
        other   => Err(ParseError::UnknownLevel(other.to_string())),
    }
}

fn parse_line(line: &str) -> Result<LogLine, ParseError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut parts = trimmed.splitn(2, ' ');
    let timestamp = parts.next().ok_or(ParseError::MissingFields)?;
    let rest = parts.next().ok_or(ParseError::MissingFields)?;


    let mut parts = rest.splitn(2, ' ');
let level_str = parts.next().ok_or(ParseError::MissingFields)?;
let message = parts.next().ok_or(ParseError::MissingFields)?;

let level = parse_level(level_str)?;

Ok(LogLine {
    timestamp: timestamp.to_string(),
    level,
    message: message.to_string(),
})

}

fn main() {
    let args = Args::parse();

    let filter = match args.level {
        Some(level_str) => match parse_level(&level_str) {
            Ok(level) => Some(level),
            Err(_) => {
                eprintln!("unknown level: {}", level_str);
                process::exit(2);
            }
        },
        None => None,
    };

    let success = match args.file {
        Some(path) => {
            let file = File::open(&path).unwrap_or_else(|e| {
                eprintln!("could not open {}: {}", path, e);
                process::exit(2);
            });
            process(BufReader::new(file), filter)
        }
        None => {
            let stdin = io::stdin();
            process(stdin.lock(), filter)
        }
    };
    
    if !success {
        process::exit(1);
    }
}

fn process<R: BufRead>(reader: R, filter: Option<LogLevel>) -> bool {
    let mut had_errors = false;
    for line_result in reader.lines() {
        let line = line_result.expect("failed to read line");
        match parse_line(&line) {
            Ok(log) => {
                if filter.is_none() || filter.as_ref() == Some(&log.level) {
                    println!("{:?}", log);
                }
            }
            Err(e) => {
                eprintln!("parse error: {:?}", e);
                had_errors = true;
            }
        }
    }
    !had_errors
}

#[cfg(test)]
mod tests 
{
    use super::*;

    #[test]
    fn parses_a_valid_info_line() {
        let line = "2026-05-22T10:14:03 INFO Server started on port 8080";
        let parsed = parse_line(line).expect("should parse");
        assert_eq!(parsed.timestamp, "2026-05-22T10:14:03");
        assert_eq!(parsed.level, LogLevel::Info);
        assert_eq!(parsed.message, "Server started on port 8080");
    }

    #[test]
    fn empty_line_returns_empty_error() {
        let result = parse_line("");
        assert!(matches!(result, Err(ParseError::Empty)));
    }

    #[test]
    fn whitespace_line_returns_empty_error() {
        let result = parse_line("   ");
        assert!(matches!(result, Err(ParseError::Empty)));
    }

    #[test]
    fn missing_message_returns_missing_fields() {
        let result = parse_line("2026-05-22T10:14:03 INFO");
        assert!(matches!(result, Err(ParseError::MissingFields)));
    }

    #[test]
    fn unknown_level_returns_unknown_level_error() {
        let result = parse_line("2026-05-22T10:14:03 BANANA hello");
        assert!(matches!(result, Err(ParseError::UnknownLevel(_))));
    }

}
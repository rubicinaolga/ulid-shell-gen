mod random;
mod ulid;

use std::env;
use std::process::ExitCode;

use crate::random::Rng;
use crate::ulid::Ulid;

const USAGE: &str = "\
ulid - generate and inspect ULIDs

usage:
  ulid                 print one ulid
  ulid --count <n>     print n ulids
  ulid --parse <ulid>  print the timestamp stored in a ulid
  ulid --help          show this text

exit codes:
  0  ok
  2  bad arguments or a ulid that could not be parsed
";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut count: usize = 1;
    let mut parse: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return Ok(());
            }
            "--count" => {
                index += 1;
                let raw = args.get(index).ok_or("--count needs a value")?;
                count = raw
                    .parse()
                    .map_err(|_| format!("not a number: {raw}"))?;
            }
            "--parse" => {
                index += 1;
                let raw = args.get(index).ok_or("--parse needs a value")?;
                parse = Some(raw.clone());
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        index += 1;
    }

    if let Some(text) = parse {
        let ulid = Ulid::parse(&text).map_err(|err| err.to_string())?;
        println!("timestamp_ms={}", ulid.timestamp_ms());
        return Ok(());
    }

    if count == 0 {
        return Err("--count must be at least 1".to_string());
    }

    let mut rng = Rng::seeded(random::clock_seed());
    for _ in 0..count {
        let ulid = Ulid::from_now(&mut rng).map_err(|err| err.to_string())?;
        println!("{ulid}");
    }

    Ok(())
}

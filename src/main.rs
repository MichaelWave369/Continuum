use continuum::{Event, Kind, Ledger};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        return Err("usage: continuum demo|verify PATH".into());
    }
    match args[1].as_str() {
        "demo" => {
            let mut ledger = Ledger::new();
            for (i, kind, statement) in [
                (1, Kind::Observation, "Synthetic lamp is blue"),
                (2, Kind::SelfReport, "Synthetic observer reports calm"),
                (3, Kind::Inference, "The lamp might be electrically powered"),
            ] {
                ledger.append(Event {
                    observer: "observer-369-synthetic".into(),
                    source: "simulator-v1".into(),
                    tick: i,
                    kind,
                    statement: statement.into(),
                    purpose: "offline-research".into(),
                    consent: true,
                })?;
            }
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&args[2])
                .map_err(|e| e.to_string())?;
            file.write_all(&ledger.export())
                .map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            println!(
                "wrote {} synthetic records; root={}",
                ledger.len(),
                ledger.root_hex()
            );
        }
        "verify" => {
            let bytes = fs::read(&args[2]).map_err(|e| e.to_string())?;
            let ledger = Ledger::import(&bytes)?;
            println!("verified {} synthetic records; root={}; historical consent does not authorize reuse",ledger.len(),ledger.root_hex());
        }
        _ => return Err("unknown command".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("continuum: {e}");
        std::process::exit(1);
    }
}

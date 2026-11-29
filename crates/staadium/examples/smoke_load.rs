//! Read-only live `STAAD.Pro` smoke test for `staadium`'s `Load` module
//! (primary load cases, combinations, and load envelopes).

use std::env;
use std::process::ExitCode;

use staadium::{Error, Result, Staadium};

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let staad: Staadium = if let Some(path) = args.next() {
        staadium::open_file(&path)?
    } else {
        staadium::connect()?
    };

    let load = staad.load()?;
    let primary = load.primary_load_case_numbers()?;
    let combos = load.load_combination_case_numbers()?;
    println!("Primary load cases ({}):", primary.len());
    for id in primary.iter().take(10) {
        let title = load.load_case_title(*id)?.unwrap_or_default();
        let kind = load.load_type(*id)?;
        println!("  Case {id}: {title} ({kind:?})");
    }

    println!("Combination cases ({}): {:?}", combos.len(), combos);

    let env_ids = load.envelope_ids()?;
    println!("Load envelopes ({}): {:?}", env_ids.len(), env_ids);
    for env_id in env_ids {
        let details = load.load_envelope_details(env_id)?;
        let cases = load.envelope_load_cases(env_id)?;
        println!(
            "  Envelope {env_id}: {:?} ({} cases) -> {:?}",
            details.kind, details.case_count, cases
        );
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Error::StaadNotRunning) => {
            eprintln!("error: STAAD.Pro is not running (or no active OpenSTAAD object in ROT).");
            ExitCode::FAILURE
        }
        Err(err) => {
            eprintln!("smoke_load failed: {err}");
            ExitCode::FAILURE
        }
    }
}

//! Read-only live `STAAD.Pro` smoke test for `staadium`'s `Design` module
//! (design brief code lookup and `StaadPro.MembSteelDgnParams` inspection).

use std::env;
use std::process::ExitCode;

use staadium::{BeamId, DesignBriefId, Error, Result, Staadium};

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let staad: Staadium = if let Some(path) = args.next() {
        staadium::open_file(&path)?
    } else {
        staadium::connect()?
    };

    let geom = staad.geometry()?;
    let beams = geom.beam_ids()?;
    let Some(&first_beam) = beams.first() else {
        println!("Model has no beams.");
        return Ok(());
    };

    let design = staad.design()?;
    let brief_id = DesignBriefId(1);
    match design.design_brief_code(brief_id) {
        Ok(code) => println!("Design brief {brief_id} code: {code}"),
        Err(err) => println!("Design brief {brief_id} code unavailable: {err}"),
    }

    match design.member_design_parameters(brief_id, BeamId(first_beam.get())) {
        Ok(params) => {
            println!(
                "Beam {first_beam} design parameters (brief {brief_id}): {} items",
                params.len()
            );
            for p in params.iter().take(5) {
                println!(
                    "  - {}: value={:?}, unit={:?}, default={:?}",
                    p.name, p.value, p.unit, p.default
                );
            }
        }
        Err(err) => println!("Member design parameters unavailable: {err}"),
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
            eprintln!("smoke_design failed: {err}");
            ExitCode::FAILURE
        }
    }
}

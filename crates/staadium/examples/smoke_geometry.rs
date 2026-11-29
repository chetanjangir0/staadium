//! Read-only live `STAAD.Pro` smoke test for `staadium` root metadata and `Geometry`.
//!
//! Run on Windows (or via WSL interop) while `STAAD.Pro` is open with a model,
//! or pass a Windows `.std` path as the first argument.

use std::env;
use std::process::ExitCode;

use staadium::{Error, Result, Staadium};

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let staad: Staadium = if let Some(path) = args.next() {
        println!("Opening model via COM: {path}");
        staadium::open_file(&path)?
    } else {
        println!("Connecting to active STAAD.Pro instance...");
        staadium::connect()?
    };

    let version = staad.application_version()?;
    let file = staad.staad_file(true)?;
    let folder = staad.staad_file_folder()?;
    let unit = staad.base_unit()?;

    println!("STAAD.Pro version : {version}");
    println!("Active file       : {file}");
    println!("Model folder      : {folder}");
    println!("Base unit         : {unit:?}");

    let geom = staad.geometry()?;
    let node_ids = geom.node_ids()?;
    println!("Node count        : {}", node_ids.len());
    for node in node_ids.iter().take(5) {
        let pt = geom.node_coordinates(*node)?;
        println!("  Node {node}: ({}, {}, {})", pt.x, pt.y, pt.z);
    }

    let beam_ids = geom.beam_ids()?;
    println!("Beam count        : {}", beam_ids.len());
    for beam in beam_ids.iter().take(5) {
        let inc = geom.beam_nodes(*beam)?;
        println!("  Beam {beam}: {} -> {}", inc.start, inc.end);
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Error::StaadNotRunning) => {
            eprintln!("error: STAAD.Pro is not running (or no active OpenSTAAD object in ROT).");
            eprintln!("Open a .std model in STAAD.Pro on Windows and re-run this smoke test.");
            ExitCode::FAILURE
        }
        Err(err) => {
            eprintln!("smoke_geometry failed: {err}");
            ExitCode::FAILURE
        }
    }
}

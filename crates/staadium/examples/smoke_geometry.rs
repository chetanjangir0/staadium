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
    println!("Is analyzing      : {}", staad.is_analyzing()?);
    println!("Analysis status   : {:?}", staad.analysis_status(None)?);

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
        let len = geom.beam_length(*beam)?;
        println!("  Beam {beam}: {} -> {} (L={len:.3})", inc.start, inc.end);
    }

    if let Some(&first_node) = node_ids.first() {
        let connected = geom.connected_beams(first_node)?;
        println!("Beams at node {first_node}: {connected:?}");
    }
    let member_groups = geom.group_names(staadium::GroupType::Members)?;
    println!("Member groups ({}): {member_groups:?}", member_groups.len());

    println!("Plate count       : {}", geom.plate_count()?);
    println!("Selected nodes    : {}", geom.selected_node_count()?);
    println!("Selected beams    : {}", geom.selected_beam_count()?);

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

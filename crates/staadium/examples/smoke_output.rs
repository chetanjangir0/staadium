//! Read-only live `STAAD.Pro` smoke test for `staadium`'s `Output` module
//! (results availability, nodal displacements, support reactions, and beam forces).

use std::env;
use std::process::ExitCode;

use staadium::{CoordinateSystem, Error, MemberEnd, MomentDirection, Result, Staadium};

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let staad: Staadium = if let Some(path) = args.next() {
        staadium::open_file(&path)?
    } else {
        staadium::connect()?
    };

    let out = staad.output()?;
    let available = out.are_results_available()?;
    println!("Results available: {available}");
    if !available {
        return Ok(());
    }

    let geom = staad.geometry()?;
    let load = staad.load()?;
    let nodes = geom.node_ids()?;
    let beams = geom.beam_ids()?;
    let cases = load.primary_load_case_numbers()?;

    let (Some(&first_node), Some(&first_beam), Some(&first_case)) =
        (nodes.first(), beams.first(), cases.first())
    else {
        println!("Model is missing nodes, beams, or primary load cases.");
        return Ok(());
    };

    let disp = out.node_displacements(first_node, first_case)?;
    println!(
        "Node {first_node} disp (case {first_case}): dx={:.6}, dy={:.6}, dz={:.6}",
        disp.dx, disp.dy, disp.dz
    );

    match out.support_reactions(first_node, first_case) {
        Ok(rxn) => println!(
            "Node {first_node} reaction (case {first_case}): FY={:.3}, MZ={:.3}",
            rxn.fy, rxn.mz
        ),
        Err(err) => println!("Node {first_node} reaction unavailable (not supported?): {err}"),
    }

    let forces = out.member_end_forces(
        first_beam,
        MemberEnd::Start,
        first_case,
        CoordinateSystem::Local,
    )?;
    println!(
        "Beam {first_beam} start end forces (local, case {first_case}): FX={:.3}, FY={:.3}, MZ={:.3}",
        forces.fx, forces.fy, forces.mz
    );

    let mz = out.min_max_bending_moment(first_beam, MomentDirection::Mz, first_case)?;
    println!(
        "Beam {first_beam} Mz extrema (case {first_case}): min={:.3} @ {:.3}, max={:.3} @ {:.3}",
        mz.min, mz.min_position, mz.max, mz.max_position
    );

    match out.member_steel_design_ratio(first_beam) {
        Ok(ratio) => println!("Beam {first_beam} steel design ratio: {ratio:.4}"),
        Err(err) => println!("Beam {first_beam} steel design ratio unavailable: {err}"),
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
            eprintln!("smoke_output failed: {err}");
            ExitCode::FAILURE
        }
    }
}

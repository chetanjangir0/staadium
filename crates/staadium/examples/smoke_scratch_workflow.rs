//! End-to-end live scratch-model workflow test:
//! creates a new scratch `.std` file, builds a portal frame, assigns
//! sections/materials/supports/loads, runs analysis, reads results, and closes the scratch file.

use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    BeamId, CoordinateSystem, EnvelopeType, Force6, ForceUnit, GlobalAxis, LengthUnit, LoadCaseId,
    MemberEnd, MemberLoadDirection, MomentDirection, NodeId, Point3, PrintOption, ProfileSpecType,
    Result, SectionCountry, Staadium,
};

fn build_portal_frame(staad: &Staadium) -> Result<LoadCaseId> {
    let geom = staad.geometry()?;
    geom.create_node(1, Point3::new(0.0, 0.0, 0.0))?;
    geom.create_node(2, Point3::new(6.0, 0.0, 0.0))?;
    geom.create_node(3, Point3::new(0.0, 4.0, 0.0))?;
    geom.create_node(4, Point3::new(6.0, 4.0, 0.0))?;
    println!("After CreateNode  : node_count={}", geom.node_count()?);

    geom.create_beam(1, 1, 3)?;
    geom.create_beam(2, 2, 4)?;
    geom.create_beam(3, 3, 4)?;
    println!("After CreateBeam  : beam_count={}", geom.beam_count()?);

    let prop = staad.property()?;
    let sec_id = prop.create_beam_property_from_table(
        SectionCountry::Indian,
        "ISMB300",
        ProfileSpecType::Standard,
        0.0,
        0.0,
    )?;
    println!("Created section   : {sec_id}");
    let all_beams = [BeamId(1), BeamId(2), BeamId(3)];
    prop.assign_beam_property(&all_beams, sec_id)?;
    prop.assign_material_to_members("STEEL", &all_beams)?;

    let sup = staad.support()?;
    let fixed = sup.create_support_fixed()?;
    println!("Created support   : {fixed}");
    sup.assign_support_to_entity_list(fixed, &[1, 2])?;
    println!("Support count     : {}", sup.support_count()?);

    let load = staad.load()?;
    let dl = load.create_primary_load("DEAD LOAD")?;
    println!("Created primary   : {dl}");
    load.set_load_active(dl)?;
    load.add_self_weight(GlobalAxis::Y, -1.0)?;
    load.add_nodal_load(
        &[NodeId(3)],
        Force6 {
            fx: 20.0,
            fy: 0.0,
            fz: 0.0,
            mx: 0.0,
            my: 0.0,
            mz: 0.0,
        },
    )?;
    load.add_member_uniform_force(
        &[BeamId(3)],
        MemberLoadDirection::GlobalY,
        -15.0,
        0.0,
        0.0,
        0.0,
    )?;

    let combo = load.create_load_combination("1.5DL", 101)?;
    load.add_load_and_factor_to_combination(combo, dl, 1.5)?;
    load.create_load_envelope(1, EnvelopeType::Strength, &[combo])?;
    staad.command()?.perform_analysis(PrintOption::None)?;
    staad.save_model(true)?;
    Ok(combo)
}

fn verify_results(staad: &Staadium, combo: LoadCaseId) -> Result<()> {
    let out = staad.output()?;
    for _ in 0..40 {
        if out.are_results_available()? {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    println!("Results available : {}", out.are_results_available()?);
    let disp3 = out.node_displacements(3, combo)?;
    println!("Node 3 disp (101) : dx={:.6}, dy={:.6}", disp3.dx, disp3.dy);
    let rxn1 = out.support_reactions(1, combo)?;
    println!(
        "Node 1 rxn (101)  : FX={:.3}, FY={:.3}, MZ={:.3}",
        rxn1.fx, rxn1.fy, rxn1.mz
    );
    let f3 = out.member_end_forces(3, MemberEnd::Start, combo, CoordinateSystem::Local)?;
    println!(
        "Beam 3 forces     : FX={:.3}, FY={:.3}, MZ={:.3}",
        f3.fx, f3.fy, f3.mz
    );
    let mz3 = out.min_max_bending_moment(3, MomentDirection::Mz, combo)?;
    println!("Beam 3 Mz extrema : min={:.3}, max={:.3}", mz3.min, mz3.max);

    let load = staad.load()?;
    println!("Envelope IDs      : {:?}", load.envelope_ids()?);
    println!("Envelope 1 cases  : {:?}", load.envelope_load_cases(1)?);
    Ok(())
}

fn run() -> Result<()> {
    let scratch_path = env::args().nth(1).unwrap_or_else(|| {
        let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
        format!(r"{temp_dir}\staadium_scratch_portal.std")
    });

    println!("Connecting to STAAD.Pro...");
    let staad = staadium::connect().or_else(|_| staadium::launch_new())?;
    staad.set_silent_mode(true)?;

    println!("Creating scratch model: {scratch_path}");
    let _ = staad.close_staad_file();
    thread::sleep(Duration::from_millis(500));
    staad.new_staad_file(&scratch_path, &LengthUnit::Meter, &ForceUnit::KiloNewton)?;
    for _ in 0..40 {
        if !staad.staad_file(true)?.is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    println!("Active file now   : {}", staad.staad_file(true)?);

    let combo = build_portal_frame(&staad)?;
    println!("Running analysis...");
    let status = staad.analyze_ex(true, false, true)?;
    println!("AnalyzeEx status  : {status:?}");
    println!("Analysis report   : {:?}", staad.analysis_status(None)?);

    verify_results(&staad, combo)?;
    staad.close_staad_file()?;
    println!("Scratch workflow completed cleanly.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_scratch_workflow failed: {err}");
            ExitCode::FAILURE
        }
    }
}

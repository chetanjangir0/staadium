//! Live Windows COM verification of `OSOutput` subsystems inside a disposable scratch `.std` model.
//!
//! Launches `STAAD.Pro` (or attaches if already running), creates `%TEMP%\staadium_live_output.std`,
//! builds minimal frame + plate + solid geometry, runs analysis, and exercises `OSOutput`
//! queries against the live `OpenSTAAD` COM server.

use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    BeamId, CoordinateSystem, CutLineSpec, DesignCommand, ElementPressureSpec, Force6, ForceUnit,
    GlobalAxis, LengthUnit, LoadCaseId, MemberEnd, MemberLoadDirection, MomentDirection, NodeId,
    PlateId, PlateIncidence, Point3, PrintOption, ProfileSpecType, Result, SectionCountry,
    ShearDirection, SolidId, SolidIncidence, Staadium,
};

fn check<T: std::fmt::Debug>(label: &str, res: Result<T>) {
    match res {
        Ok(val) => println!("  [OK]   {label}: {val:?}"),
        Err(err) => println!("  [ERR]  {label}: {err}"),
    }
}

fn setup_scratch_model(
    scratch_path: &str,
) -> Result<(Staadium, PlateId, SolidId, LoadCaseId, LoadCaseId)> {
    let staad = staadium::connect().or_else(|_| staadium::launch_new())?;
    let _ = staad.set_silent_mode(true);
    let _ = staad.close_staad_file();
    thread::sleep(Duration::from_millis(400));

    let _ = std::fs::remove_file(scratch_path);
    staad.new_staad_file(scratch_path, &LengthUnit::Meter, &ForceUnit::KiloNewton)?;
    for _ in 0..40 {
        if !staad.staad_file(true)?.is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    println!("Active scratch file   : {}", staad.staad_file(true)?);
    let _ = staad.set_silent_mode(true);

    let (plate_id, solid_id) = build_geometry(&staad)?;
    assign_properties_and_supports(&staad, plate_id, solid_id)?;
    let (dl, combo) = assign_loads_and_commands(&staad, plate_id)?;
    Ok((staad, plate_id, solid_id, dl, combo))
}

fn build_geometry(staad: &Staadium) -> Result<(PlateId, SolidId)> {
    let g = staad.geometry()?;
    let _ = g.add_multiple_nodes(&[
        // Portal frame: nodes 1..=4
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(6.0, 0.0, 0.0),
        Point3::new(0.0, 4.0, 0.0),
        Point3::new(6.0, 4.0, 0.0),
        // Cantilever wall plate: nodes 5..=8
        Point3::new(0.0, 0.0, 4.0),
        Point3::new(4.0, 0.0, 4.0),
        Point3::new(4.0, 3.0, 4.0),
        Point3::new(0.0, 3.0, 4.0),
        // Unit solid cube: nodes 9..=16
        Point3::new(0.0, 0.0, 8.0),
        Point3::new(1.0, 0.0, 8.0),
        Point3::new(1.0, 0.0, 9.0),
        Point3::new(0.0, 0.0, 9.0),
        Point3::new(0.0, 1.0, 8.0),
        Point3::new(1.0, 1.0, 8.0),
        Point3::new(1.0, 1.0, 9.0),
        Point3::new(0.0, 1.0, 9.0),
    ])?;
    g.create_beam(1, 1, 3)?;
    g.create_beam(2, 2, 4)?;
    g.create_beam(3, 3, 4)?;
    let plate_id = g.add_plate(PlateIncidence::quad(
        NodeId(5),
        NodeId(6),
        NodeId(7),
        NodeId(8),
    ))?;
    let solid_id = g.add_solid(SolidIncidence::hexahedron([
        NodeId(9),
        NodeId(10),
        NodeId(11),
        NodeId(12),
        NodeId(13),
        NodeId(14),
        NodeId(15),
        NodeId(16),
    ]))?;
    println!(
        "Model entities        : nodes={}, beams={}, plates={}, solids={} (plate {plate_id}, solid {solid_id})",
        g.node_count()?,
        g.beam_count()?,
        g.plate_count()?,
        g.solid_count()?
    );
    Ok((plate_id, solid_id))
}

fn assign_properties_and_supports(
    staad: &Staadium,
    plate_id: PlateId,
    solid_id: SolidId,
) -> Result<()> {
    let p = staad.property()?;
    let sec = p.create_beam_property_from_table(
        SectionCountry::Indian,
        "ISMB300",
        ProfileSpecType::Standard,
        0.0,
        0.0,
    )?;
    let beams = [BeamId(1), BeamId(2), BeamId(3)];
    p.assign_beam_property(&beams, sec)?;
    println!("Beam prop assigned.");
    let thk = p.create_plate_thickness_property([0.25; 4])?;
    println!("Plate thk prop: {thk}");
    p.assign_plate_thickness(&[plate_id], thk)?;
    println!("Plate thk assigned.");
    check(
        "assign_material(STEEL, beams)",
        p.assign_material_to_members("STEEL", &beams),
    );
    check(
        "assign_material_to_plates(CONCRETE)",
        p.assign_material_to_plates("CONCRETE", &[plate_id]),
    );
    check(
        "assign_material_to_solids(CONCRETE)",
        p.assign_material_to_solids("CONCRETE", &[solid_id]),
    );

    let s = staad.support()?;
    let fixed = s.create_support_fixed()?;
    println!("Fixed support: {fixed}");
    s.assign_support_to_entity_list(fixed, &[1, 2, 5, 6, 9, 10, 11, 12])?;
    println!("Properties & supports assigned.");
    Ok(())
}

fn assign_loads_and_commands(
    staad: &Staadium,
    plate_id: PlateId,
) -> Result<(LoadCaseId, LoadCaseId)> {
    let l = staad.load()?;
    let dl = l.create_primary_load("DEAD LOAD")?;
    l.set_load_active(dl)?;
    l.add_self_weight(GlobalAxis::Y, -1.0)?;
    l.add_nodal_load(
        &[NodeId(3), NodeId(7), NodeId(8), NodeId(13), NodeId(14)],
        Force6 {
            fx: 10.0,
            fy: -25.0,
            fz: 5.0,
            mx: 0.0,
            my: 0.0,
            mz: 0.0,
        },
    )?;
    l.add_member_uniform_force(
        &[BeamId(3)],
        MemberLoadDirection::GlobalY,
        -15.0,
        0.0,
        0.0,
        0.0,
    )?;
    l.add_element_pressure(
        &[plate_id],
        &ElementPressureSpec {
            direction: MemberLoadDirection::GlobalZ,
            pressure: 5.0,
            x1: 0.0,
            y1: 0.0,
            x2: 0.0,
            y2: 0.0,
        },
    )?;

    let combo = l.create_load_combination("1.5DL", 101)?;
    l.add_load_and_factor_to_combination(combo, dl, 1.5)?;

    let cmd = staad.command()?;
    cmd.perform_analysis(PrintOption::None)?;
    let dgn = staad.design()?;
    if let Ok(brief) = dgn.create_design_brief(1011) {
        let _ = dgn.assign_design_command(
            brief,
            DesignCommand::CheckCode,
            &[BeamId(1), BeamId(2), BeamId(3)],
        );
    }
    staad.save_model(true)?;
    Ok((dl, combo))
}

fn verify_units_and_nodal(staad: &Staadium, dl: LoadCaseId, combo: LoadCaseId) -> Result<()> {
    let out = staad.output()?;
    println!("-- Units --");
    check("dimension", out.output_unit_for_dimension());
    check("section_dimension", out.output_unit_for_section_dimension());
    check("section_area", out.output_unit_for_section_area());
    check("section_inertia", out.output_unit_for_section_inertia());
    check("section_modulus", out.output_unit_for_section_modulus());
    check("density", out.output_unit_for_density());
    check("displacement", out.output_unit_for_displacement());
    check("rotation", out.output_unit_for_rotation());
    check("force", out.output_unit_for_force());
    check("moment", out.output_unit_for_moment());
    check("distributed_force", out.output_unit_for_distributed_force());
    check(
        "distributed_moment",
        out.output_unit_for_distributed_moment(),
    );
    check("stress", out.output_unit_for_stress());

    println!("-- Nodal & Static Check --");
    check("node_displacements(3)", out.node_displacements(3, combo));
    check("support_reactions(1)", out.support_reactions(1, combo));
    check("static_check_result(dl)", out.static_check_result(dl));
    Ok(())
}

fn verify_members(staad: &Staadium, combo: LoadCaseId) -> Result<()> {
    let out = staad.output()?;
    println!("-- Members --");
    check(
        "member_end_displacements(3)",
        out.member_end_displacements(3, MemberEnd::End, combo),
    );
    check(
        "member_end_forces(3)",
        out.member_end_forces(3, MemberEnd::Start, combo, CoordinateSystem::Local),
    );
    check(
        "min_max_bending_moment(3)",
        out.min_max_bending_moment(3, MomentDirection::Mz, combo),
    );
    check(
        "min_max_shear_force(3)",
        out.min_max_shear_force(3, ShearDirection::Fy, combo),
    );
    check("min_max_axial_force(1)", out.min_max_axial_force(1, combo));
    check(
        "max_section_displacement(3)",
        out.max_section_displacement(3, GlobalAxis::Y, combo),
    );
    check("max_beam_stresses(3)", out.max_beam_stresses(3, combo));
    check(
        "intermediate_member_trans_displacements(3, 3.0)",
        out.intermediate_member_trans_displacements(3, 3.0, combo),
    );
    check(
        "intermediate_member_abs_trans_displacements(3, 3.0)",
        out.intermediate_member_abs_trans_displacements(3, 3.0, combo),
    );
    check(
        "intermediate_member_forces_at_distance(3, 3.0)",
        out.intermediate_member_forces_at_distance(3, 3.0, combo),
    );
    check(
        "intermediate_deflection_at_distance(3, 3.0)",
        out.intermediate_deflection_at_distance(3, 3.0, combo),
    );
    Ok(())
}

fn verify_plates(
    staad: &Staadium,
    plate_id: PlateId,
    dl: LoadCaseId,
    combo: LoadCaseId,
) -> Result<()> {
    let out = staad.output()?;
    println!("-- Plates --");
    check(
        "plate_center_stresses_and_moments",
        out.plate_center_stresses_and_moments(plate_id, dl),
    );
    check(
        "plate_center_normal_principal_stresses",
        out.plate_center_normal_principal_stresses(plate_id, dl),
    );
    check("plate_center_forces", out.plate_center_forces(plate_id, dl));
    check(
        "plate_center_moments",
        out.plate_center_moments(plate_id, dl),
    );
    check(
        "plate_center_principal_stresses_and_angles",
        out.plate_center_principal_stresses_and_angles(plate_id, dl),
    );
    check(
        "plate_center_principal_stresses_and_angles_ex",
        out.plate_center_principal_stresses_and_angles_ex(plate_id, dl),
    );
    check(
        "plate_center_von_mises_stresses",
        out.plate_center_von_mises_stresses(plate_id, dl),
    );
    check(
        "plate_corner_forces",
        out.plate_corner_forces(plate_id, 5, dl),
    );
    check(
        "plate_stress_at_point",
        out.plate_stress_at_point(
            plate_id,
            dl,
            Point3::new(2.0, 1.5, 4.0),
            Point3::new(2.0, 3.0, 4.0),
        ),
    );
    check(
        "resultant_force_along_line_for_plate_list",
        out.resultant_force_along_line_for_plate_list(
            &[plate_id],
            &[dl, combo],
            CutLineSpec {
                start_point: Point3::new(0.0, 1.5, 4.0),
                end_point: Point3::new(4.0, 1.5, 4.0),
                coordinate_system: CoordinateSystem::Global,
                origin_node: NodeId(5),
                second_node: NodeId(6),
                third_node: NodeId(8),
            },
        ),
    );
    Ok(())
}

fn verify_solids_and_design(staad: &Staadium, solid_id: SolidId, dl: LoadCaseId) -> Result<()> {
    let out = staad.output()?;
    println!("-- Solids & Dynamic/Design Flags --");
    check(
        "solid_normal_stresses",
        out.solid_normal_stresses(solid_id, 9, dl),
    );
    check(
        "solid_shear_stresses",
        out.solid_shear_stresses(solid_id, 9, dl),
    );
    check(
        "solid_principal_stresses",
        out.solid_principal_stresses(solid_id, 9, dl),
    );
    check(
        "solid_von_mises_stresses",
        out.solid_von_mises_stresses(solid_id, 9, dl),
    );
    check("extracted_mode_count", out.extracted_mode_count());
    check(
        "is_buckling_analysis_results_available",
        out.is_buckling_analysis_results_available(),
    );
    check("buckling_factor_count", out.buckling_factor_count());
    check(
        "is_multiple_member_steel_design_results_available",
        out.is_multiple_member_steel_design_results_available(),
    );
    check(
        "steel_design_parameter_block_count",
        out.steel_design_parameter_block_count(),
    );
    check(
        "member_steel_design_ratio(1)",
        out.member_steel_design_ratio(1),
    );
    check(
        "member_design_section_name(1)",
        out.member_design_section_name(1),
    );
    check(
        "member_steel_design_results(1)",
        out.member_steel_design_results(1),
    );
    check(
        "member_steel_design_min_failure_ratio",
        out.member_steel_design_min_failure_ratio(),
    );
    check(
        "member_steel_design_max_failure_ratio",
        out.member_steel_design_max_failure_ratio(),
    );
    Ok(())
}

fn run() -> Result<()> {
    let scratch_path = env::args().nth(1).unwrap_or_else(|| {
        let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
        format!(r"{temp_dir}\staadium_live_output.std")
    });
    println!("Scratch model path    : {scratch_path}");
    let (staad, plate_id, solid_id, dl, combo) = setup_scratch_model(&scratch_path)?;

    println!("Running analysis...");
    let status = staad.analyze_ex(true, false, true)?;
    println!("AnalyzeEx status      : {status:?}");
    check("analysis_errors", staad.analysis_error_messages(None));
    let out = staad.output()?;
    for _ in 0..40 {
        if out.are_results_available()? {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    println!("Results available     : {}", out.are_results_available()?);

    verify_units_and_nodal(&staad, dl, combo)?;
    verify_members(&staad, combo)?;
    verify_plates(&staad, plate_id, dl, combo)?;
    verify_solids_and_design(&staad, solid_id, dl)?;

    let _ = staad.close_staad_file();
    println!("Live OSOutput verification completed.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_output_full failed: {err}");
            ExitCode::FAILURE
        }
    }
}

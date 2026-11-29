//! Live Windows COM verification of `OSLoad` subsystems inside a disposable scratch `.std` model.
//!
//! Launches `STAAD.Pro` (or attaches if already running), creates `%TEMP%\staadium_live_load.std`,
//! builds minimal frame + plate geometry, and exercises `OSLoad` subsystems against the live
//! `OpenSTAAD` COM server. Pass `--delete-probes` to also invoke UI-confirming `Delete*` calls.

use std::env;
use std::io::Write;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    Asce7BuildingClass, Asce7Code, Asce7StructureType, Asce7WallWindProfileSpec,
    Asce7WindDefinitionSpec, AsdStrengthType, AutoCombinationRepeatSpec, AutoRepeatNotionalOptions,
    AxisBounds3, BeamId, BeamIncidence, DirectAnalysisParamType, ElementPressureSpec,
    ElementTrapezoidalPressureSpec, ElementTrapezoidalVaryDirection, EnvelopeType,
    FloorLoadDirection, FloorLoadRangeType, FloorLoadSpec, FloorLoadTarget, Force6, ForceUnit,
    GlobalAxis, LengthUnit, LoadCaseId, LoadFactorPair, LoadItemKind, LoadListType, LoadType,
    MemberLoadDirection, ModalCombinationRule, NodeId, NotionalAxisOption, NotionalLoadDirection,
    NotionalLoadEntry, PlateId, PlateIncidence, Point3, ProfileSpecType, ResponseSpectrumCode,
    ResponseSpectrumSpec, Result, SectionCountry, SeismicCode, SeismicMemberWeightCode,
    SeismicMemberWeightKind, SeismicMemberWeightSpec, Staadium, WallAreaDirection, WindDirection,
    WindExposureCategory, WindIntensityPoint, WindLoadSpec, WindWallType,
};

fn setup_scratch_model(scratch_path: &str) -> Result<(Staadium, PlateId)> {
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

    let (plate_id, beam_ids) = create_scratch_geometry(&staad)?;
    assign_scratch_properties_and_supports(&staad, &beam_ids, plate_id)?;
    Ok((staad, plate_id))
}

fn create_scratch_geometry(staad: &Staadium) -> Result<(PlateId, [BeamId; 8])> {
    let g = staad.geometry()?;
    let _ = g.add_multiple_nodes(&[
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 4.0),
        Point3::new(0.0, 0.0, 4.0),
        Point3::new(0.0, 3.0, 0.0),
        Point3::new(4.0, 3.0, 0.0),
        Point3::new(4.0, 3.0, 4.0),
        Point3::new(0.0, 3.0, 4.0),
        Point3::new(1.0, 3.0, 1.0),
        Point3::new(3.0, 3.0, 1.0),
        Point3::new(3.0, 3.0, 3.0),
        Point3::new(1.0, 3.0, 3.0),
    ])?;
    println!("Nodes added           : {}", g.node_count()?);

    let beam_ids = [
        BeamId(1),
        BeamId(2),
        BeamId(3),
        BeamId(4),
        BeamId(5),
        BeamId(6),
        BeamId(7),
        BeamId(8),
    ];
    let pairs = [
        (1, 5),
        (2, 6),
        (3, 7),
        (4, 8),
        (5, 6),
        (6, 7),
        (7, 8),
        (8, 5),
    ];
    let defs: Vec<_> = beam_ids
        .into_iter()
        .zip(pairs)
        .map(|(id, (a, b))| {
            (
                id,
                BeamIncidence {
                    start: NodeId(a),
                    end: NodeId(b),
                },
            )
        })
        .collect();
    g.create_multiple_beams(&defs)?;

    let plate_id = g.add_plate(PlateIncidence::quad(
        NodeId(5),
        NodeId(6),
        NodeId(7),
        NodeId(8),
    ))?;
    println!("Beams / Plate added   : {} / {plate_id}", g.beam_count()?);
    Ok((plate_id, beam_ids))
}

fn assign_scratch_properties_and_supports(
    staad: &Staadium,
    beam_ids: &[BeamId],
    plate_id: PlateId,
) -> Result<()> {
    let p = staad.property()?;
    let sec = p.create_beam_property_from_table(
        SectionCountry::Indian,
        "ISMB300",
        ProfileSpecType::Standard,
        0.0,
        0.0,
    )?;
    println!("Beam section created  : {sec}");
    p.assign_beam_property(beam_ids, sec)?;
    let _ = p.assign_material_to_members("STEEL", beam_ids);
    if let Ok(thk) = p.create_plate_thickness_property([0.2; 4]) {
        println!("Plate thickness prop  : {thk}");
        check(
            "assign_plate_thickness",
            p.assign_plate_thickness(&[plate_id], thk),
        );
    }

    let sup = staad.support()?;
    let pinned = sup.create_support_pinned()?;
    sup.assign_support_to_entity_list(pinned, &[1, 2, 3, 4])?;
    println!("Supports assigned     : {pinned}");
    Ok(())
}

fn check<T: std::fmt::Debug>(label: &str, res: Result<T>) {
    match res {
        Ok(v) => println!("[OK]   {label:<46} => {v:?}"),
        Err(e) => println!("[ERR]  {label:<46} => {e}"),
    }
    let _ = std::io::stdout().flush();
}

fn verify_cases_and_attributes(staad: &Staadium) -> Result<(LoadCaseId, LoadCaseId, LoadCaseId)> {
    let load = staad.load()?;
    let dl = load.create_primary_load("DEAD LOAD")?;
    let ll = load.create_primary_load_ex("LIVE LOAD", LoadType::Live)?;
    let wl = load.create_primary_load_ex2("WIND LOAD", LoadType::Wind, 5)?;
    println!("Created primary cases : {dl}, {ll}, {wl}");

    let r1 = load.create_reference_load(1, "REF DEAD", LoadType::Dead)?;
    check(
        "set_reference_load_active(1)",
        load.set_reference_load_active(r1),
    );
    check(
        "reference_load_case_count",
        load.reference_load_case_count(),
    );
    check(
        "reference_load_case_numbers",
        load.reference_load_case_numbers(),
    );
    check(
        "reference_load_case_title(1)",
        load.reference_load_case_title(r1),
    );
    check("reference_load_type(1)", load.reference_load_type(r1));

    check("set_load_active(dl)", load.set_load_active(dl));
    check("active_load", load.active_load());
    check(
        "set_load_type(dl, Dead)",
        load.set_load_type(dl, LoadType::Dead),
    );
    check(
        "set_asd_load_attribute",
        load.set_asd_load_attribute(dl, AsdStrengthType::NormalWorkingStressWithPDelta, true),
    );
    check("load_attribute(dl)", load.load_attribute(dl));
    check(
        "set_lsd_load_attribute(dl)",
        load.set_lsd_load_attribute(dl),
    );

    check("primary_load_case_count", load.primary_load_case_count());
    check(
        "primary_load_case_numbers",
        load.primary_load_case_numbers(),
    );
    check("load_case_title(dl)", load.load_case_title(dl));
    check("load_type(ll)", load.load_type(ll));
    Ok((dl, ll, r1))
}

fn verify_combos_repeat_lists_envelopes(
    staad: &Staadium,
    dl: LoadCaseId,
    ll: LoadCaseId,
    r1: LoadCaseId,
    delete_probes: bool,
) -> Result<()> {
    let load = staad.load()?;
    let combo = load.create_load_combination("1.2DL+1.6LL", 101)?;
    check(
        "add_load_and_factor_to_combination(dl)",
        load.add_load_and_factor_to_combination(combo, dl, 1.2),
    );
    check(
        "add_load_and_factor_to_combination(ll)",
        load.add_load_and_factor_to_combination(combo, ll, 1.6),
    );
    check(
        "combination_load_factor_count",
        load.combination_load_factor_count(combo),
    );
    check(
        "combination_load_factors",
        load.combination_load_factors(combo),
    );
    check("is_combination_case(101)", load.is_combination_case(combo));
    check(
        "is_dynamic_load_included(dl)",
        load.is_dynamic_load_included(dl),
    );

    let rep = load.create_primary_load("REPEAT LOAD")?;
    check("set_load_active(rep)", load.set_load_active(rep));
    check(
        "add_repeat_load",
        load.add_repeat_load(&[LoadFactorPair::new(dl, 1.4), LoadFactorPair::new(ll, 1.0)]),
    );
    check("repeat_load_count", load.repeat_load_count());
    check(
        "repeat_load_factor_count(1)",
        load.repeat_load_factor_count(1),
    );
    check("repeat_load_by_index(1)", load.repeat_load_by_index(1));
    check(
        "add_reference_load",
        load.add_reference_load(&[LoadFactorPair::new(r1, 1.0)]),
    );
    check("reference_load_count", load.reference_load_count());
    check(
        "reference_load_set_count(1)",
        load.reference_load_set_count(1),
    );
    check(
        "reference_load_by_index(1)",
        load.reference_load_by_index(1),
    );

    check(
        "create_load_list",
        load.create_load_list(LoadListType::LoadList, &[dl, ll]),
    );
    check("load_list_count", load.load_list_count());
    check(
        "load_count_in_load_list(1)",
        load.load_count_in_load_list(1),
    );
    check("loads_in_load_list(1)", load.loads_in_load_list(1));
    check(
        "create_load_envelope",
        load.create_load_envelope(1, EnvelopeType::Strength, &[combo]),
    );
    check(
        "add_load_cases_to_envelope",
        load.add_load_cases_to_envelope(1, &[rep]),
    );
    check("envelope_count", load.envelope_count());
    check("envelope_ids", load.envelope_ids());
    check("load_envelope_details(1)", load.load_envelope_details(1));
    check("envelope_load_cases(1)", load.envelope_load_cases(1));
    check(
        "remove_load_cases_from_envelope",
        load.remove_load_cases_from_envelope(1, &[rep]),
    );
    if delete_probes {
        check("delete_load_envelope(1)", load.delete_load_envelope(1));
        check("delete_load_list(1)", load.delete_load_list(1));
    }
    Ok(())
}

fn verify_nodal_and_member_loads(staad: &Staadium, dl: LoadCaseId) -> Result<()> {
    let load = staad.load()?;
    load.set_load_active(dl)?;

    check("add_self_weight", load.add_self_weight(GlobalAxis::Y, -1.0));
    check(
        "add_self_weight_to_geometry",
        load.add_self_weight_to_geometry(&[5, 6], GlobalAxis::Y, -1.0),
    );
    let nodal = Force6 {
        fx: 0.0,
        fy: -10.0,
        fz: 0.0,
        mx: 0.0,
        my: 0.0,
        mz: 0.0,
    };
    check(
        "add_nodal_load",
        load.add_nodal_load(&[NodeId(5), NodeId(6)], nodal),
    );
    check("nodal_load_count(5)", load.nodal_load_count(5));
    check("nodal_loads(5)", load.nodal_loads(5));
    check(
        "add_support_displacement",
        load.add_support_displacement(&[NodeId(1)], GlobalAxis::Y, -0.005),
    );

    check(
        "add_member_uniform_force",
        load.add_member_uniform_force(
            &[BeamId(5), BeamId(6)],
            MemberLoadDirection::GlobalY,
            -12.5,
            0.0,
            0.0,
            0.0,
        ),
    );
    check("udl_loads(5)", load.udl_loads(5));
    check(
        "add_member_uniform_moment",
        load.add_member_uniform_moment(
            &[BeamId(5)],
            MemberLoadDirection::LocalZ,
            2.5,
            0.0,
            0.0,
            0.0,
        ),
    );
    check("uni_moments(5)", load.uni_moments(5));
    check(
        "add_member_conc_force",
        load.add_member_conc_force(&[BeamId(5)], MemberLoadDirection::GlobalY, -15.0, 2.0, 0.0),
    );
    check("conc_forces(5)", load.conc_forces(5));
    check(
        "add_member_conc_moment",
        load.add_member_conc_moment(&[BeamId(5)], MemberLoadDirection::LocalZ, 8.0, 2.0, 0.0),
    );
    check("conc_moments(5)", load.conc_moments(5));
    check(
        "add_member_linear_varying",
        load.add_member_linear_varying(&[BeamId(5)], MemberLoadDirection::LocalY, -1.0, -5.0, 0.0),
    );
    check("linear_varying_loads(5)", load.linear_varying_loads(5));
    check(
        "add_member_trapezoidal",
        load.add_member_trapezoidal(
            &[BeamId(5)],
            MemberLoadDirection::GlobalY,
            -2.0,
            -6.0,
            0.5,
            3.5,
        ),
    );
    check("trap_loads(5)", load.trap_loads(5));
    check(
        "add_member_area_load",
        load.add_member_area_load(&[BeamId(6)], -4.0),
    );
    check(
        "add_member_fixed_end",
        load.add_member_fixed_end(&[BeamId(6)], nodal, nodal),
    );
    check(
        "add_temperature_load",
        load.add_temperature_load(&[5], 20.0, 5.0, 0.0),
    );
    check("add_strain_load", load.add_strain_load(&[5], 0.001));
    Ok(())
}

fn verify_element_floor_and_item_queries(
    staad: &Staadium,
    dl: LoadCaseId,
    plate_id: PlateId,
) -> Result<()> {
    let load = staad.load()?;
    check(
        "add_element_pressure(full)",
        load.add_element_pressure(
            &[plate_id],
            &ElementPressureSpec {
                direction: MemberLoadDirection::GlobalY,
                pressure: -5.0,
                x1: 0.0,
                y1: 0.0,
                x2: 0.0,
                y2: 0.0,
            },
        ),
    );
    check(
        "add_element_pressure(conc LocalZ)",
        load.add_element_pressure(
            &[plate_id],
            &ElementPressureSpec {
                direction: MemberLoadDirection::LocalZ,
                pressure: -8.0,
                x1: 0.5,
                y1: 0.5,
                x2: 0.0,
                y2: 0.0,
            },
        ),
    );
    check(
        "element_pressure_loads",
        load.element_pressure_loads(plate_id),
    );
    check("element_conc_loads", load.element_conc_loads(plate_id));
    check(
        "add_element_hydrostatic_pressure(X)",
        load.add_element_hydrostatic_pressure(
            &[plate_id],
            MemberLoadDirection::LocalZ,
            GlobalAxis::X,
            -1.0,
            -10.0,
        ),
    );
    check(
        "add_element_trapezoidal_pressure",
        load.add_element_trapezoidal_pressure(
            &[plate_id],
            &ElementTrapezoidalPressureSpec {
                load_direction: MemberLoadDirection::LocalZ,
                vary_direction: ElementTrapezoidalVaryDirection::X,
                start_pressure: -2.0,
                end_pressure: -6.0,
                pressure3: 0.0,
                pressure4: 0.0,
            },
        ),
    );

    let bounds = AxisBounds3 {
        x_min: -0.1,
        x_max: 4.1,
        y_min: 2.9,
        y_max: 3.1,
        z_min: -0.1,
        z_max: 4.1,
    };
    check(
        "add_member_floor_load",
        load.add_member_floor_load(-3.0, bounds),
    );
    check(
        "add_member_floor_load_ex",
        load.add_member_floor_load_ex(&FloorLoadSpec {
            range_type: FloorLoadRangeType::YRange,
            direction: FloorLoadDirection::GlobalY,
            pressure: -2.5,
            target: FloorLoadTarget::OneWay,
            bounds,
        }),
    );
    check("influence_area", load.influence_area(bounds, GlobalAxis::Y));
    check("enclosed_zone_count", load.enclosed_zone_count());

    let item_count = load.load_items_count(dl)?;
    println!("dl item_count = {item_count}");
    for idx in 0..item_count {
        let kind = load.load_item_type(dl, idx)?;
        if matches!(kind, Some(LoadItemKind::UniformForce)) {
            check("member_load_info(UDL idx)", load.member_load_info(idx));
        }
        if matches!(kind, Some(LoadItemKind::PlatePressure)) {
            check("element_load_info(Plate idx)", load.element_load_info(idx));
        }
    }
    check("nodal_load_info(0)", load.nodal_load_info(0));
    check("member_load_info(0)", load.member_load_info(0));
    check("element_load_info(0)", load.element_load_info(0));
    Ok(())
}

fn verify_wind(staad: &Staadium, delete_probes: bool) -> Result<()> {
    let load = staad.load()?;
    check(
        "add_wind_definition(1)",
        load.add_wind_definition(1, "WIND1"),
    );
    check(
        "add_wind_intensity",
        load.add_wind_intensity(
            1,
            &[
                WindIntensityPoint {
                    intensity: 1.0,
                    height: 0.0,
                },
                WindIntensityPoint {
                    intensity: 1.5,
                    height: 3.0,
                },
            ],
        ),
    );
    check(
        "add_wind_exposure",
        load.add_wind_exposure(1, 1.0, &[NodeId(5), NodeId(6)]),
    );
    load.set_load_active(5)?;
    check(
        "add_wind_load",
        load.add_wind_load(&WindLoadSpec {
            type_no: 1,
            direction: WindDirection::GlobalX,
            factor: 1.0,
            open_structure: false,
            bounds: AxisBounds3 {
                x_min: 0.0,
                x_max: 4.0,
                y_min: 0.0,
                y_max: 3.0,
                z_min: 0.0,
                z_max: 4.0,
            },
        }),
    );

    let profile = Asce7WallWindProfileSpec {
        wind_speed: 110.0,
        building_class: Asce7BuildingClass::CategoryII,
        structure_type: Asce7StructureType::Building,
        exposure: WindExposureCategory::C,
        escarpment: false,
        units_data: [0; 8],
        escarpment_data: [0.0; 4],
        building_data: [0.0, 10.0, 4.0, 4.0, 1.0, 0.02, 0.0],
        wall_type: WindWallType::Windward,
    };
    check(
        "compute_wall_wind_pressure_profile",
        load.compute_wall_wind_pressure_profile(Asce7Code::Asce7_2010, &profile),
    );
    check(
        "compute_wall_wind_pressure_profile_asce7_2016",
        load.compute_wall_wind_pressure_profile_asce7_2016(10.0, &profile),
    );
    check(
        "add_wind_definition(2)",
        load.add_wind_definition(2, "WIND_ASCE7"),
    );
    check(
        "add_wind_definition_asce7",
        load.add_wind_definition_asce7(&Asce7WindDefinitionSpec {
            type_no: 2,
            code: Asce7Code::Asce7_2016,
            height_above_sea_level: 10.0,
            is_flexible: false,
            profile,
            factors_user_input: [0; 8],
            factors: [1.0; 8],
        }),
    );
    if delete_probes {
        check("delete_wind_definition(1)", load.delete_wind_definition(1));
    }
    Ok(())
}

fn verify_seismic(staad: &Staadium, plate_id: PlateId) -> Result<()> {
    let load = staad.load()?;

    check(
        "add_seismic_definition(IS1893_2016)",
        load.add_seismic_definition(SeismicCode::Is1893_2016, true),
    );
    check(
        "add_seismic_def_self_weight",
        load.add_seismic_def_self_weight(1.0),
    );
    check(
        "add_seismic_def_member_weight",
        load.add_seismic_def_member_weight(&SeismicMemberWeightSpec {
            seismic_code: SeismicMemberWeightCode::AutoDetect,
            kind: SeismicMemberWeightKind::Uniform,
            weight: 2.0,
            start_dist: 0.0,
            end_dist: 4.0,
            members: vec![BeamId(5)],
        }),
    );
    let _ = load.add_seismic_def_element_weight(2.0, &[plate_id]);
    let _ = load.add_seismic_def_floor_weight(&FloorLoadSpec {
        range_type: FloorLoadRangeType::YRange,
        direction: FloorLoadDirection::GlobalY,
        pressure: 1.5,
        target: FloorLoadTarget::TwoWay,
        bounds: AxisBounds3 {
            x_min: -0.1,
            x_max: 4.1,
            y_min: 2.9,
            y_max: 3.1,
            z_min: -0.1,
            z_max: 4.1,
        },
    });
    check(
        "modify_seismic_definition_param(ZONE)",
        load.modify_seismic_definition_param("ZONE", 0.24),
    );
    check(
        "add_seismic_def_wall_area",
        load.add_seismic_def_wall_area(12, WallAreaDirection::X, &[(4.0, 0.25)]),
    );
    let eq = load.create_primary_load_ex("SEISMIC X", LoadType::SeismicH)?;
    load.set_load_active(eq)?;
    check(
        "add_seismic_load",
        load.add_seismic_load(FloorLoadDirection::GlobalX, 1.0),
    );
    Ok(())
}

fn verify_notional_and_direct(
    staad: &Staadium,
    dl: LoadCaseId,
    r1: LoadCaseId,
    delete_probes: bool,
) -> Result<LoadCaseId> {
    let load = staad.load()?;
    let not_lc = load.create_primary_load("NOTIONAL")?;
    load.set_load_active(not_lc)?;
    check(
        "add_notional_load",
        load.add_notional_load(
            &[NotionalLoadEntry {
                load_case: dl,
                factor: 0.002,
                direction: NotionalLoadDirection::X,
            }],
            &[NotionalLoadEntry {
                load_case: r1,
                factor: 0.001,
                direction: NotionalLoadDirection::Z,
            }],
        ),
    );
    check("notional_load_count", load.notional_load_count());
    check("notional_load_by_index(1)", load.notional_load_by_index(1));
    check(
        "add_direct_analysis_parameter(Flex)",
        load.add_direct_analysis_parameter(DirectAnalysisParamType::Flex, &[BeamId(1)], 0.8),
    );
    if delete_probes {
        check(
            "delete_direct_analysis_parameter(Flex)",
            load.delete_direct_analysis_parameter(DirectAnalysisParamType::Flex),
        );
        check(
            "delete_direct_analysis_definition",
            load.delete_direct_analysis_definition(),
        );
    }
    Ok(not_lc)
}

fn verify_spectrum_and_auto(
    staad: &Staadium,
    dl: LoadCaseId,
    ll: LoadCaseId,
    r1: LoadCaseId,
    not_lc: LoadCaseId,
    delete_probes: bool,
) -> Result<()> {
    let load = staad.load()?;

    let rsa = load.create_primary_load_ex("RSA X", LoadType::SeismicH)?;
    load.set_load_active(rsa)?;
    check(
        "add_response_spectrum_load",
        load.add_response_spectrum_load(&ResponseSpectrumSpec {
            code: ResponseSpectrumCode::Custom,
            combination: ModalCombinationRule::Srss,
            set1_params: vec![
                ("X".to_string(), 1.0),
                ("ACC".to_string(), 1.0),
                ("DAM".to_string(), 1.0),
                ("DAMV".to_string(), 0.05),
                ("LIN".to_string(), 1.0),
            ],
            set2_params: vec![],
            spectral_pairs: vec![(0.0, 0.4), (0.5, 1.0), (1.0, 0.5)],
        }),
    );
    check(
        "response_spectrum_load_count",
        load.response_spectrum_load_count(rsa),
    );

    check(
        "add_auto_load_combinations",
        load.add_auto_load_combinations(
            "AISC 9th Ed",
            "2.3 LRFD General",
            &[dl, ll],
            Some(LoadCaseId(200)),
        ),
    );
    check(
        "add_auto_combination_repeat",
        load.add_auto_combination_repeat(&AutoCombinationRepeatSpec {
            code: "AISC 9th Ed".to_string(),
            category: "2.3 LRFD General".to_string(),
            load_cases: vec![dl, ll],
            start_load_case: LoadCaseId(300),
            generated_count: 2,
            include_reference: false,
            notional: Some(AutoRepeatNotionalOptions {
                factor: 0.002,
                gb50017_floor_count: None,
                x: NotionalAxisOption::Positive,
                z: NotionalAxisOption::None,
            }),
        }),
    );
    check("begin_load_merging", load.begin_load_merging());
    check(
        "split_loads_on_beam",
        load.split_loads_on_beam(BeamId(5), BeamId(7)),
    );
    check("end_load_merging", load.end_load_merging());

    if delete_probes {
        check(
            "clear_primary_load_cases",
            load.clear_primary_load_cases(&[not_lc], false),
        );
        check(
            "clear_reference_load_cases",
            load.clear_reference_load_cases(&[r1]),
        );
        check(
            "delete_primary_load_cases",
            load.delete_primary_load_cases(&[not_lc], false),
        );
        check(
            "delete_reference_load_cases",
            load.delete_reference_load_cases(&[r1]),
        );
    }
    Ok(())
}

fn run() -> Result<()> {
    let mut delete_probes = false;
    let mut scratch_arg = None;
    for arg in env::args().skip(1) {
        if arg == "--delete-probes" {
            delete_probes = true;
        } else {
            scratch_arg = Some(arg);
        }
    }
    let scratch_path = scratch_arg.unwrap_or_else(|| {
        let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
        format!(r"{temp_dir}\staadium_live_load.std")
    });
    println!("Scratch model path    : {scratch_path}");
    let (staad, plate_id) = setup_scratch_model(&scratch_path)?;

    let (dl, ll, r1) = verify_cases_and_attributes(&staad)?;
    verify_combos_repeat_lists_envelopes(&staad, dl, ll, r1, delete_probes)?;
    verify_nodal_and_member_loads(&staad, dl)?;
    verify_element_floor_and_item_queries(&staad, dl, plate_id)?;
    verify_wind(&staad, delete_probes)?;
    verify_seismic(&staad, plate_id)?;
    let not_lc = verify_notional_and_direct(&staad, dl, r1, delete_probes)?;
    verify_spectrum_and_auto(&staad, dl, ll, r1, not_lc, delete_probes)?;

    let _ = staad.close_staad_file();
    println!("Live OSLoad verification completed.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_load_full failed: {err}");
            ExitCode::FAILURE
        }
    }
}

//! Live Windows COM verification of `OSProperty` subsystems inside a disposable scratch `.std` model.
//!
//! Launches `STAAD.Pro` (or attaches if already running), creates `%TEMP%\staadium_live_property.std`,
//! builds minimal frame + plate + solid geometry, and exercises `OSProperty` creation, assignment,
//! query, and removal methods against the live `OpenSTAAD` COM server.

use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    AssignProfileType, BeamId, CableSpecKind, CableTensionEnd, ConcreteMaterialSpec,
    ControlDependentRigidType, CoordinateSystem, FireProofingType, ForceUnit,
    IsotropicMaterialExSpec, IsotropicMaterialSpec, IsotropicMaterialType, LengthUnit, MemberEnd,
    NodeId, PhysicalMaterialSpec, PlateId, PlateIncidence, Point3, PrismaticGeneralSpec,
    ProfileSpecType, Property, PropertyId, Result, SectionCountry, SolidId, SolidIncidence,
    SolidShapeType, Staadium, SteelMaterialSpec, TaperedISpec, TaperedTubeType, UptAngleSpec,
    UptChannelSpec, UptDoubleAngleSpec, UptGeneralSpec, UptISectionSpec, UptPipeSpec,
    UptPrismaticSpec, UptTableType, UptTeeSpec, UptTubeSpec, UptWideFlangeSpec,
    UptWideFlangeUnequalSpec,
};

fn check<T: std::fmt::Debug>(label: &str, res: Result<T>) -> Option<T> {
    match res {
        Ok(val) => {
            println!("  [OK]   {label}: {val:?}");
            Some(val)
        }
        Err(err) => {
            println!("  [ERR]  {label}: {err}");
            None
        }
    }
}

fn setup_scratch_model(scratch_path: &str) -> Result<(Staadium, PlateId, SolidId)> {
    let staad = if let Ok(s) = staadium::connect() {
        s
    } else {
        let s = staadium::launch_new()?;
        thread::sleep(Duration::from_secs(6));
        s
    };
    let _ = staad.set_silent_mode(true);
    let _ = staad.close_staad_file();
    thread::sleep(Duration::from_millis(600));

    let _ = std::fs::remove_file(scratch_path);
    staad.new_staad_file(scratch_path, &LengthUnit::Meter, &ForceUnit::KiloNewton)?;
    let mut active = String::new();
    for _ in 0..80 {
        active = staad.staad_file(true)?;
        if !active.is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    if active.is_empty() {
        return Err(staadium::Error::from_openstaad_code(-1));
    }
    println!("Active scratch file   : {active}");
    let _ = staad.set_silent_mode(true);

    let g = staad.geometry()?;
    let _ = g.add_multiple_nodes(&[
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(6.0, 0.0, 0.0),
        Point3::new(0.0, 4.0, 0.0),
        Point3::new(6.0, 4.0, 0.0),
        Point3::new(12.0, 0.0, 0.0),
        Point3::new(12.0, 4.0, 0.0),
        Point3::new(0.0, 0.0, 5.0),
        Point3::new(4.0, 0.0, 5.0),
        Point3::new(4.0, 3.0, 5.0),
        Point3::new(0.0, 3.0, 5.0),
        Point3::new(0.0, 0.0, 9.0),
        Point3::new(1.0, 0.0, 9.0),
        Point3::new(1.0, 0.0, 10.0),
        Point3::new(0.0, 0.0, 10.0),
        Point3::new(0.0, 1.0, 9.0),
        Point3::new(1.0, 1.0, 9.0),
        Point3::new(1.0, 1.0, 10.0),
        Point3::new(0.0, 1.0, 10.0),
    ])?;
    g.create_beam(1, 1, 3)?;
    g.create_beam(2, 2, 4)?;
    g.create_beam(3, 3, 4)?;
    g.create_beam(4, 5, 6)?;
    g.create_beam(5, 4, 6)?;
    let plate_id = g.add_plate(PlateIncidence::quad(
        NodeId(7),
        NodeId(8),
        NodeId(9),
        NodeId(10),
    ))?;
    let solid_id = g.add_solid(SolidIncidence::hexahedron([
        NodeId(11),
        NodeId(12),
        NodeId(13),
        NodeId(14),
        NodeId(15),
        NodeId(16),
        NodeId(17),
        NodeId(18),
    ]))?;
    Ok((staad, plate_id, solid_id))
}

fn verify_table_sections(p: &Property) -> PropertyId {
    println!("\n-- Table Sections --");
    let beam_sec = check(
        "create_beam_property_from_table(ISMB300)",
        p.create_beam_property_from_table(
            SectionCountry::Indian,
            "ISMB300",
            ProfileSpecType::Standard,
            0.0,
            0.0,
        ),
    )
    .unwrap_or(PropertyId(1));
    check(
        "create_angle_property_from_table",
        p.create_angle_property_from_table(
            SectionCountry::Indian,
            "ISA50X50X6",
            ProfileSpecType::Standard,
            0.0,
        ),
    );
    check(
        "create_channel_property_from_table",
        p.create_channel_property_from_table(
            SectionCountry::Indian,
            "ISMC200",
            ProfileSpecType::Standard,
            0.0,
        ),
    );
    check(
        "create_tube_property_from_table",
        p.create_tube_property_from_table(
            SectionCountry::American,
            "HSST4X4X0.25",
            ProfileSpecType::Standard,
            0.0,
            0.0,
            0.0,
        ),
    );
    check(
        "create_pipe_property_from_table",
        p.create_pipe_property_from_table(
            SectionCountry::American,
            "PIPS10",
            ProfileSpecType::Standard,
            0.0,
            0.0,
        ),
    );
    check(
        "create_tee_property_from_table",
        p.create_tee_property_from_table(
            SectionCountry::Indian,
            "ISNT100",
            ProfileSpecType::Standard,
        ),
    );
    check(
        "create_beam_property_from_table_ex",
        p.create_beam_property_from_table_ex(
            SectionCountry::Dutch,
            "HE100A",
            SolidShapeType::PlateStrip,
        ),
    );
    check(
        "create_wide_flange_property_from_table",
        p.create_wide_flange_property_from_table(
            SectionCountry::American,
            "W14X90",
            ProfileSpecType::Standard,
            &[],
        ),
    );
    beam_sec
}

fn verify_prismatic_and_tapered_sections(p: &Property) {
    println!("\n-- Prismatic / Tapered Sections --");
    check(
        "create_prismatic_rectangle_property",
        p.create_prismatic_rectangle_property(0.4, 0.3),
    );
    check(
        "create_prismatic_circle_property",
        p.create_prismatic_circle_property(0.35),
    );
    check(
        "create_prismatic_tee_property",
        p.create_prismatic_tee_property(0.5, 0.3, 0.4, 0.1),
    );
    check(
        "create_prismatic_trapezoidal_property",
        p.create_prismatic_trapezoidal_property(0.5, 0.3, 0.2),
    );
    check(
        "create_prismatic_general_property",
        p.create_prismatic_general_property(&PrismaticGeneralSpec {
            ax: 0.02,
            ay: 0.01,
            az: 0.01,
            ix: 1e-5,
            iy: 2e-4,
            iz: 4e-4,
            yd: 0.3,
            zd: 0.2,
            yb: 0.0,
            zb: 0.0,
        }),
    );
    check(
        "create_tapered_i_property",
        p.create_tapered_i_property(&TaperedISpec {
            start_depth: 0.5,
            web_thickness: 0.01,
            end_depth: 0.35,
            top_flange_width: 0.2,
            top_flange_thickness: 0.015,
            bottom_flange_width: None,
            bottom_flange_thickness: None,
        }),
    );
    check(
        "create_tapered_tube_property",
        p.create_tapered_tube_property(TaperedTubeType::Octagonal, 0.4, 0.3, 0.01),
    );
    check(
        "create_assign_profile_property",
        p.create_assign_profile_property(AssignProfileType::Beam),
    );
}

fn verify_section_queries(p: &Property, beam_sec: PropertyId) {
    println!("\n-- Section Queries & DB --");
    let beams = [BeamId(1), BeamId(2), BeamId(3), BeamId(4), BeamId(5)];
    check(
        "assign_beam_property",
        p.assign_beam_property(&beams, beam_sec),
    );
    check("assign_beta_angle", p.assign_beta_angle(&[BeamId(1)], 45.0));
    check("beta_angle(1)", p.beta_angle(1));
    check("beam_section_name(1)", p.beam_section_name(1));
    check(
        "beam_section_display_name(1)",
        p.beam_section_display_name(1),
    );
    check(
        "beam_section_property_type_no(1)",
        p.beam_section_property_type_no(1),
    );
    check(
        "beam_section_property_ref_no(1)",
        p.beam_section_property_ref_no(1),
    );
    check("country_table_no(1)", p.country_table_no(1));
    check("section_table_no(1)", p.section_table_no(1));
    check("beam_property(1)", p.beam_property(1));
    check("beam_property_all(1)", p.beam_property_all(1));
    check("section_property_count", p.section_property_count());
    check("section_property_ids", p.section_property_ids());
    check("section_property_name", p.section_property_name(beam_sec));
    check("section_property_type", p.section_property_type(beam_sec));
    check(
        "section_property_country",
        p.section_property_country(beam_sec),
    );
    check(
        "section_property_values",
        p.section_property_values(beam_sec),
    );
    check(
        "section_property_values_ex",
        p.section_property_values_ex(beam_sec),
    );
    check(
        "beam_section_property_values_ex(1)",
        p.beam_section_property_values_ex(1),
    );
}

fn verify_section_metadata_and_db(p: &Property, beam_sec: PropertyId) {
    println!("\n--- Sections: Metadata & DB Queries ---");
    check(
        "section_property_values_ex_count",
        p.section_property_values_ex_count(),
    );
    check(
        "section_property_assigned_beam_count",
        p.section_property_assigned_beam_count(beam_sec),
    );
    check(
        "section_property_assigned_beams",
        p.section_property_assigned_beams(beam_sec),
    );
    check(
        "alpha_angle_for_section",
        p.alpha_angle_for_section(beam_sec),
    );
    check(
        "centroid_location_for_section",
        p.centroid_location_for_section(beam_sec),
    );
    check(
        "set_property_unique_id",
        p.set_property_unique_id(beam_sec, "PROP-UID-1"),
    );
    check("property_unique_id", p.property_unique_id(beam_sec));
    check(
        "is_standard_database_section",
        p.is_standard_database_section(beam_sec),
    );
    check(
        "standard_section_database_name",
        p.standard_section_database_name(beam_sec),
    );
    check(
        "standard_section_table_name",
        p.standard_section_table_name(beam_sec),
    );
    check("standard_section_name", p.standard_section_name(beam_sec));
    check("standard_profile_db_folder", p.standard_profile_db_folder());
    check(
        "default_standard_profile_db_folder",
        p.default_standard_profile_db_folder(),
    );
    check(
        "shape_code(American, W14X90)",
        p.shape_code(SectionCountry::American, "W14X90"),
    );
    check(
        "record_for_section(American, W14X90)",
        p.record_for_section(SectionCountry::American, "W14X90"),
    );
    check(
        "published_profile_name",
        p.published_profile_name("W14X90", SectionCountry::American),
    );
    check(
        "staad_profile_name",
        p.staad_profile_name("W14X90", SectionCountry::American),
    );
}

fn verify_upt_basic(p: &Property) {
    println!("\n-- User Provided Tables (UPT) --");
    if let Some(tbl_wf) = check(
        "create_upt_table(WideFlange)",
        p.create_upt_table(UptTableType::WideFlange),
    ) {
        check(
            "add_upt_property_wide_flange",
            p.add_upt_property_wide_flange(
                tbl_wf,
                "UWF1",
                &UptWideFlangeSpec {
                    area: 0.01,
                    depth: 0.3,
                    web_thickness: 0.01,
                    top_flange_width: 0.15,
                    top_flange_thickness: 0.015,
                    torsional_constant: 1e-6,
                    moi_y: 2e-5,
                    moi_z: 1e-4,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                },
            ),
        );
        check(
            "add_upt_property_wide_flange_unequal",
            p.add_upt_property_wide_flange_unequal(
                tbl_wf,
                "UWFU1",
                &UptWideFlangeUnequalSpec {
                    ax: 0.01,
                    d: 0.3,
                    tw: 0.01,
                    wf: 0.15,
                    tf: 0.015,
                    iz: 1e-4,
                    iy: 2e-5,
                    ix: 1e-6,
                    ay: 0.0,
                    az: 0.0,
                    wf1: 0.12,
                    tf1: 0.012,
                },
            ),
        );
        check("upt_table_section_type", p.upt_table_section_type(tbl_wf));
        check("upt_table_section_count", p.upt_table_section_count(tbl_wf));
        check("upt_table_section_names", p.upt_table_section_names(tbl_wf));
        check(
            "upt_table_section_property_count",
            p.upt_table_section_property_count(tbl_wf, "UWF1"),
        );
        check(
            "upt_table_section_properties",
            p.upt_table_section_properties(tbl_wf, "UWF1"),
        );
        check(
            "create_property_from_upt_table",
            p.create_property_from_upt_table(tbl_wf, "UWF1"),
        );
    }
}

fn verify_upt_channel_and_angle(p: &Property) {
    println!("\n--- UPT: Channel & Angle ---");
    if let Some(tbl_ch) = check(
        "create_upt_table(Channel)",
        p.create_upt_table(UptTableType::Channel),
    ) {
        check(
            "add_upt_property_channel",
            p.add_upt_property_channel(
                tbl_ch,
                "UCH1",
                &UptChannelSpec {
                    area: 0.005,
                    depth: 0.2,
                    web_thickness: 0.008,
                    flange_width: 0.08,
                    flange_thickness: 0.012,
                    torsional_constant: 1e-6,
                    moi_y: 1e-5,
                    moi_z: 4e-5,
                    cz: 0.02,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                },
            ),
        );
    }
    if let Some(tbl_ang) = check(
        "create_upt_table(Angle)",
        p.create_upt_table(UptTableType::Angle),
    ) {
        check(
            "add_upt_property_angle",
            p.add_upt_property_angle(
                tbl_ang,
                "UANG1",
                &UptAngleSpec {
                    depth: 0.1,
                    width: 0.1,
                    flange_thickness: 0.01,
                    gyration_radius: 0.02,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                },
            ),
        );
    }
}

fn verify_upt_more(p: &Property) {
    if let Some(tbl_da) = check(
        "create_upt_table(DoubleAngle)",
        p.create_upt_table(UptTableType::DoubleAngle),
    ) {
        check(
            "add_upt_property_double_angle",
            p.add_upt_property_double_angle(
                tbl_da,
                "UDA1",
                &UptDoubleAngleSpec {
                    depth: 0.1,
                    width: 0.1,
                    flange_thickness: 0.01,
                    spacing: 0.01,
                    torsional_constant: 1e-6,
                    moi_y: 1e-5,
                    moi_z: 2e-5,
                    dist_z_top: 0.03,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                },
            ),
        );
    }
    if let Some(tbl_tee) = check(
        "create_upt_table(Tee)",
        p.create_upt_table(UptTableType::Tee),
    ) {
        check(
            "add_upt_property_tee",
            p.add_upt_property_tee(
                tbl_tee,
                "UTEE1",
                &UptTeeSpec {
                    area: 0.005,
                    depth: 0.2,
                    top_flange_width: 0.15,
                    top_flange_thickness: 0.012,
                    web_thickness: 0.008,
                    torsional_constant: 1e-6,
                    moi_y: 1e-5,
                    moi_z: 3e-5,
                    dist_z_top: 0.04,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                },
            ),
        );
    }
    if let Some(tbl_pipe) = check(
        "create_upt_table(Pipe)",
        p.create_upt_table(UptTableType::Pipe),
    ) {
        check(
            "add_upt_property_pipe",
            p.add_upt_property_pipe(
                tbl_pipe,
                "UPIPE1",
                &UptPipeSpec {
                    outer_diameter: 0.2,
                    inner_diameter: 0.18,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                },
            ),
        );
    }
    if let Some(tbl_tube) = check(
        "create_upt_table(Tube)",
        p.create_upt_table(UptTableType::Tube),
    ) {
        check(
            "add_upt_property_tube",
            p.add_upt_property_tube(
                tbl_tube,
                "UTUBE1",
                &UptTubeSpec {
                    area: 0.004,
                    depth: 0.15,
                    width: 0.15,
                    thickness: 0.008,
                    torsional_constant: 1e-5,
                    moi_y: 1e-5,
                    moi_z: 1e-5,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                },
            ),
        );
    }
}

fn verify_upt_general_and_queries(p: &Property) {
    if let Some(tbl_gen) = check(
        "create_upt_table(General)",
        p.create_upt_table(UptTableType::General),
    ) {
        check(
            "add_upt_property_general",
            p.add_upt_property_general(
                tbl_gen,
                "UGEN1",
                &UptGeneralSpec {
                    area: 0.01,
                    depth: 0.3,
                    thickness_parallel_depth: 0.01,
                    width: 0.15,
                    thickness_parallel_flange: 0.015,
                    torsional_constant: 1e-6,
                    moi_y: 2e-5,
                    moi_z: 1e-4,
                    section_modulus_z: 6e-4,
                    section_modulus_y: 2e-4,
                    shear_area_y: 0.003,
                    shear_area_z: 0.004,
                    plastic_modulus_z: 7e-4,
                    plastic_modulus_y: 3e-4,
                    warping_constant: 1e-8,
                    depth_of_web: 0.27,
                },
            ),
        );
        check(
            "upt_general_profile_points_count",
            p.upt_general_profile_points_count(tbl_gen, "UGEN1"),
        );
        check(
            "upt_general_stress_location_points",
            p.upt_general_stress_location_points(tbl_gen, "UGEN1"),
        );
    }
    if let Some(tbl_i) = check(
        "create_upt_table(ISection)",
        p.create_upt_table(UptTableType::ISection),
    ) {
        check(
            "add_upt_property_i_section",
            p.add_upt_property_i_section(
                tbl_i,
                "UI1",
                &UptISectionSpec {
                    depth_start: 0.4,
                    web_thickness: 0.01,
                    depth_end: 0.4,
                    top_flange_width: 0.2,
                    top_flange_thickness: 0.015,
                    bottom_flange_width: 0.2,
                    bottom_flange_thickness: 0.015,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                    torsional_constant: 1e-6,
                },
            ),
        );
    }
    if let Some(tbl_pris) = check(
        "create_upt_table(Prismatic)",
        p.create_upt_table(UptTableType::Prismatic),
    ) {
        check(
            "add_upt_property_prismatic",
            p.add_upt_property_prismatic(
                tbl_pris,
                "UPRIS1",
                &UptPrismaticSpec {
                    area: 0.01,
                    torsional_constant: 1e-6,
                    moi_y: 2e-5,
                    moi_z: 1e-4,
                    shear_area_y: 0.0,
                    shear_area_z: 0.0,
                    depth_y: 0.3,
                    depth_z: 0.2,
                },
            ),
        );
    }
    check("upt_table_count", p.upt_table_count());
    check("upt_table_ids", p.upt_table_ids());
}

fn verify_material_creation(p: &Property) {
    println!("\n-- Materials --");
    let base = IsotropicMaterialSpec {
        elasticity: 2.05e8,
        poisson: 0.3,
        shear_modulus: 7.88e7,
        density: 78.5,
        alpha: 1.2e-5,
        damping_ratio: 0.03,
    };
    check(
        "create_isotropic_material_properties",
        p.create_isotropic_material_properties("CUSTOM_ISO", &base),
    );
    check(
        "create_isotropic_material_properties_ex",
        p.create_isotropic_material_properties_ex(
            "CUSTOM_ISO_EX",
            &IsotropicMaterialExSpec {
                base,
                fy: 250_000.0,
                fu: 410_000.0,
                ry: 1.5,
                rt: 1.2,
                fcu: 0.0,
            },
        ),
    );
    check(
        "create_isotropic_material_steel",
        p.create_isotropic_material_steel(
            "CUSTOM_STEEL",
            &SteelMaterialSpec {
                base,
                fu: 410_000.0,
                fy: 250_000.0,
                rt: 1.2,
                ry: 1.5,
                is_physical: false,
            },
        ),
    );
    check(
        "create_isotropic_material_concrete",
        p.create_isotropic_material_concrete(
            "CONCRETE1",
            &ConcreteMaterialSpec {
                base: IsotropicMaterialSpec {
                    elasticity: 2.5e7,
                    poisson: 0.17,
                    shear_modulus: 1.07e7,
                    density: 25.0,
                    alpha: 1.0e-5,
                    damping_ratio: 0.05,
                },
                fcu: 30_000.0,
                is_physical: false,
            },
        ),
    );
    check(
        "create_isotropic_material_aluminum",
        p.create_isotropic_material_aluminum(
            "CUSTOM_ALU",
            &PhysicalMaterialSpec {
                base,
                is_physical: false,
            },
        ),
    );
    check(
        "create_isotropic_material_timber",
        p.create_isotropic_material_timber(
            "CUSTOM_TIM",
            &PhysicalMaterialSpec {
                base,
                is_physical: false,
            },
        ),
    );
    check(
        "set_type_to_isotropic_material",
        p.set_type_to_isotropic_material("CUSTOM_ISO", IsotropicMaterialType::Steel),
    );
    check(
        "type_for_isotropic_material",
        p.type_for_isotropic_material("CUSTOM_ISO"),
    );
}

fn verify_material_queries(p: &Property, plate_id: PlateId, solid_id: SolidId) {
    check(
        "assign_material_to_members",
        p.assign_material_to_members("STEEL", &[BeamId(1), BeamId(2), BeamId(3)]),
    );
    check(
        "assign_material_to_plates",
        p.assign_material_to_plates("CONCRETE", &[plate_id]),
    );
    check(
        "assign_material_to_solids",
        p.assign_material_to_solids("CONCRETE", &[solid_id]),
    );
    check("beam_material_name(1)", p.beam_material_name(1));
    check("beam_constants(1)", p.beam_constants(1));
    check("plate_material_name", p.plate_material_name(plate_id));
    check("solid_material_name", p.solid_material_name(solid_id));
    check("isotropic_material_count", p.isotropic_material_count());
    check(
        "orthotropic_2d_material_count",
        p.orthotropic_2d_material_count(),
    );
    check(
        "orthotropic_3d_material_count",
        p.orthotropic_3d_material_count(),
    );
    check("material_property(STEEL)", p.material_property("STEEL"));
    check(
        "material_property_ex(CUSTOM_STEEL)",
        p.material_property_ex("CUSTOM_STEEL"),
    );
    check(
        "isotropic_material_properties(1)",
        p.isotropic_material_properties(1),
    );
    check(
        "isotropic_material_properties_ex(0)",
        p.isotropic_material_properties_ex(0),
    );
    check(
        "isotropic_material_properties_assigned(0)",
        p.isotropic_material_properties_assigned(0),
    );
    check(
        "isotropic_material_assigned_beams(STEEL)",
        p.isotropic_material_assigned_beams("STEEL"),
    );
    check(
        "isotropic_material_assigned_plates(CONCRETE)",
        p.isotropic_material_assigned_plates("CONCRETE"),
    );
    check(
        "isotropic_material_assigned_solids(CONCRETE)",
        p.isotropic_material_assigned_solids("CONCRETE"),
    );
}

fn verify_member_specs(p: &Property) {
    println!("\n-- Member Specs, Offsets & Fireproofing --");
    if let Some(off_id) = check(
        "create_member_offset_spec",
        p.create_member_offset_spec(
            MemberEnd::Start,
            CoordinateSystem::Global,
            Point3::new(0.0, 0.1, 0.0),
        ),
    ) {
        check(
            "assign_member_spec_to_beams(offset)",
            p.assign_member_spec_to_beams(&[BeamId(1)], off_id),
        );
        check(
            "member_global_offset(1, Start)",
            p.member_global_offset(1, MemberEnd::Start),
        );
        check(
            "member_local_offset(1, Start)",
            p.member_local_offset(1, MemberEnd::Start),
        );
        check(
            "remove_member_offset_spec_from_beam",
            p.remove_member_offset_spec_from_beam(1, MemberEnd::Start),
        );
    }
    if let Some(rel_id) = check(
        "create_member_release_spec",
        p.create_member_release_spec(
            MemberEnd::Start,
            [false, false, false, false, true, true],
            [0.0; 6],
        ),
    ) {
        check(
            "assign_member_spec_to_beams(release)",
            p.assign_member_spec_to_beams(&[BeamId(3)], rel_id),
        );
        check(
            "member_release_spec(3, Start)",
            p.member_release_spec(3, MemberEnd::Start),
        );
        check(
            "member_release_spec_ex(3, Start)",
            p.member_release_spec_ex(3, MemberEnd::Start),
        );
        check(
            "remove_member_release_spec_from_beam",
            p.remove_member_release_spec_from_beam(3, MemberEnd::Start),
        );
    }
    if let Some(truss_id) = check("create_member_truss_spec", p.create_member_truss_spec()) {
        check(
            "assign_member_spec_to_beams(truss)",
            p.assign_member_spec_to_beams(&[BeamId(4)], truss_id),
        );
        check("member_spec_code(4)", p.member_spec_code(4));
        check(
            "remove_member_truss_spec_from_beam(4)",
            p.remove_member_truss_spec_from_beam(4),
        );
    }
    if let Some(inact_id) = check(
        "create_member_inactive_spec",
        p.create_member_inactive_spec(),
    ) {
        check(
            "assign_member_spec_to_beams(inactive)",
            p.assign_member_spec_to_beams(&[BeamId(5)], inact_id),
        );
        check("inactive_member_count", p.inactive_member_count());
        check("inactive_member_ids", p.inactive_member_ids());
        check(
            "remove_member_inactive_spec_from_beam(5)",
            p.remove_member_inactive_spec_from_beam(5),
        );
    }
}

fn verify_cable_control_and_fireproofing(p: &Property) {
    println!("\n--- Member Specs: Cable, Control & Fireproofing ---");
    check(
        "create_member_cable_spec_ex",
        p.create_member_cable_spec_ex(
            CableSpecKind::InitialTension,
            10.0,
            CableTensionEnd::StartNode,
            Point3::new(0.0, 1.0, 0.0),
        ),
    );
    check(
        "add_control_dependent_relation",
        p.add_control_dependent_relation(NodeId(3), ControlDependentRigidType::All, &[NodeId(4)]),
    );
    check(
        "delete_all_control_dependent_relations",
        p.delete_all_control_dependent_relations(),
    );
    if check(
        "create_member_fire_proofing_spec",
        p.create_member_fire_proofing_spec(FireProofingType::Block, 0.025, 300.0),
    )
    .is_some()
    {
        check("fire_proofing_spec_count", p.fire_proofing_spec_count());
        check(
            "fire_proofing_spec_details(1)",
            p.fire_proofing_spec_details(1),
        );
    }
}

fn verify_plates_and_attributes(p: &Property, plate_id: PlateId) {
    println!("\n-- Plates, Element Offsets & Attributes --");
    if let Some(thk_id) = check(
        "create_plate_thickness_property",
        p.create_plate_thickness_property([0.25; 4]),
    ) {
        check(
            "assign_plate_thickness",
            p.assign_plate_thickness(&[plate_id], thk_id),
        );
        check("plate_thickness", p.plate_thickness(plate_id));
        check("thickness_property_count", p.thickness_property_count());
        check("thickness_property_ids", p.thickness_property_ids());
        check(
            "thickness_property_assigned_plates",
            p.thickness_property_assigned_plates(thk_id),
        );
        check(
            "thickness_property_values",
            p.thickness_property_values(thk_id),
        );
        check(
            "plate_section_property_ref_no",
            p.plate_section_property_ref_no(plate_id),
        );
    }
    if let Some(el_off) = check(
        "create_element_offset_spec",
        p.create_element_offset_spec(CoordinateSystem::Local, 1, Point3::new(0.0, 0.0, 0.05)),
    ) {
        check(
            "assign_element_spec_to_plates(offset)",
            p.assign_element_spec_to_plates(&[plate_id], el_off),
        );
        check("element_offset_spec_count", p.element_offset_spec_count());
        check(
            "element_local_offset(plate, 1)",
            p.element_local_offset(plate_id, 1),
        );
        check(
            "element_global_offset(plate, 1)",
            p.element_global_offset(plate_id, 1),
        );
        // Note: `GetElementOffSetSpec` crashes `Bentley.Staad.exe` (`0x800706be`) in STAAD.Pro 25
        // when querying a populated plate corner offset; `element_local_offset` and
        // `element_global_offset` read the offset without crashing.
        check(
            "remove_all_element_offset_specs",
            p.remove_all_element_offset_specs(),
        );
    }

    check(
        "create_member_attribute",
        p.create_member_attribute("MEMBTYPE", "BRACE"),
    );
    check(
        "assign_member_attribute",
        p.assign_member_attribute("MEMBTYPE", "BRACE", &[BeamId(1), BeamId(2)]),
    );
    check("member_attribute_count", p.member_attribute_count());
    check("member_attributes", p.member_attributes());
    check(
        "member_ids_by_attribute",
        p.member_ids_by_attribute("MEMBTYPE", "BRACE"),
    );
    check("assigned_attribute_count(1)", p.assigned_attribute_count(1));
    check(
        "assigned_attribute_by_index(0)",
        p.assigned_attribute_by_index(0),
    );
}

fn run() -> Result<()> {
    let scratch_path = env::args().nth(1).unwrap_or_else(|| {
        let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
        format!(r"{temp_dir}\staadium_live_property.std")
    });
    println!("Scratch model path    : {scratch_path}");
    let (staad, plate_id, solid_id) = setup_scratch_model(&scratch_path)?;
    let p = staad.property()?;

    let beam_sec = verify_table_sections(&p);
    verify_prismatic_and_tapered_sections(&p);
    verify_section_queries(&p, beam_sec);
    verify_section_metadata_and_db(&p, beam_sec);
    verify_upt_basic(&p);
    verify_upt_channel_and_angle(&p);
    verify_upt_more(&p);
    verify_upt_general_and_queries(&p);
    verify_material_creation(&p);
    verify_material_queries(&p, plate_id, solid_id);
    verify_member_specs(&p);
    verify_cable_control_and_fireproofing(&p);
    verify_plates_and_attributes(&p, plate_id);

    let _ = staad.close_staad_file();
    println!("\nLive OSProperty verification completed.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_property_full failed: {err}");
            ExitCode::FAILURE
        }
    }
}

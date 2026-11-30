//! Live Windows COM verification of all 38 `OSSupport` methods inside a disposable scratch `.std` model.
//!
//! Connects to `STAAD.Pro` (or launches a fresh instance), creates `%TEMP%\staadium_live_support.std`,
//! builds minimal frame + plate geometry, and exercises every `Support` method against the live COM server.

use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    ForceUnit, InclinedReference, InclinedSupportType, LengthUnit, MatSpringType, NodeId, PlateId,
    PlateIncidence, PlateMatSubgrades, Point3, Result, SpringAxes, SpringBehavior, Staadium,
    Support, SupportDirection, SupportId,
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

fn setup_scratch_model(scratch_path: &str) -> Result<(Staadium, PlateId)> {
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
        Point3::new(4.0, 0.0, 0.0),
        Point3::new(8.0, 0.0, 0.0),
        Point3::new(12.0, 0.0, 0.0),
        Point3::new(0.0, 4.0, 0.0),
        Point3::new(4.0, 4.0, 0.0),
        Point3::new(0.0, 0.0, 5.0),
        Point3::new(4.0, 0.0, 5.0),
        Point3::new(4.0, 3.0, 5.0),
        Point3::new(0.0, 3.0, 5.0),
        Point3::new(16.0, 0.0, 0.0),
        Point3::new(20.0, 0.0, 0.0),
        Point3::new(24.0, 0.0, 0.0),
        Point3::new(28.0, 0.0, 0.0),
    ])?;
    g.create_beam(1, 1, 5)?;
    g.create_beam(2, 2, 6)?;
    g.create_beam(3, 5, 6)?;
    let plate_id = g.add_plate(PlateIncidence::quad(
        NodeId(7),
        NodeId(8),
        NodeId(9),
        NodeId(10),
    ))?;
    Ok((staad, plate_id))
}

fn verify_standard_and_inclined(sup: &Support) {
    println!("\n-- Standard, Metadata & Inclined Supports --");
    let fixed = check("create_support_fixed", sup.create_support_fixed());
    let pinned = check("create_support_pinned", sup.create_support_pinned());
    let fixed_but = check(
        "create_support_fixed_but",
        sup.create_support_fixed_but(
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            [100.0, 200.0, 100.0, 0.0, 0.0, 0.0],
        ),
    );
    let inclined = check(
        "create_inclined_support(Node)",
        sup.create_inclined_support(
            InclinedSupportType::FixedBut,
            InclinedReference::Node(NodeId(5)),
            [0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            [50.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        ),
    );
    let _ = check(
        "create_inclined_support(GlobalPoint)",
        sup.create_inclined_support(
            InclinedSupportType::Pinned,
            InclinedReference::GlobalPoint(Point3::new(0.0, 10.0, 0.0)),
            [0.0; 6],
            [0.0; 6],
        ),
    );

    if let Some(id) = fixed {
        check(
            "assign_support_to_nodes([1], fixed)",
            sup.assign_support_to_nodes(&[NodeId(1)], id),
        );
        check(
            "set_support_unique_id(fixed, SUP-FIXED-1)",
            sup.set_support_unique_id(id, "SUP-FIXED-1"),
        );
        check("support_unique_id(fixed)", sup.support_unique_id(id));
    }
    if let Some(id) = pinned {
        check(
            "assign_support_to_entity_list(pinned, [2])",
            sup.assign_support_to_entity_list(id, &[2]),
        );
    }
    if let Some(id) = fixed_but {
        check(
            "assign_support_to_entity_list(fixed_but, [3])",
            sup.assign_support_to_entity_list(id, &[3]),
        );
    }
    if let Some(id) = inclined {
        check(
            "assign_support_to_entity_list(inclined, [4])",
            sup.assign_support_to_entity_list(id, &[4]),
        );
    }

    check("support_count", sup.support_count());
    check("support_nodes", sup.support_nodes());
    check("support_type(1)", sup.support_type(1));
    check("support_name(1)", sup.support_name(1));
    check("support_information(3)", sup.support_information(3));
    check("support_information_ex(3)", sup.support_information_ex(3));
    check("support_information_ex(4)", sup.support_information_ex(4));
    check("support_information_ex(99)", sup.support_information_ex(99));

    check(
        "remove_support_from_nodes([2])",
        sup.remove_support_from_nodes(&[NodeId(2)]),
    );
    if let Some(id) = pinned {
        check("delete_support(pinned)", sup.delete_support(id));
    }
}

fn verify_elastic_mat(sup: &Support) {
    println!("\n-- Elastic Mat Supports --");
    let em = check(
        "create_elastic_mat",
        sup.create_elastic_mat(
            SupportDirection::YOnly,
            2500.0,
            true,
            MatSpringType::CompressionOnly,
        ),
    );
    if let Some(id) = em {
        check(
            "assign_support_to_entity_list(em, [11, 12])",
            sup.assign_support_to_entity_list(id, &[11, 12]),
        );
        check("elastic_mat_count", sup.elastic_mat_count());
        check("elastic_mat_detail", sup.elastic_mat_detail(id));
        check(
            "elastic_mat_assigned_nodes",
            sup.elastic_mat_assigned_nodes(id),
        );
        check(
            "remove_elastic_mat_from_node(11)",
            sup.remove_elastic_mat_from_node(11),
        );
        check("remove_elastic_mat", sup.remove_elastic_mat(id));
    }
}

fn verify_plate_mat(sup: &Support, plate_id: PlateId) {
    println!("\n-- Plate Mat Supports --");
    let pm = check(
        "create_plate_mat(Directional)",
        sup.create_plate_mat(
            SupportDirection::Z,
            PlateMatSubgrades::Directional([2000.0, 2500.0, 3000.0]),
            false,
            MatSpringType::CompressionOnly,
        ),
    );
    let pm_uniform = check(
        "create_plate_mat(Uniform)",
        sup.create_plate_mat(
            SupportDirection::Y,
            PlateMatSubgrades::Uniform(1800.0),
            true,
            MatSpringType::None,
        ),
    );
    check("plate_mat_count", sup.plate_mat_count());
    let first_id = check("plate_mat_support_id(0)", sup.plate_mat_support_id(0));
    if let Some(id) = pm.or(first_id) {
        check(
            "assign_support_to_entity_list(pm, [plate_id])",
            sup.assign_support_to_entity_list(id, &[plate_id.get()]),
        );
        check("plate_mat_detail(pm)", sup.plate_mat_detail(id));
        check(
            "plate_mat_assigned_plates(pm)",
            sup.plate_mat_assigned_plates(id),
        );
        check(
            "remove_plate_mat_from_plate(plate_id)",
            sup.remove_plate_mat_from_plate(plate_id),
        );
        check("remove_plate_mat(pm)", sup.remove_plate_mat(id));
    }
    if let Some(id) = pm_uniform {
        check("remove_plate_mat(pm_uniform)", sup.remove_plate_mat(id));
    }
}

fn verify_elastic_footing_and_springs(sup: &Support) {
    println!("\n-- Elastic Footing & Unilateral Springs --");
    let ef = check(
        "create_elastic_footing",
        sup.create_elastic_footing(2.5, 3.0, SupportDirection::YOnly, 3000.0),
    );
    if let Some(id) = ef {
        check(
            "assign_support_to_entity_list(ef, [13])",
            sup.assign_support_to_entity_list(id, &[13]),
        );
        check("elastic_footing_count", sup.elastic_footing_count());
        check("elastic_footing_detail", sup.elastic_footing_detail(id));
        check(
            "elastic_footing_assigned_nodes",
            sup.elastic_footing_assigned_nodes(id),
        );
        check(
            "remove_elastic_footing_from_node(13)",
            sup.remove_elastic_footing_from_node(13),
        );
        check("remove_elastic_footing", sup.remove_elastic_footing(id));
    }

    // Note: `CreateCompressionOnlySpring`, `CreateTensionOnlySpring`, and
    // `SetSupportSpringBehavior` are STAAD.Pro 26 APIs (`DISP_E_UNKNOWNNAME` on STAAD.Pro 25).
    let comp: Option<SupportId> = check(
        "create_compression_only_spring (STAAD 26+)",
        sup.create_compression_only_spring(SpringAxes::new(true, true, false)),
    );
    let tens = check(
        "create_tension_only_spring (STAAD 26+)",
        sup.create_tension_only_spring(SpringAxes::new(false, true, false)),
    );
    if let Some(id) = comp {
        check(
            "assign_support_to_entity_list(comp, [14])",
            sup.assign_support_to_entity_list(id, &[14]),
        );
        check("support_type(14)", sup.support_type(14));
        check("support_information_ex(14)", sup.support_information_ex(14));
    }
    if let Some(id) = tens {
        check(
            "assign_support_to_entity_list(tens, [12])",
            sup.assign_support_to_entity_list(id, &[12]),
        );
    }
    check(
        "set_support_spring_behavior (STAAD 26+)",
        sup.set_support_spring_behavior(
            SpringBehavior::CompressionOnly,
            &[NodeId(3)],
            SpringAxes::new(true, false, false),
        ),
    );
}

fn run() -> Result<()> {
    let scratch_path = env::args().nth(1).unwrap_or_else(|| {
        let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
        format!(r"{temp_dir}\staadium_live_support.std")
    });
    println!("Scratch model path    : {scratch_path}");
    let (staad, plate_id) = setup_scratch_model(&scratch_path)?;
    let sup = staad.support()?;

    verify_standard_and_inclined(&sup);
    verify_elastic_mat(&sup);
    verify_plate_mat(&sup, plate_id);
    verify_elastic_footing_and_springs(&sup);

    let _ = staad.close_staad_file();
    println!("\nLive OSSupport verification completed.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_support_full failed: {err}");
            ExitCode::FAILURE
        }
    }
}

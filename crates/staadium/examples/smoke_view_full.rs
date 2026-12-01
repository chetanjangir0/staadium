//! Live Windows COM verification of all 68 `OSView` methods inside a disposable scratch `.std` model.
//!
//! Launches `STAAD.Pro` (or attaches if already running), creates `%TEMP%\staadium_live_view.std`,
//! builds minimal frame + plate + solid geometry (plus a group and analysis/design results),
//! and exercises every `View` method against the live `OpenSTAAD` COM server.

use std::env;
use std::io::Write;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    BeamAnnotationType, BeamAnnotationValue, BeamId, ConnectedEntityKind, DesignCommand,
    DesignResultDisplay, DiagramMode, EntityKind, Force6, ForceUnit, GlobalAxis, GroupType,
    InterfaceMode, LengthUnit, MemberLoadDirection, MissingAttribute, NodeAnnotationMode, NodeId,
    ParametricSurfaceId, PlateId, PlateIncidence, PlateViewStressType, Point3, PrintOption,
    ProfileSpecType, ReactionAnnotationMode, Result, ScaleType, SectionCountry, SectionPlane,
    SelectionViewTarget, SolidId, SolidIncidence, SolidViewStressType, Staadium, View,
    ViewExportFormat, ViewLabel, ViewSectionPage, ViewStressContour, ViewSubPage, ViewUnitKind,
    WindowId,
};

fn check<T: std::fmt::Debug>(label: &str, res: Result<T>) -> Option<T> {
    let out = match res {
        Ok(val) => {
            println!("  [OK]   {label}: {val:?}");
            Some(val)
        }
        Err(err) => {
            println!("  [ERR]  {label}: {err}");
            None
        }
    };
    let _ = std::io::stdout().flush();
    out
}

fn build_model(staad: &Staadium) -> Result<(PlateId, SolidId)> {
    let g = staad.geometry()?;
    let _ = g.add_multiple_nodes(&[
        // Portal frame: nodes 1..=4
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(6.0, 0.0, 0.0),
        Point3::new(0.0, 4.0, 0.0),
        Point3::new(6.0, 4.0, 0.0),
        // Cantilever plate: nodes 5..=8
        Point3::new(0.0, 0.0, 4.0),
        Point3::new(4.0, 0.0, 4.0),
        Point3::new(4.0, 3.0, 4.0),
        Point3::new(0.0, 3.0, 4.0),
        // Unit solid: nodes 9..=16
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
    // Beam 4 temporarily left without section property to test SelectByMissingAttribute
    g.create_beam(4, 1, 2)?;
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
    let _ = g.create_group_ex(GroupType::Members, "_COLS", &[1, 2]);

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
    check(
        "select_by_missing_attribute(Property) [before assigning beam 4]",
        staad
            .view()?
            .select_by_missing_attribute(MissingAttribute::Property),
    );
    check("selected_beams (missing prop)", g.selected_beams());
    p.assign_beam_property(&[BeamId(4)], sec)?;
    let thk = p.create_plate_thickness_property([0.25; 4])?;
    p.assign_plate_thickness(&[plate_id], thk)?;
    let _ = p.assign_material_to_members("STEEL", &[BeamId(1), BeamId(2), BeamId(3), BeamId(4)]);
    let _ = p.assign_material_to_plates("CONCRETE", &[plate_id]);
    let _ = p.assign_material_to_solids("CONCRETE", &[solid_id]);
    Ok((plate_id, solid_id))
}

fn assign_loads_and_analyze(staad: &Staadium) -> Result<()> {
    let s = staad.support()?;
    let fixed = s.create_support_fixed()?;
    s.assign_support_to_entity_list(fixed, &[1, 2, 5, 6, 9, 10, 11, 12])?;

    let l = staad.load()?;
    let dl = l.create_primary_load("DEAD LOAD")?;
    l.set_load_active(dl)?;
    l.add_self_weight(GlobalAxis::Y, -1.0)?;
    l.add_nodal_load(
        &[NodeId(3), NodeId(7), NodeId(8)],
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
    println!("Running analysis...");
    let _ = std::io::stdout().flush();
    let status = staad.analyze_ex(true, false, true)?;
    println!("AnalyzeEx status      : {status:?}");
    check("analysis_errors", staad.analysis_error_messages(None));
    let _ = std::io::stdout().flush();
    let out = staad.output()?;
    for _ in 0..40 {
        if out.are_results_available().unwrap_or(false) {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    println!("Results available     : {:?}", out.are_results_available());
    let _ = std::io::stdout().flush();
    Ok(())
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

    let (plate_id, solid_id) = build_model(&staad)?;
    assign_loads_and_analyze(&staad)?;
    Ok((staad, plate_id, solid_id))
}

fn verify_camera_and_visibility(view: &View, plate_id: PlateId, solid_id: SolidId) {
    println!("\n-- Camera, Orientation, Visibility & Section --");
    check("show_front", view.show_front());
    check("show_back", view.show_back());
    check("show_left", view.show_left());
    check("show_right", view.show_right());
    check("show_plan", view.show_plan());
    check("show_bottom", view.show_bottom());
    check("show_isometric", view.show_isometric());
    check("spin_left(15)", view.spin_left(15.0));
    check("spin_right(15)", view.spin_right(15.0));
    check("rotate_up(10)", view.rotate_up(10.0));
    check("rotate_down(10)", view.rotate_down(10.0));
    check("rotate_left(10)", view.rotate_left(10.0));
    check("rotate_right(10)", view.rotate_right(10.0));
    check("zoom_all", view.zoom_all());
    check("zoom_extents_main_view", view.zoom_extents_main_view());
    check("refresh_view", view.refresh_view());

    check("hide_all_members", view.hide_all_members());
    check("show_member(1)", view.show_member(1));
    check(
        "show_members([1, 2])",
        view.show_members(&[BeamId(1), BeamId(2)]),
    );
    check("beam_count_in_view", view.beam_count_in_view());
    check("beams_in_view", view.beams_in_view());
    check("hide_member(1)", view.hide_member(1));
    check(
        "hide_members([2, 3])",
        view.hide_members(&[BeamId(2), BeamId(3)]),
    );
    check("show_all_members", view.show_all_members());
    check("beam_count_in_view (all)", view.beam_count_in_view());
    check("beams_in_view (all)", view.beams_in_view());

    check("hide_plate", view.hide_plate(plate_id));
    check("hide_solid", view.hide_solid(solid_id));
    check("hide_surface(0)", view.hide_surface(ParametricSurfaceId(0)));
    check("hide_entity(4)", view.hide_entity(4));
    check("show_all_members (restore)", view.show_all_members());
    check(
        "set_section_view(YZ, -1, 7)",
        view.set_section_view(SectionPlane::Yz, -1.0, 7.0),
    );
    check("zoom_all (post-section)", view.zoom_all());
}

fn verify_selections(staad: &Staadium, view: &View, plate_id: PlateId, solid_id: SolidId) {
    println!("\n-- Selections --");
    let g = staad.geometry().ok();
    check(
        "select_members_parallel_to(Y)",
        view.select_members_parallel_to(GlobalAxis::Y),
    );
    if let Some(ref geom) = g {
        check("selected_beams after parallel Y", geom.selected_beams());
    }
    check("select_group(_COLS)", view.select_group("_COLS"));
    if let Some(ref geom) = g {
        check("selected_beams after group", geom.selected_beams());
    }
    check(
        "select_inverse(Beam)",
        view.select_inverse(EntityKind::Beam),
    );
    if let Some(ref geom) = g {
        check("selected_beams after inverse", geom.selected_beams());
    }
    check(
        "select_by_item_list(Beam, [1, 3])",
        view.select_by_item_list(EntityKind::Beam, &[1, 3]),
    );
    if let Some(ref geom) = g {
        check("selected_beams after item list", geom.selected_beams());
    }
    check(
        "select_by_missing_attribute(Property)",
        view.select_by_missing_attribute(MissingAttribute::Property),
    );
    check(
        "select_entities_connected_to_node(Beam, 3)",
        view.select_entities_connected_to_node(ConnectedEntityKind::Beam, 3),
    );
    check(
        "select_entities_connected_to_member(Geometry, 1)",
        view.select_entities_connected_to_member(ConnectedEntityKind::Geometry, 1),
    );
    check(
        "select_entities_connected_to_plate(Plate, plate)",
        view.select_entities_connected_to_plate(ConnectedEntityKind::Plate, plate_id),
    );
    check(
        "select_entities_connected_to_solid(Solid, solid)",
        view.select_entities_connected_to_solid(ConnectedEntityKind::Solid, solid_id),
    );
}

fn verify_modes_labels_and_diagrams(view: &View) {
    println!("\n-- Modes, Labels, Diagrams & Annotations --");
    check("interface_mode (initial)", view.interface_mode());
    check(
        "set_interface_mode(5)",
        view.set_interface_mode(InterfaceMode::Beava),
    );
    check("interface_mode (after 5)", view.interface_mode());
    check(
        "set_interface_mode(1)",
        view.set_interface_mode(InterfaceMode::PostProcessing),
    );
    check("interface_mode (after 1)", view.interface_mode());
    check(
        "set_mode_section_page(1, 6, 20)",
        view.set_mode_section_page(
            InterfaceMode::PostProcessing,
            ViewSectionPage::BeamResults,
            ViewSubPage::Forces,
        ),
    );
    check("interface_mode (after section page)", view.interface_mode());

    check(
        "set_label(NodeNumber, true)",
        view.set_label(ViewLabel::NodeNumber, true),
    );
    check(
        "set_label(NodeNumber, false)",
        view.set_label(ViewLabel::NodeNumber, false),
    );
    check(
        "set_units(Dimension, cm)",
        view.set_units(ViewUnitKind::Dimension, "cm"),
    );
    check(
        "set_units(Dimension, m)",
        view.set_units(ViewUnitKind::Dimension, "m"),
    );

    check(
        "set_stress_type(Plate MaxVonMises)",
        view.set_stress_type(
            ViewStressContour::Plate(PlateViewStressType::MaxVonMises),
            true,
        ),
    );
    check(
        "set_stress_type(Solid Sxx)",
        view.set_stress_type(ViewStressContour::Solid(SolidViewStressType::Sxx), true),
    );
    check(
        "set_diagram_mode(Displacement, true, true)",
        view.set_diagram_mode(DiagramMode::Displacement, true, true),
    );
    check(
        "set_diagram_mode(Displacement, false, true)",
        view.set_diagram_mode(DiagramMode::Displacement, false, true),
    );
    check(
        "set_node_annotation_mode(Resultant, true)",
        view.set_node_annotation_mode(NodeAnnotationMode::ResultantDisplacement, true),
    );
    check(
        "set_reaction_annotation_mode(YReaction, true)",
        view.set_reaction_annotation_mode(ReactionAnnotationMode::YReaction, true),
    );
    check(
        "set_beam_annotation_mode(Moment, MaxAbsolute, true)",
        view.set_beam_annotation_mode(
            BeamAnnotationType::Moment,
            BeamAnnotationValue::MaxAbsolute,
            true,
        ),
    );
    check(
        "set_design_results(ActualRatio, true, true)",
        view.set_design_results(DesignResultDisplay::ActualRatio, true, true),
    );
    check(
        "set_interface_mode(PreProcessor)",
        view.set_interface_mode(InterfaceMode::PreProcessor),
    );
}

fn verify_windows_views_export_and_scales(view: &View, temp_dir: &str) {
    println!("\n-- Windows, Saved Views, Export & Scales --");
    check("application_desktop_size", view.application_desktop_size());
    check(
        "set_window_position(50, 50, 1024, 720)",
        view.set_window_position(50, 50, 1024, 720),
    );

    check("window_count (initial)", view.window_count());
    check("window_title(1)", view.window_title(1));
    check("window_title(99)", view.window_title(99));

    check(
        "select_by_item_list(Beam, [1, 2])",
        view.select_by_item_list(EntityKind::Beam, &[1, 2]),
    );
    check(
        "create_new_view_for_selections",
        view.create_new_view_for_selections(),
    );
    check("window_count (after new view)", view.window_count());
    check(
        "create_new_view_for_selections_ex(ActiveWindow)",
        view.create_new_view_for_selections_ex(SelectionViewTarget::ActiveWindow),
    );
    check(
        "save_view(staad_v1, true)",
        view.save_view("staad_v1", true),
    );
    check(
        "save_view(staad_v1, false)",
        view.save_view("staad_v1", false),
    );
    check("rename_view(staad_v2)", view.rename_view("staad_v2"));
    check(
        "open_view(staad_v2, true)",
        view.open_view("staad_v2", true),
    );
    check(
        "open_view(missing_view, true)",
        view.open_view("missing_view", true),
    );
    check("detach_view", view.detach_view());

    if let Some(count) = check("window_count (before close)", view.window_count())
        && count > 1
    {
        let last = i32::try_from(count).unwrap_or(1);
        check(
            "set_active_window(last)",
            view.set_active_window(WindowId(last)),
        );
        check("close_active_window", view.close_active_window());
        check("set_active_window(1)", view.set_active_window(WindowId(1)));
    }

    check(
        "export_view(temp, staadium_view_shot, Jpg, true)",
        view.export_view(temp_dir, "staadium_view_shot", ViewExportFormat::Jpg, true),
    );
    check("copy_picture", view.copy_picture());

    check("scale_count", view.scale_count());
    if let Some(scales) = check("scale_values", view.scale_values()) {
        check(
            "set_scale_values (roundtrip)",
            view.set_scale_values(&scales),
        );
    }
    check(
        "scale_value_by_type(DistributedForce)",
        view.scale_value_by_type(ScaleType::DistributedForce),
    );
    check(
        "set_scale_value_by_type(DistributedForce, 5.0)",
        view.set_scale_value_by_type(ScaleType::DistributedForce, 5.0),
    );
}

fn run() -> Result<()> {
    let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
    let scratch_path = env::args()
        .nth(1)
        .unwrap_or_else(|| format!(r"{temp_dir}\staadium_live_view.std"));
    println!("Scratch model path    : {scratch_path}");

    let (staad, plate_id, solid_id) = setup_scratch_model(&scratch_path)?;
    let view = staad.view()?;

    verify_camera_and_visibility(&view, plate_id, solid_id);
    verify_selections(&staad, &view, plate_id, solid_id);
    verify_modes_labels_and_diagrams(&view);
    verify_windows_views_export_and_scales(&view, &temp_dir);

    let _ = staad.close_staad_file();
    println!("\nLive OSView verification completed.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_view_full failed: {err}");
            ExitCode::FAILURE
        }
    }
}

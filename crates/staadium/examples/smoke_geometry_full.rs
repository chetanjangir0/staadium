//! Live Windows COM verification of `OSRoot` metadata and all `OSGeometry` subsystems
//! inside a disposable scratch `.std` model.
//!
//! Launches `STAAD.Pro` (or attaches if already running), creates `%TEMP%\staadium_live_geometry.std`,
//! exercises nodes, beams, plates, solids, topology edits, repeat, groups, CIS2,
//! physical members, floor levels/boundaries, and parametric surfaces, then closes without
//! leaving changes to any user model.

use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    BeamId, BeamIncidence, CircularSurfaceRegion, ComValue, EntityKind, Error, ForceUnit,
    GlobalAxis, GroupType, GroupUpdateAction, HiddenEntityFilter, IntersectMethod, LengthUnit,
    NodeId, ParametricSurfaceSpec, ParametricSurfaceType, PlateIncidence, Point3, Result,
    SolidIncidence, Staadium, SurfaceDensityLine, TranslationalRepeatOptions,
};

fn setup_scratch_session(scratch_path: &str) -> Result<Staadium> {
    let staad = staadium::connect().or_else(|_| staadium::launch_new())?;
    let _ = staad.set_silent_mode(true);
    let _ = staad.close_staad_file();
    thread::sleep(Duration::from_millis(400));

    staad.new_staad_file(scratch_path, &LengthUnit::Meter, &ForceUnit::KiloNewton)?;
    for _ in 0..40 {
        if !staad.staad_file(true)?.is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }
    Ok(staad)
}

fn verify_root_metadata(staad: &Staadium) -> Result<()> {
    println!("OSRoot version        : {}", staad.application_version()?);
    println!("OSRoot active file    : {}", staad.staad_file(true)?);
    println!(
        "OSRoot PID / HWND     : {} / {}",
        staad.process_id()?,
        staad.main_window_handle()?
    );
    println!(
        "OSRoot handle / phys  : {} / {}",
        staad.process_handle()?,
        staad.is_physical_model()?
    );
    let mut short = staad.short_job_info()?;
    short.job_name = "Staadium Live Geometry".to_string();
    short.job_id = "LIVE-01".to_string();
    short.job_status = "Verification".to_string();
    staad.set_short_job_info(&short)?;
    let short_roundtrip = staad.short_job_info()?;
    println!("OSRoot ShortJobInfo   : {short_roundtrip:?}");
    let mut full = staad.full_job_info()?;
    full.job_name = "Staadium Live Geometry".to_string();
    full.engineer_name = "Staadium CI".to_string();
    staad.set_full_job_info(&full)?;
    println!(
        "OSRoot FullJobInfo ok : engineer={}",
        staad.full_job_info()?.engineer_name
    );
    println!("OSRoot error message  : {:?}", staad.error_message()?);
    Ok(())
}

fn verify_entities_selection_and_cis2(staad: &Staadium) -> Result<()> {
    let g = staad.geometry()?;
    let base_nodes = g.add_multiple_nodes(&[
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 4.0),
        Point3::new(0.0, 0.0, 4.0),
        Point3::new(0.0, 3.0, 0.0),
        Point3::new(4.0, 3.0, 0.0),
        Point3::new(4.0, 3.0, 4.0),
        Point3::new(0.0, 3.0, 4.0),
    ])?;
    println!("Added 8 base nodes    : {base_nodes:?}");
    println!("Node 1 incidence      : {:?}", g.node_incidence(1)?);
    g.set_node_coordinate(2, Point3::new(4.0, 0.0, 0.0))?;

    g.create_multiple_beams(&[
        (
            BeamId(1),
            BeamIncidence {
                start: NodeId(5),
                end: NodeId(6),
            },
        ),
        (
            BeamId(2),
            BeamIncidence {
                start: NodeId(6),
                end: NodeId(7),
            },
        ),
        (
            BeamId(3),
            BeamIncidence {
                start: NodeId(7),
                end: NodeId(8),
            },
        ),
        (
            BeamId(4),
            BeamIncidence {
                start: NodeId(8),
                end: NodeId(5),
            },
        ),
    ])?;
    println!(
        "Beam 1 IsBeam/IsCol   : {} / {}",
        g.is_beam(1, 5.0)?,
        g.is_column(1, 5.0)?
    );

    let p1 = g.add_plate(PlateIncidence::quad(1, 2, 3, 4))?;
    println!(
        "Plate {p1} nodes/area  : {} / {:?}",
        g.plate_node_count(p1)?,
        g.area_of_plates(&[p1])?
    );
    let _ = g.select_plate(p1)?;
    println!("Selected plates sorted: {:?}", g.selected_plates(true)?);
    g.clear_plate_selection()?;

    let s1 = g.add_solid(SolidIncidence::hexahedron([
        NodeId(1),
        NodeId(2),
        NodeId(3),
        NodeId(4),
        NodeId(5),
        NodeId(6),
        NodeId(7),
        NodeId(8),
    ]))?;
    println!("Solid {s1} incidence    : {:?}", g.solid_nodes(s1)?);
    println!(
        "Last plate / solid    : {:?} / {:?}",
        g.last_plate_no()?,
        g.last_solid_no()?
    );

    g.set_node_unique_id(1, "node-uid-1")?;
    g.set_beam_unique_id(1, "beam-uid-1")?;
    g.set_plate_unique_id(p1, "plate-uid-1")?;
    g.set_solid_unique_id(s1, "solid-uid-1")?;
    println!(
        "Unique IDs ok         : {}, {}, {}, {}",
        g.node_unique_id(1)?,
        g.beam_unique_id(1)?,
        g.plate_unique_id(p1)?,
        g.solid_unique_id(s1)?
    );
    println!("CIS2 node 1           : {:?}", g.node_incidence_cis2(1)?);
    println!("CIS2 beam 1           : {:?}", g.beam_incidence_cis2(1)?);
    println!(
        "CIS2 plate {p1}          : {:?}",
        g.plate_incidence_cis2(p1)?
    );
    println!(
        "CIS2 solid {s1}          : {:?}",
        g.solid_incidence_cis2(s1)?
    );
    Ok(())
}

fn verify_floors_groups_and_physical_members(staad: &Staadium) -> Result<()> {
    let g = staad.geometry()?;
    println!(
        "IsZUp / HiddenFilter  : {} / {:?}",
        g.is_z_up()?,
        g.hidden_entity_filter()?
    );
    g.set_hidden_entity_filter(HiddenEntityFilter::All)?;
    let _ = g.set_check_for_identical_entity(EntityKind::Node, true)?;

    g.create_group_ex(GroupType::Members, "_ROOF", &[1, 2, 3, 4])?;
    g.update_group("_ROOF", GroupUpdateAction::Replace, &[1, 2, 3, 4])?;
    println!("Total groups          : {}", g.total_group_count()?);
    g.delete_group("_ROOF")?;

    match g.floor_levels() {
        Ok(levels) => {
            println!("Floor levels          : {levels:?}");
            println!("Floor beams @ 3.0m    : {:?}", g.floor_beams_at_level(3.0)?);
            let boundary_cnt = g.identify_floor_boundaries_from_nodes(&[
                NodeId(5),
                NodeId(6),
                NodeId(7),
                NodeId(8),
            ])?;
            println!("Floor boundaries cnt  : {boundary_cnt}");
            if boundary_cnt > 0 {
                println!(
                    "Boundary 0 nodes      : {:?}",
                    g.floor_boundary_nodes_by_index(0)?
                );
                println!(
                    "Boundary 0 beams      : {:?}",
                    g.floor_boundary_beams_by_index(0)?
                );
                println!(
                    "Boundary 0 area       : {}",
                    g.floor_boundary_area_by_index(0)?
                );
            }
        }
        Err(Error::Com {
            hresult: -2_147_352_570,
            ..
        }) => {
            println!(
                "Floor APIs skipped    : not exposed by this STAAD.Pro version (added in newer OpenSTAAD)"
            );
        }
        Err(err) => return Err(err),
    }

    let pm = g.create_physical_member(&[BeamId(1)])?;
    g.set_physical_member_unique_id(pm, "pm-uid-1")?;
    println!(
        "Physical member {pm}    : list={:?}, beams={:?}, uid={}",
        g.physical_member_ids()?,
        g.physical_member_analytical_beams(pm)?,
        g.physical_member_unique_id(pm)?
    );
    let _ = g.select_physical_member(pm);
    println!(
        "Selected PM count     : {}",
        g.selected_physical_member_count()?
    );
    g.clear_physical_member_selection()?;
    println!(
        "Deleted PM {pm}         : {}",
        g.delete_physical_member(pm)?
    );
    Ok(())
}

fn verify_topology_and_parametric_surfaces(staad: &Staadium) -> Result<()> {
    let g = staad.geometry()?;
    let _ = g.select_multiple_beams(&[BeamId(1), BeamId(2)]);
    let repeat_ok = g.do_translational_repeat(&TranslationalRepeatOptions {
        link_bays: false,
        open_base: false,
        axis: GlobalAxis::Y,
        spacings: vec![2.5],
        bay_start_members: None,
        geometry_only: true,
    })?;
    println!("TranslationalRepeat   : {repeat_ok}");
    g.clear_beam_selection()?;

    let split_beam = g.add_beam(5, 7)?;
    println!(
        "IntersectBeams count  : {}",
        g.intersect_beams_count(&[], 0.001)?
    );
    let _ = g.intersect_beams(IntersectMethod::Highlight, &[split_beam], 0.001)?;
    g.split_beam(split_beam, &[1.5])?;

    let surf_nodes = g.add_multiple_nodes(&[
        Point3::new(10.0, 0.0, 0.0),
        Point3::new(14.0, 0.0, 0.0),
        Point3::new(14.0, 0.0, 4.0),
        Point3::new(10.0, 0.0, 4.0),
    ])?;
    let sid = g.define_parametric_surface(&ParametricSurfaceSpec {
        name: "SLAB_LIVE".to_string(),
        surface_type: ParametricSurfaceType::Slab,
        origin_node: surf_nodes[0],
        x_vertex_node: surf_nodes[1],
        y_vertex_node: surf_nodes[3],
        vertices: surf_nodes.clone(),
        auto_generate: true,
    })?;
    let dl_idx = g.add_density_line_to_surface(
        sid,
        SurfaceDensityLine {
            start: Point3::new(10.0, 0.0, 0.0),
            start_density: 4,
            end: Point3::new(14.0, 0.0, 0.0),
            end_density: 4,
            divisions: 4,
        },
    )?;
    let circ_idx = g.add_circular_region_to_surface(
        sid,
        CircularSurfaceRegion {
            center: Point3::new(12.0, 0.0, 2.0),
            radius: 0.5,
            divisions: 8,
            density: 4,
            is_opening: true,
        },
    )?;
    let added = g.add_parametric_surface_to_model(sid)?;
    let committed = g.commit_parametric_surface_mesh(sid)?;
    println!(
        "ParametricSurface {sid} : count={}, added={added}, committed={committed}, line={dl_idx}, circ={circ_idx}",
        g.parametric_surface_count()?
    );
    println!(
        "Surface Info          : {:?}",
        g.parametric_surface_info(sid)?
    );
    println!(
        "Surface InfoEx        : {:?}",
        g.parametric_surface_info_ex(sid)?
    );
    println!(
        "Surface MeshInfo      : {:?}",
        g.parametric_surface_mesh_info(sid)?
    );
    let mesh = g.parametric_surface_mesh_data(sid)?;
    println!(
        "Surface MeshData      : nodes={}, elements={}",
        mesh.nodes.len(),
        mesh.elements.len()
    );

    // Probe untyped pointData / regionData COM parameter layouts non-fatally:
    let probe_pt =
        g.add_density_point_to_surface(sid, ComValue::F64Array(vec![12.0, 0.0, 2.0, 4.0]));
    println!("Probe AddDensityPoint : {probe_pt:?}");
    let probe_poly = g.add_polygonal_region_to_surface(
        sid,
        ComValue::F64Array(vec![11.0, 0.0, 1.0, 13.0, 0.0, 1.0, 13.0, 0.0, 3.0]),
    );
    println!("Probe AddPolyRegion   : {probe_poly:?}");
    Ok(())
}

fn run() -> Result<()> {
    let scratch_path = env::args().nth(1).unwrap_or_else(|| {
        let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
        format!(r"{temp_dir}\staadium_live_geometry.std")
    });
    println!("Scratch model path    : {scratch_path}");
    let staad = setup_scratch_session(&scratch_path)?;

    verify_root_metadata(&staad)?;
    verify_entities_selection_and_cis2(&staad)?;
    verify_floors_groups_and_physical_members(&staad)?;
    verify_topology_and_parametric_surfaces(&staad)?;

    let _ = staad.close_staad_file();
    println!("Live verification completed cleanly.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_geometry_full failed: {err}");
            ExitCode::FAILURE
        }
    }
}

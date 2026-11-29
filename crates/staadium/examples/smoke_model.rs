//! Read-only live `STAAD.Pro` smoke test for units, `Property`, and `Support`.

use std::env;
use std::process::ExitCode;

use staadium::{Error, Result, Staadium};

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let staad: Staadium = if let Some(path) = args.next() {
        staadium::open_file(&path)?
    } else {
        staadium::connect()?
    };

    let f_in = staad.input_unit_for_force()?;
    let l_in = staad.input_unit_for_length()?;
    println!("Input units       : force={f_in:?}, length={l_in:?}");

    let out = staad.output()?;
    println!(
        "Output units      : disp={}, rot={}, force={}, moment={}, stress={}",
        out.output_unit_for_displacement()?,
        out.output_unit_for_rotation()?,
        out.output_unit_for_force()?,
        out.output_unit_for_moment()?,
        out.output_unit_for_stress()?
    );

    let prop = staad.property()?;
    for beam in staad.geometry()?.beam_ids()?.into_iter().take(5) {
        let section = prop.beam_section_name(beam)?;
        let material = prop.beam_material_name(beam)?;
        let beta = prop.beta_angle(beam)?;
        let props = prop.beam_property(beam)?;
        println!(
            "Beam {beam}: section={section:?}, material={material:?}, beta={beta}, area={:.6}, Iz={:.6}",
            props.area, props.moment_of_inertia_z
        );
    }

    let sup = staad.support()?;
    let sup_nodes = sup.support_nodes()?;
    println!("Supported nodes ({}): {:?}", sup_nodes.len(), sup_nodes);
    for node in sup_nodes.into_iter().take(5) {
        let info = sup.support_information(node)?;
        println!("  Node {node}: {info:?}");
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
            eprintln!("smoke_model failed: {err}");
            ExitCode::FAILURE
        }
    }
}

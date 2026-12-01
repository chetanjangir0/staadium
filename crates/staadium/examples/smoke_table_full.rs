//! Live Windows COM verification of all 24 `OSTable` methods inside a disposable scratch `.std` model.
//!
//! Connects to `STAAD.Pro` (or launches a fresh instance), creates `%TEMP%\staadium_live_table.std`,
//! and exercises every `Table` method against the live COM server.

use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use staadium::{
    ForceUnit, LengthUnit, Result, RgbColor, Staadium, Table, TableHorizontalAlignment,
    TableVerticalAlignment,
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

fn setup_scratch_model(scratch_path: &str) -> Result<Staadium> {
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
    Ok(staad)
}

fn verify_table_lifecycle(tbl: &Table) {
    println!("\n-- Reports, Tables, Cells & Formatting --");
    let _ = check("report_count (initial)", tbl.report_count());
    let Some(report) = check("create_report", tbl.create_report("Staadium Live Report")) else {
        return;
    };
    let _ = check("report_count (after create)", tbl.report_count());

    let Some(table) = check("add_table", tbl.add_table(report, "Node Summary", 4, 3)) else {
        let _ = check("delete_report", tbl.delete_report(report));
        return;
    };
    let _ = check("table_count (after add)", tbl.table_count(report));
    let _ = check(
        "rename_table",
        tbl.rename_table(report, table, "Renamed Summary"),
    );
    let _ = check("resize_table(6, 4)", tbl.resize_table(report, table, 6, 4));

    let _ = check(
        "set_column_header(1)",
        tbl.set_column_header(report, table, 1, "Node"),
    );
    let _ = check(
        "set_column_unit_string(2)",
        tbl.set_column_unit_string(report, table, 2, "kN"),
    );
    let _ = check(
        "set_row_header(1)",
        tbl.set_row_header(report, table, 1, "R1"),
    );

    let _ = check(
        "set_cell_value(1, 1)",
        tbl.set_cell_value(report, table, 1, 1, "101"),
    );
    let _ = check(
        "set_cell_value(1, 2)",
        tbl.set_cell_value(report, table, 1, 2, "42.5"),
    );
    let _ = check("cell_value(1, 1)", tbl.cell_value(report, table, 1, 1));
    let _ = check("cell_value(1, 2)", tbl.cell_value(report, table, 1, 2));
    let _ = check(
        "cell_value(2, 2) [empty]",
        tbl.cell_value(report, table, 2, 2),
    );

    let _ = check(
        "set_cell_text_color",
        tbl.set_cell_text_color(report, table, 1, 2, RgbColor::new(220, 40, 20)),
    );
    let _ = check(
        "set_cell_text_bold",
        tbl.set_cell_text_bold(report, table, 1, 2),
    );
    let _ = check(
        "set_cell_text_italic",
        tbl.set_cell_text_italic(report, table, 1, 2),
    );
    let _ = check(
        "set_cell_text_underline",
        tbl.set_cell_text_underline(report, table, 1, 2),
    );
    let _ = check(
        "set_cell_text_horz_alignment",
        tbl.set_cell_text_horz_alignment(report, table, 1, 2, TableHorizontalAlignment::Right),
    );
    let _ = check(
        "set_cell_text_vert_alignment",
        tbl.set_cell_text_vert_alignment(report, table, 1, 2, TableVerticalAlignment::Center),
    );
    let _ = check(
        "set_cell_text_size",
        tbl.set_cell_text_size(report, table, 1, 2, 12.25),
    );
    let _ = check(
        "set_cell_text_size_all",
        tbl.set_cell_text_size_all(report, table, 10.0),
    );

    let _ = check("save_table", tbl.save_table(report, table));
    let _ = check("save_report", tbl.save_report(report));
    let _ = check("save_report_all", tbl.save_report_all());

    let _ = check("delete_table", tbl.delete_table(report, table));
    let _ = check("table_count (after delete)", tbl.table_count(report));
    let _ = check("delete_report", tbl.delete_report(report));
    let _ = check("report_count (after delete)", tbl.report_count());
}

fn run() -> Result<()> {
    let scratch_path = env::args().nth(1).unwrap_or_else(|| {
        let temp_dir = env::var("TEMP").unwrap_or_else(|_| r"C:\Temp".to_string());
        format!(r"{temp_dir}\staadium_live_table.std")
    });
    println!("Scratch model path    : {scratch_path}");
    let staad = setup_scratch_model(&scratch_path)?;
    let tbl = staad.table()?;

    verify_table_lifecycle(&tbl);

    let _ = staad.close_staad_file();
    println!("\nLive OSTable verification completed.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("smoke_table_full failed: {err}");
            ExitCode::FAILURE
        }
    }
}

//! Root `OpenSTAAD` session client.

use std::marker::PhantomData;
use std::rc::Rc;

use crate::command::Command;
use crate::design::Design;
use crate::error::{Error, Result};
use crate::geometry::Geometry;
use crate::helpers::{check_com_bool_return, check_optional_status, query_unit_bstr};
use crate::load::Load;
use crate::output::Output;
use crate::property::Property;
use crate::support::Support;
use crate::transport::{ComObject, ComTransport, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    AnalysisStatus, AnalysisStatusReport, AppVersion, BaseUnit, ForceUnit, LengthUnit,
};

/// Synchronous, thread-pinned (`!Send` / `!Sync`) handle to an `OpenSTAAD` session.
#[derive(Debug)]
pub struct Staadium {
    root: Rc<dyn ComObject>,
    // Pin to the thread/STA apartment that created this COM session.
    _not_send_sync: PhantomData<*const ()>,
}

impl Staadium {
    /// Connects to an already-running `STAAD.Pro` instance via the supplied [`ComTransport`].
    pub fn connect_with(transport: &dyn ComTransport) -> Result<Self> {
        let root = transport.connect_active()?;
        Ok(Self {
            root,
            _not_send_sync: PhantomData,
        })
    }

    /// Connects to or opens a `.std` model using the supplied [`ComTransport`].
    pub fn open_file_with(transport: &dyn ComTransport, windows_path: &str) -> Result<Self> {
        if windows_path.trim().is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "windows_path",
                reason: "model file path must not be empty".to_string(),
            });
        }
        let root = transport.open_file(windows_path)?;
        Ok(Self {
            root,
            _not_send_sync: PhantomData,
        })
    }

    /// Launches a fresh `STAAD.Pro` COM instance via the supplied [`ComTransport`].
    pub fn launch_new_with(transport: &dyn ComTransport) -> Result<Self> {
        let root = transport.launch_new()?;
        Ok(Self {
            root,
            _not_send_sync: PhantomData,
        })
    }

    /// Wraps an already-acquired root [`ComObject`].
    #[must_use]
    pub fn from_root_object(root: Rc<dyn ComObject>) -> Self {
        Self {
            root,
            _not_send_sync: PhantomData,
        }
    }

    /// Returns a reference to the underlying root [`ComObject`].
    #[must_use]
    pub fn root_object(&self) -> &Rc<dyn ComObject> {
        &self.root
    }

    /// Returns the `OpenSTAAD` `Geometry` sub-object wrapper (`staad.Geometry`).
    #[doc(alias = "Geometry")]
    pub fn geometry(&self) -> Result<Geometry> {
        let obj = self
            .root
            .get_property("Geometry")?
            .into_object("Geometry")?;
        Ok(Geometry::new(obj))
    }

    /// Returns the `OpenSTAAD` `Load` sub-object wrapper (`staad.Load`).
    #[doc(alias = "Load")]
    pub fn load(&self) -> Result<Load> {
        let obj = self.root.get_property("Load")?.into_object("Load")?;
        Ok(Load::new(obj))
    }

    /// Returns the `OpenSTAAD` `Design` sub-object wrapper (`staad.Design`).
    #[doc(alias = "Design")]
    pub fn design(&self) -> Result<Design> {
        let obj = self.root.get_property("Design")?.into_object("Design")?;
        Ok(Design::new(obj))
    }

    /// Returns the `OpenSTAAD` `Output` sub-object wrapper (`staad.Output`).
    #[doc(alias = "Output")]
    pub fn output(&self) -> Result<Output> {
        let obj = self.root.get_property("Output")?.into_object("Output")?;
        Ok(Output::new(obj))
    }

    /// Returns the `OpenSTAAD` `Property` sub-object wrapper (`staad.Property`).
    #[doc(alias = "Property")]
    pub fn property(&self) -> Result<Property> {
        let obj = self
            .root
            .get_property("Property")?
            .into_object("Property")?;
        Ok(Property::new(obj))
    }

    /// Returns the `OpenSTAAD` `Support` sub-object wrapper (`staad.Support`).
    #[doc(alias = "Support")]
    pub fn support(&self) -> Result<Support> {
        let obj = self.root.get_property("Support")?.into_object("Support")?;
        Ok(Support::new(obj))
    }

    /// Returns the `OpenSTAAD` `Command` sub-object wrapper (`staad.Command`).
    #[doc(alias = "Command")]
    pub fn command(&self) -> Result<Command> {
        let obj = self.root.get_property("Command")?.into_object("Command")?;
        Ok(Command::new(obj))
    }

    /// Returns the active input force unit for the open model.
    #[doc(alias = "GetInputUnitForForce")]
    pub fn input_unit_for_force(&self) -> Result<ForceUnit> {
        let symbol = query_unit_bstr(&*self.root, "GetInputUnitForForce")?;
        Ok(ForceUnit::from_symbol(&symbol))
    }

    /// Returns the active input length unit for the open model.
    #[doc(alias = "GetInputUnitForLength")]
    pub fn input_unit_for_length(&self) -> Result<LengthUnit> {
        let symbol = query_unit_bstr(&*self.root, "GetInputUnitForLength")?;
        Ok(LengthUnit::from_symbol(&symbol))
    }

    /// Saves the currently open `.std` model (`silent = true` suppresses UI prompts).
    #[doc(alias = "SaveModel")]
    pub fn save_model(&self, silent: bool) -> Result<()> {
        let res = self.root.invoke(
            "SaveModel",
            &[InvokeArg::In(ComValue::I32(i32::from(silent)))],
        )?;
        check_com_bool_return(&res.return_value, "SaveModel")
    }

    /// Pushes pending structural changes to the `STAAD.Pro` UI/model engine.
    #[doc(alias = "UpdateStructure")]
    pub fn update_structure(&self) -> Result<()> {
        let res = self.root.invoke("UpdateStructure", &[])?;
        check_com_bool_return(&res.return_value, "UpdateStructure")
    }

    /// Enables or disables silent mode (`SetSilentMode`) in `STAAD.Pro`.
    #[doc(alias = "SetSilentMode")]
    pub fn set_silent_mode(&self, silent: bool) -> Result<()> {
        let res = self.root.invoke(
            "SetSilentMode",
            &[InvokeArg::In(ComValue::I32(i32::from(silent)))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns `true` if `STAAD.Pro` is currently running an analysis.
    #[doc(alias = "IsAnalyzing")]
    pub fn is_analyzing(&self) -> Result<bool> {
        let res = self.root.invoke("IsAnalyzing", &[])?;
        res.return_value.as_bool("IsAnalyzing")
    }

    /// Runs analysis on the active `.std` model using default UI options.
    #[doc(alias = "Analyze")]
    pub fn analyze(&self) -> Result<()> {
        let res = self.root.invoke("Analyze", &[])?;
        check_optional_status(&res.return_value)
    }

    /// Runs analysis with extended `silent`, `hidden`, and `wait` options.
    #[doc(alias = "AnalyzeEx")]
    pub fn analyze_ex(&self, silent: bool, hidden: bool, wait: bool) -> Result<AnalysisStatus> {
        let res = self.root.invoke(
            "AnalyzeEx",
            &[
                InvokeArg::In(ComValue::I32(i32::from(silent))),
                InvokeArg::In(ComValue::I32(i32::from(hidden))),
                InvokeArg::In(ComValue::I32(i32::from(wait))),
            ],
        )?;
        let code = res.return_value.as_i32("AnalyzeEx")?;
        if code < -2 {
            return Err(Error::from_openstaad_code(code));
        }
        Ok(AnalysisStatus::from_code(code))
    }

    /// Returns the analysis status, warning/error counts, and CPU time for `model_path`
    /// (or the currently active `.std` model when `model_path` is `None`).
    #[doc(alias = "GetAnalysisStatus")]
    pub fn analysis_status(&self, model_path: Option<&str>) -> Result<AnalysisStatusReport> {
        let path = match model_path {
            Some(p) => p.to_string(),
            None => self.staad_file(true)?,
        };
        let res = self.root.invoke(
            "GetAnalysisStatus",
            &[
                InvokeArg::In(ComValue::String(path)),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        let code = res.return_value.as_i32("GetAnalysisStatus")?;
        if code < -2 {
            return Err(Error::from_openstaad_code(code));
        }
        let (_, outs) = res.into_out_values("GetAnalysisStatus", 3)?;
        Ok(AnalysisStatusReport {
            status: AnalysisStatus::from_code(code),
            warnings: outs[0].as_i32("GetAnalysisStatus")?,
            errors: outs[1].as_i32("GetAnalysisStatus")?,
            cpu_time_secs: outs[2].as_f64("GetAnalysisStatus")?,
        })
    }

    /// Opens the specified `.std` file in the connected `STAAD.Pro` session.
    #[doc(alias = "OpenSTAADFile")]
    pub fn open_staad_file(&self, windows_path: &str) -> Result<()> {
        if windows_path.trim().is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "windows_path",
                reason: "model file path must not be empty".to_string(),
            });
        }
        self.root.invoke(
            "OpenSTAADFile",
            &[InvokeArg::In(ComValue::String(windows_path.to_string()))],
        )?;
        Ok(())
    }

    /// Closes the currently open `.std` file in `STAAD.Pro`.
    #[doc(alias = "CloseSTAADFile")]
    pub fn close_staad_file(&self) -> Result<()> {
        self.root.invoke("CloseSTAADFile", &[])?;
        Ok(())
    }

    /// Creates a new `.std` model at `windows_path` with initial `length_unit` and `force_unit`.
    #[doc(alias = "NewSTAADFile")]
    pub fn new_staad_file(
        &self,
        windows_path: &str,
        length_unit: &LengthUnit,
        force_unit: &ForceUnit,
    ) -> Result<()> {
        if windows_path.trim().is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "windows_path",
                reason: "model file path must not be empty".to_string(),
            });
        }
        let len_code = length_unit
            .as_code()
            .ok_or_else(|| Error::InvalidArgument {
                parameter: "length_unit",
                reason: "unsupported custom LengthUnit code".to_string(),
            })?;
        let force_code = force_unit.as_code().ok_or_else(|| Error::InvalidArgument {
            parameter: "force_unit",
            reason: "unsupported custom ForceUnit code".to_string(),
        })?;
        let res = self.root.invoke(
            "NewSTAADFile",
            &[
                InvokeArg::In(ComValue::String(windows_path.to_string())),
                InvokeArg::In(ComValue::I32(len_code)),
                InvokeArg::In(ComValue::I32(force_code)),
            ],
        )?;
        check_com_bool_return(&res.return_value, "NewSTAADFile")
    }

    /// Sets the active input length and force units for the open model.
    #[doc(alias = "SetInputUnits")]
    pub fn set_input_units(&self, length_unit: &LengthUnit, force_unit: &ForceUnit) -> Result<()> {
        let len_code = length_unit
            .as_code()
            .ok_or_else(|| Error::InvalidArgument {
                parameter: "length_unit",
                reason: "unsupported custom LengthUnit code".to_string(),
            })?;
        let force_code = force_unit.as_code().ok_or_else(|| Error::InvalidArgument {
            parameter: "force_unit",
            reason: "unsupported custom ForceUnit code".to_string(),
        })?;
        let res = self.root.invoke(
            "SetInputUnits",
            &[
                InvokeArg::In(ComValue::I32(len_code)),
                InvokeArg::In(ComValue::I32(force_code)),
            ],
        )?;
        check_com_bool_return(&res.return_value, "SetInputUnits")
    }

    /// Closes the connected `STAAD.Pro` application instance.
    #[doc(alias = "Quit")]
    pub fn quit(&self) -> Result<()> {
        self.root.invoke("Quit", &[])?;
        Ok(())
    }

    /// Returns the running `STAAD.Pro` application version quadruple.
    #[doc(alias = "GetApplicationVersion")]
    pub fn application_version(&self) -> Result<AppVersion> {
        let res = self.root.invoke(
            "GetApplicationVersion",
            &[
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        let (_, outs) = res.into_out_values("GetApplicationVersion", 4)?;
        Ok(AppVersion {
            major_a: outs[0].as_i32("GetApplicationVersion")?,
            major_b: outs[1].as_i32("GetApplicationVersion")?,
            minor: outs[2].as_i32("GetApplicationVersion")?,
            build: outs[3].as_i32("GetApplicationVersion")?,
        })
    }

    /// Retrieves the path or file name of the currently open `.std` model.
    #[doc(alias = "GetSTAADFile")]
    pub fn staad_file(&self, full_path: bool) -> Result<String> {
        let res = self.root.invoke(
            "GetSTAADFile",
            &[
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::In(ComValue::Bool(full_path)),
            ],
        )?;
        let (_, mut outs) = res.into_out_values("GetSTAADFile", 1)?;
        outs.remove(0).into_string("GetSTAADFile")
    }

    /// Retrieves the folder path of the currently open `.std` model.
    #[doc(alias = "GetSTAADFileFolder")]
    pub fn staad_file_folder(&self) -> Result<String> {
        let res = self.root.invoke(
            "GetSTAADFileFolder",
            &[InvokeArg::OutScalar(ScalarOutKind::String)],
        )?;
        let (_, mut outs) = res.into_out_values("GetSTAADFileFolder", 1)?;
        outs.remove(0).into_string("GetSTAADFileFolder")
    }

    /// Returns the base unit system (`English` or `Metric`) of the active model.
    #[doc(alias = "GetBaseUnit")]
    pub fn base_unit(&self) -> Result<BaseUnit> {
        let res = self.root.invoke("GetBaseUnit", &[])?;
        let code = res.return_value.as_i32("GetBaseUnit")?;
        match code {
            1 => Ok(BaseUnit::English),
            2 => Ok(BaseUnit::Metric),
            other if other < 0 => Err(Error::from_openstaad_code(other)),
            other => Err(Error::TypeMismatch {
                operation: "GetBaseUnit",
                expected: "1 (English) or 2 (Metric)",
                actual: other.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

    #[test]
    fn connect_and_query_root_metadata() -> Result<()> {
        let root = MockObject::new("OSRoot");
        root.push_response(
            "GetApplicationVersion",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![
                    ComValue::I32(26),
                    ComValue::I32(0),
                    ComValue::I32(1),
                    ComValue::I32(491),
                ],
            }),
        )?;
        root.push_response(
            "GetSTAADFile",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String(r"C:\Models\frame.std".to_string())],
            }),
        )?;
        root.push_response(
            "GetBaseUnit",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "GetInputUnitForForce",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String("kN".to_string())],
            }),
        )?;
        root.push_response(
            "GetInputUnitForLength",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String("m".to_string())],
            }),
        )?;

        let transport = MockTransport::with_root(Rc::clone(&root));
        let staad = Staadium::connect_with(&transport)?;

        let ver = staad.application_version()?;
        assert_eq!(ver.to_string(), "26.0.1.491");
        assert_eq!(staad.staad_file(true)?, r"C:\Models\frame.std");
        assert_eq!(staad.base_unit()?, BaseUnit::Metric);
        assert_eq!(staad.input_unit_for_force()?, ForceUnit::KiloNewton);
        assert_eq!(staad.input_unit_for_length()?, LengthUnit::Meter);
        Ok(())
    }

    #[test]
    fn rejects_empty_file_path_before_com_call() -> Result<()> {
        let transport = MockTransport::with_root(MockObject::new("OSRoot"));
        let err = Staadium::open_file_with(&transport, "   ");
        assert!(matches!(
            err,
            Err(Error::InvalidArgument {
                parameter: "windows_path",
                ..
            })
        ));
        assert_eq!(transport.opened_files()?, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn queries_analysis_status_and_runs_lifecycle_calls() -> Result<()> {
        let root = MockObject::new("OSRoot");
        root.push_response(
            "GetSTAADFile",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String(r"C:\Models\frame.std".to_string())],
            }),
        )?;
        root.push_response(
            "GetAnalysisStatus",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![ComValue::I32(1), ComValue::I32(0), ComValue::F64(1.75)],
            }),
        )?;
        root.push_response(
            "IsAnalyzing",
            Ok(InvokeResult {
                return_value: ComValue::Bool(false),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "AnalyzeEx",
            Ok(InvokeResult {
                return_value: ComValue::I32(3),
                out_values: vec![],
            }),
        )?;

        let transport = MockTransport::with_root(root);
        let staad = Staadium::connect_with(&transport)?;

        let report = staad.analysis_status(None)?;
        assert_eq!(report.status, AnalysisStatus::Completed);
        assert_eq!(report.warnings, 1);
        assert_eq!(report.errors, 0);
        assert!((report.cpu_time_secs - 1.75).abs() < f64::EPSILON);

        assert!(!staad.is_analyzing()?);
        assert_eq!(
            staad.analyze_ex(true, false, true)?,
            AnalysisStatus::CompletedWithWarnings
        );
        Ok(())
    }

    #[test]
    fn new_staad_file_accepts_variant_true_minus_one_and_rejects_zero() -> Result<()> {
        let root = MockObject::new("OSRoot");
        root.push_response(
            "NewSTAADFile",
            Ok(InvokeResult {
                return_value: ComValue::I32(-1),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "NewSTAADFile",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "SetInputUnits",
            Ok(InvokeResult {
                return_value: ComValue::I32(-1),
                out_values: vec![],
            }),
        )?;

        let transport = MockTransport::with_root(root);
        let staad = Staadium::launch_new_with(&transport)?;
        staad.new_staad_file(
            r"C:\Temp\scratch.std",
            &LengthUnit::Meter,
            &ForceUnit::KiloNewton,
        )?;
        assert!(
            staad
                .new_staad_file(
                    r"C:\Temp\scratch.std",
                    &LengthUnit::Meter,
                    &ForceUnit::KiloNewton,
                )
                .is_err()
        );
        staad.set_input_units(&LengthUnit::Foot, &ForceUnit::Kilopound)?;
        Ok(())
    }
}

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
use crate::table::Table;
use crate::transport::{ArrayOutKind, ComObject, ComTransport, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    AnalysisStatus, AnalysisStatusReport, AppVersion, BaseUnit, ForceUnit, FullJobInfo, LengthUnit,
    ShortJobInfo,
};
use crate::view::View;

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

    /// Enumerates open `.std` model paths registered in the Running Object Table via `transport`.
    pub fn running_models_with(transport: &dyn ComTransport) -> Result<Vec<String>> {
        transport.running_models()
    }

    /// Connects to a specific already-open `.std` model in the Running Object Table via `transport`.
    pub fn connect_model_with(transport: &dyn ComTransport, windows_path: &str) -> Result<Self> {
        if windows_path.trim().is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "windows_path",
                reason: "model file path must not be empty".to_string(),
            });
        }
        let root = transport.connect_model(windows_path)?;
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

    /// Returns the `OpenSTAAD` `Table` sub-object wrapper (`staad.Table`).
    #[doc(alias = "Table")]
    pub fn table(&self) -> Result<Table> {
        let obj = self.root.get_property("Table")?.into_object("Table")?;
        Ok(Table::new(obj))
    }

    /// Returns the `OpenSTAAD` `View` sub-object wrapper (`staad.View`).
    #[doc(alias = "View")]
    pub fn view(&self) -> Result<View> {
        let obj = self.root.get_property("View")?.into_object("View")?;
        Ok(View::new(obj))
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
        let path = self.resolve_model_path(model_path)?;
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

    /// Runs analysis on the active `.std` model without extra options (`AnalyzeModel`).
    #[doc(alias = "AnalyzeModel")]
    pub fn analyze_model(&self) -> Result<()> {
        self.root.invoke("AnalyzeModel", &[])?;
        Ok(())
    }

    /// Retrieves analysis error messages from the `.anl` / log file for `model_path`
    /// (or the currently open model when `None`). Returns an empty vector if there are zero errors.
    #[doc(alias = "GetAnalysisErrorMessages")]
    pub fn analysis_error_messages(&self, model_path: Option<&str>) -> Result<Vec<String>> {
        self.query_analysis_messages(model_path, "GetAnalysisErrorMessages", |r| r.errors)
    }

    /// Retrieves analysis warning messages from the `.anl` file for `model_path`
    /// (or the currently open model when `None`). Returns an empty vector if there are zero warnings.
    #[doc(alias = "GetAnalysisWarningMessages")]
    pub fn analysis_warning_messages(&self, model_path: Option<&str>) -> Result<Vec<String>> {
        self.query_analysis_messages(model_path, "GetAnalysisWarningMessages", |r| r.warnings)
    }

    fn resolve_model_path(&self, model_path: Option<&str>) -> Result<String> {
        match model_path {
            Some(p) => Ok(p.to_string()),
            None => self.staad_file(true),
        }
    }

    fn query_analysis_messages(
        &self,
        model_path: Option<&str>,
        method: &'static str,
        pick_count: impl FnOnce(&AnalysisStatusReport) -> i32,
    ) -> Result<Vec<String>> {
        let path = self.resolve_model_path(model_path)?;
        let report = self.analysis_status(Some(&path))?;
        let count = pick_count(&report);
        if count <= 0 {
            return Ok(Vec::new());
        }
        let len = usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: method,
            expected: "non-negative message count",
            actual: count.to_string(),
        })?;
        let res = self.root.invoke(
            method,
            &[
                InvokeArg::In(ComValue::String(path)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::String,
                    len,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(method, 1)?;
        outs.remove(0).into_string_array(method)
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
        let len_code = Self::length_unit_code(length_unit)?;
        let force_code = Self::force_unit_code(force_unit)?;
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

    /// Sets the active input force unit for the open model.
    #[doc(alias = "SetInputUnitForForce")]
    pub fn set_input_unit_for_force(&self, force_unit: &ForceUnit) -> Result<()> {
        let force_code = Self::force_unit_code(force_unit)?;
        let res = self.root.invoke(
            "SetInputUnitForForce",
            &[InvokeArg::In(ComValue::I32(force_code))],
        )?;
        check_com_bool_return(&res.return_value, "SetInputUnitForForce")
    }

    /// Sets the active input length unit for the open model.
    #[doc(alias = "SetInputUnitForLength")]
    pub fn set_input_unit_for_length(&self, length_unit: &LengthUnit) -> Result<()> {
        let len_code = Self::length_unit_code(length_unit)?;
        let res = self.root.invoke(
            "SetInputUnitForLength",
            &[InvokeArg::In(ComValue::I32(len_code))],
        )?;
        check_com_bool_return(&res.return_value, "SetInputUnitForLength")
    }

    /// Sets the active input length and force units for the open model.
    #[doc(alias = "SetInputUnits")]
    pub fn set_input_units(&self, length_unit: &LengthUnit, force_unit: &ForceUnit) -> Result<()> {
        let len_code = Self::length_unit_code(length_unit)?;
        let force_code = Self::force_unit_code(force_unit)?;
        let res = self.root.invoke(
            "SetInputUnits",
            &[
                InvokeArg::In(ComValue::I32(len_code)),
                InvokeArg::In(ComValue::I32(force_code)),
            ],
        )?;
        check_com_bool_return(&res.return_value, "SetInputUnits")
    }

    fn length_unit_code(length_unit: &LengthUnit) -> Result<i32> {
        length_unit.as_code().ok_or_else(|| Error::InvalidArgument {
            parameter: "length_unit",
            reason: "unsupported custom LengthUnit code".to_string(),
        })
    }

    fn force_unit_code(force_unit: &ForceUnit) -> Result<i32> {
        force_unit.as_code().ok_or_else(|| Error::InvalidArgument {
            parameter: "force_unit",
            reason: "unsupported custom ForceUnit code".to_string(),
        })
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

    /// Brings the `STAAD.Pro` application window to the foreground.
    #[doc(alias = "ShowApplication")]
    pub fn show_application(&self) -> Result<()> {
        self.root.invoke("ShowApplication", &[])?;
        Ok(())
    }

    /// Returns the current `STAAD.Pro` process handle (`HANDLE` as `i64`).
    #[doc(alias = "GetProcessHandle")]
    pub fn process_handle(&self) -> Result<i64> {
        self.root
            .invoke("GetProcessHandle", &[])?
            .return_value
            .as_i64("GetProcessHandle")
    }

    /// Returns the operating system process ID (`PID`) of the connected `STAAD.Pro` instance.
    #[doc(alias = "GetProcessId")]
    pub fn process_id(&self) -> Result<u32> {
        let raw = self
            .root
            .invoke("GetProcessId", &[])?
            .return_value
            .as_i64("GetProcessId")?;
        u32::try_from(raw).map_err(|_| Error::TypeMismatch {
            operation: "GetProcessId",
            expected: "non-negative 32-bit process ID",
            actual: raw.to_string(),
        })
    }

    /// Returns the main window handle (`HWND` as `i64`) of the `STAAD.Pro` application.
    #[doc(alias = "GetMainWindowHandle")]
    pub fn main_window_handle(&self) -> Result<i64> {
        self.root
            .invoke("GetMainWindowHandle", &[])?
            .return_value
            .as_i64("GetMainWindowHandle")
    }

    /// Returns `true` if the active model is a physical model (`STAAD.Pro` Physical Modeler).
    #[doc(alias = "IsPhysicalModel")]
    pub fn is_physical_model(&self) -> Result<bool> {
        self.root
            .invoke("IsPhysicalModel", &[])?
            .return_value
            .as_bool("IsPhysicalModel")
    }

    /// Returns the latest `OpenSTAAD` diagnostic error message, or `None` when empty.
    #[doc(alias = "GetErrorMessage")]
    pub fn error_message(&self) -> Result<Option<String>> {
        let res = self.root.invoke("GetErrorMessage", &[])?;
        if matches!(res.return_value, ComValue::Empty) {
            return Ok(None);
        }
        let msg = res.return_value.into_string("GetErrorMessage")?;
        if msg.trim().is_empty() {
            Ok(None)
        } else {
            Ok(Some(msg))
        }
    }

    /// Retrieves summary job metadata (`job_name`, `job_id`, `job_status`).
    #[doc(alias = "GetShortJobInfo")]
    pub fn short_job_info(&self) -> Result<ShortJobInfo> {
        let res = self.root.invoke(
            "GetShortJobInfo",
            &[
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
            ],
        )?;
        let (_, mut outs) = res.into_out_values("GetShortJobInfo", 3)?;
        Ok(ShortJobInfo {
            job_name: outs.remove(0).into_string("GetShortJobInfo")?,
            job_id: outs.remove(0).into_string("GetShortJobInfo")?,
            job_status: outs.remove(0).into_string("GetShortJobInfo")?,
        })
    }

    /// Updates summary job metadata (`job_name`, `job_id`, `job_status`).
    #[doc(alias = "SetShortJobInfo")]
    pub fn set_short_job_info(&self, info: &ShortJobInfo) -> Result<()> {
        self.root.invoke(
            "SetShortJobInfo",
            &[
                InvokeArg::In(ComValue::String(info.job_name.clone())),
                InvokeArg::In(ComValue::String(info.job_id.clone())),
                InvokeArg::In(ComValue::String(info.job_status.clone())),
            ],
        )?;
        Ok(())
    }

    /// Retrieves full 13-field job metadata for the active model.
    #[doc(alias = "GetFullJobInfo")]
    pub fn full_job_info(&self) -> Result<FullJobInfo> {
        let out_args = vec![InvokeArg::OutScalar(ScalarOutKind::String); 13];
        let res = self.root.invoke("GetFullJobInfo", &out_args)?;
        let (_, mut outs) = res.into_out_values("GetFullJobInfo", 13)?;
        let mut iter = outs.drain(..);
        let mut next = || {
            iter.next()
                .ok_or(Error::TypeMismatch {
                    operation: "GetFullJobInfo",
                    expected: "13 string out-parameters",
                    actual: "fewer than 13 out-parameters".to_string(),
                })?
                .into_string("GetFullJobInfo")
        };
        Ok(FullJobInfo {
            job_name: next()?,
            job_client: next()?,
            engineer_name: next()?,
            engineer_date: next()?,
            job_number: next()?,
            revision: next()?,
            part_name: next()?,
            reference: next()?,
            checker_name: next()?,
            checker_date: next()?,
            approver_name: next()?,
            approval_date: next()?,
            comments: next()?,
        })
    }

    /// Updates full 13-field job metadata for the active model.
    #[doc(alias = "SetFullJobInfo")]
    pub fn set_full_job_info(&self, info: &FullJobInfo) -> Result<()> {
        self.root.invoke(
            "SetFullJobInfo",
            &[
                InvokeArg::In(ComValue::String(info.job_name.clone())),
                InvokeArg::In(ComValue::String(info.job_client.clone())),
                InvokeArg::In(ComValue::String(info.engineer_name.clone())),
                InvokeArg::In(ComValue::String(info.engineer_date.clone())),
                InvokeArg::In(ComValue::String(info.job_number.clone())),
                InvokeArg::In(ComValue::String(info.revision.clone())),
                InvokeArg::In(ComValue::String(info.part_name.clone())),
                InvokeArg::In(ComValue::String(info.reference.clone())),
                InvokeArg::In(ComValue::String(info.checker_name.clone())),
                InvokeArg::In(ComValue::String(info.checker_date.clone())),
                InvokeArg::In(ComValue::String(info.approver_name.clone())),
                InvokeArg::In(ComValue::String(info.approval_date.clone())),
                InvokeArg::In(ComValue::String(info.comments.clone())),
            ],
        )?;
        Ok(())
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

    #[test]
    fn sets_single_axis_input_units_and_rejects_custom() -> Result<()> {
        let root = MockObject::new("OSRoot");
        root.push_response(
            "SetInputUnitForForce",
            Ok(InvokeResult {
                return_value: ComValue::I32(-1),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "SetInputUnitForLength",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;

        let transport = MockTransport::with_root(root);
        let staad = Staadium::connect_with(&transport)?;
        staad.set_input_unit_for_force(&ForceUnit::Newton)?;
        staad.set_input_unit_for_length(&LengthUnit::Millimeter)?;
        assert!(matches!(
            staad.set_input_unit_for_force(&ForceUnit::Other("custom".to_string())),
            Err(Error::InvalidArgument {
                parameter: "force_unit",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn queries_process_window_and_session_flags() -> Result<()> {
        let root = MockObject::new("OSRoot");
        root.push_response(
            "ShowApplication",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "GetProcessHandle",
            Ok(InvokeResult {
                return_value: ComValue::I64(0x1_0000_0240),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "GetProcessId",
            Ok(InvokeResult {
                return_value: ComValue::I64(i64::from(u32::MAX - 10)),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "GetMainWindowHandle",
            Ok(InvokeResult {
                return_value: ComValue::I32(0x0012_0400),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "IsPhysicalModel",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "AnalyzeModel",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "GetErrorMessage",
            Ok(InvokeResult {
                return_value: ComValue::String("   ".to_string()),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "GetErrorMessage",
            Ok(InvokeResult {
                return_value: ComValue::String("Named view missing".to_string()),
                out_values: vec![],
            }),
        )?;

        let transport = MockTransport::with_root(root);
        let staad = Staadium::connect_with(&transport)?;
        staad.show_application()?;
        assert_eq!(staad.process_handle()?, 0x1_0000_0240);
        assert_eq!(staad.process_id()?, u32::MAX - 10);
        assert_eq!(staad.main_window_handle()?, 0x0012_0400);
        assert!(staad.is_physical_model()?);
        staad.analyze_model()?;
        assert_eq!(staad.error_message()?, None);
        assert_eq!(
            staad.error_message()?,
            Some("Named view missing".to_string())
        );
        Ok(())
    }

    #[test]
    fn reads_and_writes_short_and_full_job_info() -> Result<()> {
        let root = MockObject::new("OSRoot");
        root.push_response(
            "GetShortJobInfo",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![
                    ComValue::String("Bridge".to_string()),
                    ComValue::String("J-42".to_string()),
                    ComValue::String("In Progress".to_string()),
                ],
            }),
        )?;
        root.push_response(
            "SetShortJobInfo",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        let full_fields: Vec<ComValue> = vec![
            "Job",
            "Client",
            "Eng",
            "2026-01-01",
            "101",
            "R1",
            "Frame",
            "Ref",
            "Chk",
            "2026-01-02",
            "App",
            "2026-01-03",
            "Note",
        ]
        .into_iter()
        .map(|s| ComValue::String(s.to_string()))
        .collect();
        root.push_response(
            "GetFullJobInfo",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: full_fields,
            }),
        )?;
        root.push_response(
            "SetFullJobInfo",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;

        let transport = MockTransport::with_root(root);
        let staad = Staadium::connect_with(&transport)?;

        let short = staad.short_job_info()?;
        assert_eq!(short.job_id, "J-42");
        staad.set_short_job_info(&short)?;

        let full = staad.full_job_info()?;
        assert_eq!(full.engineer_name, "Eng");
        assert_eq!(full.comments, "Note");
        staad.set_full_job_info(&full)?;
        Ok(())
    }

    #[test]
    fn queries_analysis_error_and_warning_messages_with_zero_guard() -> Result<()> {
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
                out_values: vec![ComValue::I32(2), ComValue::I32(0), ComValue::F64(0.5)],
            }),
        )?;
        root.push_response(
            "GetAnalysisStatus",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![ComValue::I32(2), ComValue::I32(1), ComValue::F64(0.5)],
            }),
        )?;
        root.push_response(
            "GetAnalysisStatus",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![ComValue::I32(2), ComValue::I32(1), ComValue::F64(0.5)],
            }),
        )?;
        root.push_response(
            "GetAnalysisWarningMessages",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::StringArray(vec![
                    "W1".to_string(),
                    "W2".to_string(),
                ])],
            }),
        )?;
        root.push_response(
            "GetAnalysisErrorMessages",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::StringArray(vec!["E1".to_string()])],
            }),
        )?;

        let transport = MockTransport::with_root(Rc::clone(&root));
        let staad = Staadium::connect_with(&transport)?;

        assert_eq!(staad.analysis_error_messages(None)?, Vec::<String>::new());
        assert_eq!(
            staad.analysis_warning_messages(Some(r"C:\Models\frame.std"))?,
            vec!["W1".to_string(), "W2".to_string()]
        );
        assert_eq!(
            staad.analysis_error_messages(Some(r"C:\Models\frame.std"))?,
            vec!["E1".to_string()]
        );
        Ok(())
    }

    #[test]
    fn enumerates_and_binds_rot_running_models() -> Result<()> {
        let root_a = MockObject::new("ModelA");
        root_a.push_response(
            "GetSTAADFile",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String(r"C:\Jobs\Alpha.std".to_string())],
            }),
        )?;
        let root_b = MockObject::new("ModelB");
        root_b.push_response(
            "GetSTAADFile",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String(r"C:\Jobs\Beta.std".to_string())],
            }),
        )?;

        let transport = MockTransport::with_root(Rc::clone(&root_a));
        transport.register_running_model(r"C:\Jobs\Beta.std", root_b)?;
        transport.register_running_model(r"C:\Jobs\Alpha.std", root_a)?;

        let listed = Staadium::running_models_with(&transport)?;
        assert_eq!(
            listed,
            vec![
                r"C:\Jobs\Alpha.std".to_string(),
                r"C:\Jobs\Beta.std".to_string()
            ]
        );

        let bound = Staadium::connect_model_with(&transport, "c:/jobs/beta.std")?;
        assert_eq!(bound.staad_file(true)?, r"C:\Jobs\Beta.std");
        assert!(matches!(
            Staadium::connect_model_with(&transport, r"C:\Jobs\Missing.std"),
            Err(Error::StaadNotRunning)
        ));
        Ok(())
    }
}

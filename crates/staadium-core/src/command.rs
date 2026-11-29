//! `OpenSTAAD` `Command` automation wrapper (analysis & design command blocks).

use std::rc::Rc;

use crate::error::Result;
use crate::helpers::{check_com_bool_return, check_optional_status, check_truthy_status};
use crate::transport::{ComObject, ComValue, InvokeArg};
use crate::types::{
    BeamId, BucklingAnalysisMethod, CableAnalysisMode, DirectAnalysisOption, DirectAnalysisOptions,
    NonlinearAnalysisOptions, PrintOption,
};

/// Wrapper around `OpenSTAAD`'s `Command` COM sub-object (`staad.Command`).
#[derive(Debug, Clone)]
pub struct Command {
    inner: Rc<dyn ComObject>,
}

impl Command {
    /// Creates a [`Command`] wrapper from an acquired `Command` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Adds a standard `PERFORM ANALYSIS` command with `print_option`.
    #[doc(alias = "PerformAnalysis")]
    pub fn perform_analysis(&self, print_option: PrintOption) -> Result<()> {
        let res = self.inner.invoke(
            "PerformAnalysis",
            &[InvokeArg::In(ComValue::I32(print_option.as_code()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a `PERFORM ANALYSIS` P-Delta non-convergent command.
    #[doc(alias = "PerformPDeltaAnalysisNoConverge")]
    pub fn perform_p_delta_analysis_no_converge(
        &self,
        iterations: i32,
        print_option: PrintOption,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "PerformPDeltaAnalysisNoConverge",
            &[
                InvokeArg::In(ComValue::I32(iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds an extended P-Delta analysis command (`PerformPDeltaAnalysisEx`).
    #[doc(alias = "PerformPDeltaAnalysisEx")]
    pub fn perform_p_delta_analysis_ex(
        &self,
        iterations: i32,
        print_option: PrintOption,
        small_delta: bool,
        add_geometric_stiffness: bool,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "PerformPDeltaAnalysisEx",
            &[
                InvokeArg::In(ComValue::I32(iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
                InvokeArg::In(ComValue::I32(i32::from(small_delta))),
                InvokeArg::In(ComValue::I32(i32::from(add_geometric_stiffness))),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a `PERFORM CABLE ANALYSIS` command.
    #[doc(alias = "PerformCableAnalysis")]
    pub fn perform_cable_analysis(&self, iterations: i32, print_option: PrintOption) -> Result<()> {
        let res = self.inner.invoke(
            "PerformCableAnalysis",
            &[
                InvokeArg::In(ComValue::I32(iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds an extended nonlinear cable analysis command (`PerformCableAnalysisEx`).
    #[doc(alias = "PerformCableAnalysisEx")]
    pub fn perform_cable_analysis_ex(
        &self,
        mode: CableAnalysisMode,
        params: &[f64],
        print_option: PrintOption,
    ) -> Result<()> {
        let (advanced_flag, adv_options) = match mode {
            CableAnalysisMode::Basic => (0, vec![1, 0]),
            CableAnalysisMode::Advanced {
                reform_stiffness,
                geometric_matrix,
            } => (
                1,
                vec![i32::from(reform_stiffness), i32::from(geometric_matrix)],
            ),
        };
        let res = self.inner.invoke(
            "PerformCableAnalysisEx",
            &[
                InvokeArg::In(ComValue::I32(advanced_flag)),
                InvokeArg::InByRef(ComValue::I32Array(adv_options)),
                InvokeArg::InByRef(ComValue::F64Array(params.to_vec())),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_com_bool_return(&res.return_value, "PerformCableAnalysisEx")
    }

    /// Adds a `PERFORM BUCKLING ANALYSIS` command.
    #[doc(alias = "PerformBucklingAnalysis")]
    pub fn perform_buckling_analysis(
        &self,
        max_iterations: i32,
        print_option: PrintOption,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "PerformBucklingAnalysis",
            &[
                InvokeArg::In(ComValue::I32(max_iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds an extended buckling analysis command (`PerformBucklingAnalysisEx`).
    #[doc(alias = "PerformBucklingAnalysisEx")]
    pub fn perform_buckling_analysis_ex(
        &self,
        method: BucklingAnalysisMethod,
        max_iterations: i32,
        print_option: PrintOption,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "PerformBucklingAnalysisEx",
            &[
                InvokeArg::In(ComValue::I32(method.as_code())),
                InvokeArg::In(ComValue::I32(max_iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_com_bool_return(&res.return_value, "PerformBucklingAnalysisEx")
    }

    /// Adds an AISC Direct Analysis command (`PerformDirectAnalysis`).
    #[doc(alias = "PerformDirectAnalysis")]
    pub fn perform_direct_analysis(
        &self,
        option: DirectAnalysisOption,
        params: DirectAnalysisOptions,
        print_option: PrintOption,
    ) -> Result<()> {
        let float_params = vec![
            params.tau_tol,
            params.disp_tol,
            f64::from(params.max_iterations),
            f64::from(params.p_delta_iterations),
        ];
        let add_options = vec![
            i32::from(params.reduced_ei),
            i32::from(params.iterate_tau_b),
        ];
        let res = self.inner.invoke(
            "PerformDirectAnalysis",
            &[
                InvokeArg::In(ComValue::I32(option.as_code())),
                InvokeArg::InByRef(ComValue::F64Array(float_params)),
                InvokeArg::InByRef(ComValue::I32Array(add_options)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_com_bool_return(&res.return_value, "PerformDirectAnalysis")
    }

    /// Adds an extended nonlinear analysis command (`PerformNonlinearAnalysisEx`).
    #[doc(alias = "PerformNonlinearAnalysisEx")]
    pub fn perform_nonlinear_analysis_ex(&self, options: &NonlinearAnalysisOptions) -> Result<()> {
        let disp_limit_data = match options.disp_limit {
            Some(target) => vec![
                f64::from(target.node.get()),
                f64::from(target.dof.as_code()),
                target.value,
            ],
            None => Vec::new(),
        };
        let res = self.inner.invoke(
            "PerformNonlinearAnalysisEx",
            &[
                InvokeArg::In(ComValue::I32(options.print_option.as_code())),
                InvokeArg::In(ComValue::F64(options.arclength)),
                InvokeArg::In(ComValue::I32(options.max_iterations)),
                InvokeArg::In(ComValue::F64(options.tolerance)),
                InvokeArg::In(ComValue::I32(options.steps)),
                InvokeArg::In(ComValue::I32(options.rebuild.as_code())),
                InvokeArg::In(ComValue::I32(i32::from(options.add_geometric_stiffness))),
                InvokeArg::In(ComValue::F64Array(disp_limit_data)),
            ],
        )?;
        check_com_bool_return(&res.return_value, "PerformNonlinearAnalysisEx")
    }

    /// Creates a steel design command block (`CreateSteelDesignCommand`).
    #[doc(alias = "CreateSteelDesignCommand")]
    pub fn create_steel_design_command(
        &self,
        design_code: i32,
        command_no: i32,
        int_values: &[i32],
        float_values: &[f64],
        string_values: &[&str],
        beams: &[BeamId],
    ) -> Result<()> {
        let strings: Vec<String> = string_values.iter().map(|s| (*s).to_string()).collect();
        let assign_ids: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "CreateSteelDesignCommand",
            &[
                InvokeArg::In(ComValue::I32(design_code)),
                InvokeArg::In(ComValue::I32(command_no)),
                InvokeArg::In(ComValue::I32Array(int_values.to_vec())),
                InvokeArg::In(ComValue::F64Array(float_values.to_vec())),
                InvokeArg::In(ComValue::StringArray(strings)),
                InvokeArg::In(ComValue::I32Array(assign_ids)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the floor diaphragm base elevation command.
    #[doc(alias = "SetFloorDiaphragmBaseCommand")]
    pub fn set_floor_diaphragm_base_command(&self, base_elevation: f64) -> Result<()> {
        let res = self.inner.invoke(
            "SetFloorDiaphragmBaseCommand",
            &[InvokeArg::In(ComValue::F64(base_elevation))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes the floor diaphragm base command.
    #[doc(alias = "DeleteFloorDiaphragmBaseCommand")]
    pub fn delete_floor_diaphragm_base_command(&self) -> Result<()> {
        let res = self.inner.invoke("DeleteFloorDiaphragmBaseCommand", &[])?;
        check_truthy_status(&res.return_value)
    }

    /// Sets a `CHECK SOFT STORY` seismic command for `design_code`.
    #[doc(alias = "SetCheckSoftStoryCommand")]
    pub fn set_check_soft_story_command(&self, design_code: i32) -> Result<()> {
        let res = self.inner.invoke(
            "SetCheckSoftStoryCommand",
            &[InvokeArg::In(ComValue::I32(design_code))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes the `CHECK SOFT STORY` command.
    #[doc(alias = "DeleteCheckSoftStoryCommand")]
    pub fn delete_check_soft_story_command(&self) -> Result<()> {
        let res = self.inner.invoke("DeleteCheckSoftStoryCommand", &[])?;
        check_truthy_status(&res.return_value)
    }

    /// Sets a `CHECK IRREGULARITIES` seismic command for `design_code`.
    #[doc(alias = "SetCheckIrregularitiesCommand")]
    pub fn set_check_irregularities_command(&self, design_code: i32) -> Result<()> {
        let res = self.inner.invoke(
            "SetCheckIrregularitiesCommand",
            &[InvokeArg::In(ComValue::I32(design_code))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes the `CHECK IRREGULARITIES` command.
    #[doc(alias = "DeleteCheckIrregularitiesCommand")]
    pub fn delete_check_irregularities_command(&self) -> Result<()> {
        let res = self.inner.invoke("DeleteCheckIrregularitiesCommand", &[])?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes all analysis commands from the active model.
    #[doc(alias = "DeleteAllAnalysisCommands")]
    pub fn delete_all_analysis_commands(&self) -> Result<()> {
        let res = self.inner.invoke("DeleteAllAnalysisCommands", &[])?;
        check_optional_status(&res.return_value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;
    use crate::types::{DisplacementTarget, MatrixRebuildFrequency, NodeId, NonlinearTargetDof};

    fn connect_command_mock() -> Result<(Rc<MockObject>, Command)> {
        let cmd_mock = MockObject::new("OSCommand");
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Command",
            Ok(ComValue::Object(Rc::clone(&cmd_mock) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        let staad = Staadium::connect_with(&transport)?;
        Ok((cmd_mock, staad.command()?))
    }

    #[test]
    fn invokes_analysis_commands() -> Result<()> {
        let (cmd_mock, cmd) = connect_command_mock()?;
        cmd_mock.push_response(
            "PerformAnalysis",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        cmd_mock.push_response(
            "DeleteAllAnalysisCommands",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;

        cmd.perform_analysis(PrintOption::StaticsCheck)?;
        cmd.delete_all_analysis_commands()?;
        assert_eq!(cmd_mock.calls()?.len(), 2);
        Ok(())
    }

    #[test]
    fn invokes_extended_analysis_commands() -> Result<()> {
        let (cmd_mock, cmd) = connect_command_mock()?;
        cmd_mock.set_handler("PerformBucklingAnalysisEx", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(15)),
                    InvokeArg::In(ComValue::I32(6)),
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        cmd_mock.set_handler("PerformCableAnalysisEx", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::InByRef(ComValue::I32Array(adv)),
                    InvokeArg::InByRef(ComValue::F64Array(params)),
                    InvokeArg::In(ComValue::I32(5)),
                ] if *adv == [0, 1] && params.len() == 3
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(-1),
                out_values: vec![],
            })
        })?;
        cmd_mock.set_handler("PerformDirectAnalysis", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::InByRef(ComValue::F64Array(params)),
                    InvokeArg::InByRef(ComValue::I32Array(opts)),
                    InvokeArg::In(ComValue::I32(6)),
                ] if params.len() == 4 && *opts == [0, 0]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;

        cmd.perform_buckling_analysis_ex(BucklingAnalysisMethod::Eigen, 15, PrintOption::All)?;
        cmd.perform_cable_analysis_ex(
            CableAnalysisMode::Advanced {
                reform_stiffness: false,
                geometric_matrix: true,
            },
            &[1.0, 300.0, 1e-6],
            PrintOption::Both,
        )?;
        cmd.perform_direct_analysis(
            DirectAnalysisOption::Lrfd,
            DirectAnalysisOptions::default(),
            PrintOption::All,
        )?;
        Ok(())
    }

    #[test]
    fn invokes_nonlinear_and_p_delta_analysis_commands() -> Result<()> {
        let (cmd_mock, cmd) = connect_command_mock()?;
        cmd_mock.set_handler("PerformNonlinearAnalysisEx", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(6)),
                    InvokeArg::In(ComValue::F64(_)),
                    InvokeArg::In(ComValue::I32(5)),
                    InvokeArg::In(ComValue::F64(_)),
                    InvokeArg::In(ComValue::I32(10)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::F64Array(limit)),
                ] if limit.len() == 3 && (limit[0] - 2.0).abs() < f64::EPSILON
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        cmd_mock.push_response(
            "PerformPDeltaAnalysisEx",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;

        cmd.perform_nonlinear_analysis_ex(&NonlinearAnalysisOptions {
            print_option: PrintOption::All,
            arclength: 0.0,
            max_iterations: 5,
            tolerance: 0.0009,
            steps: 10,
            rebuild: MatrixRebuildFrequency::PerLoadStep,
            add_geometric_stiffness: true,
            disp_limit: Some(DisplacementTarget {
                node: NodeId(2),
                dof: NonlinearTargetDof::GlobalZ,
                value: 0.01,
            }),
        })?;
        cmd.perform_p_delta_analysis_ex(20, PrintOption::Both, false, true)?;
        Ok(())
    }

    #[test]
    fn invokes_steel_design_and_seismic_commands() -> Result<()> {
        let (cmd_mock, cmd) = connect_command_mock()?;
        cmd_mock.set_handler("CreateSteelDesignCommand", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(9010)),
                    InvokeArg::In(ComValue::I32Array(ints)),
                    InvokeArg::In(ComValue::F64Array(floats)),
                    InvokeArg::In(ComValue::StringArray(strs)),
                    InvokeArg::In(ComValue::I32Array(assign)),
                ] if *ints == [9380, 9310] && floats.len() == 1 && *strs == ["W"] && *assign == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            })
        })?;
        for method in [
            "SetFloorDiaphragmBaseCommand",
            "DeleteFloorDiaphragmBaseCommand",
            "SetCheckSoftStoryCommand",
            "DeleteCheckSoftStoryCommand",
            "SetCheckIrregularitiesCommand",
            "DeleteCheckIrregularitiesCommand",
        ] {
            cmd_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::I32(1),
                    out_values: vec![],
                }),
            )?;
        }

        cmd.create_steel_design_command(
            1,
            9010,
            &[9380, 9310],
            &[300.0],
            &["W"],
            &[BeamId(1), BeamId(2)],
        )?;
        cmd.set_floor_diaphragm_base_command(100.0)?;
        cmd.delete_floor_diaphragm_base_command()?;
        cmd.set_check_soft_story_command(3)?;
        cmd.delete_check_soft_story_command()?;
        cmd.set_check_irregularities_command(3)?;
        cmd.delete_check_irregularities_command()?;
        Ok(())
    }
}

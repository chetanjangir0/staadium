//! Modal, buckling, time-history, and steel design output queries.

use crate::error::Result;
use crate::helpers::{
    check_optional_status, check_truthy_status, out_usize, query_count, vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, LoadCaseId, MemberSteelDesignForces, MemberSteelDesignResults, ModalMassParticipation,
    MultipleMemberSteelDesignResults, NodeDisplacements, NodeId, TimeHistoryDof, TimeHistoryMinMax,
    TimeHistoryResponseType, TimeHistoryStepInfo,
};

use super::Output;

impl Output {
    /// Returns the number of vibration modes extracted by dynamic analysis.
    #[doc(alias = "GetNoOfModesExtracted")]
    pub fn extracted_mode_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfModesExtracted")
    }

    /// Returns the natural frequency (in Hz) for 1-based `mode`.
    #[doc(alias = "GetModeFrequency")]
    pub fn mode_frequency(&self, mode: i32) -> Result<f64> {
        self.query_scalar_f64(
            "GetModeFrequency",
            &[
                InvokeArg::In(ComValue::I32(mode)),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns the 6-DOF modal displacements at `node` for `mode`.
    #[doc(alias = "GetModalDisplacementAtNode")]
    pub fn modal_displacement_at_node(
        &self,
        mode: i32,
        node: impl Into<NodeId>,
    ) -> Result<NodeDisplacements> {
        let values = self.query_f64_fixed::<6>(
            "GetModalDisplacementAtNode",
            &[
                InvokeArg::In(ComValue::I32(mode)),
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Self::parse_node_displacements(values))
    }

    /// Returns modal mass participation factors `(x, y, z)` for `mode`.
    #[doc(alias = "GetModalMassParticipationFactors")]
    pub fn modal_mass_participation_factors(&self, mode: i32) -> Result<ModalMassParticipation> {
        let res = self.inner.invoke(
            "GetModalMassParticipationFactors",
            &[
                InvokeArg::In(ComValue::I32(mode)),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetModalMassParticipationFactors", 3)?;
        Ok(ModalMassParticipation {
            x: outs[0].as_f64("GetModalMassParticipationFactors")?,
            y: outs[1].as_f64("GetModalMassParticipationFactors")?,
            z: outs[2].as_f64("GetModalMassParticipationFactors")?,
        })
    }

    /// Returns `true` if buckling analysis results are available.
    #[doc(alias = "IsBucklingAnalysisResultsAvailable")]
    pub fn is_buckling_analysis_results_available(&self) -> Result<bool> {
        let res = self
            .inner
            .invoke("IsBucklingAnalysisResultsAvailable", &[])?;
        res.return_value
            .as_bool("IsBucklingAnalysisResultsAvailable")
    }

    /// Returns the number of buckling factors computed by eigen-buckling analysis.
    #[doc(alias = "GetNoOfBucklingFactors")]
    pub fn buckling_factor_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfBucklingFactors")
    }

    /// Returns the buckling factor for `buckling_mode`.
    #[doc(alias = "GetBucklingFactor")]
    pub fn buckling_factor(&self, buckling_mode: i32) -> Result<f64> {
        self.query_scalar_f64(
            "GetBucklingFactor",
            &[
                InvokeArg::In(ComValue::I32(buckling_mode)),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns the 6-DOF buckling mode displacements at `node` for `buckling_mode`.
    #[doc(alias = "GetBucklingModeDisplacementAtNode")]
    pub fn buckling_mode_displacement_at_node(
        &self,
        buckling_mode: i32,
        node: impl Into<NodeId>,
    ) -> Result<NodeDisplacements> {
        let values = self.query_f64_fixed::<6>(
            "GetBucklingModeDisplacementAtNode",
            &[
                InvokeArg::In(ComValue::I32(buckling_mode)),
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Self::parse_node_displacements(values))
    }

    /// Returns the time-history integration step size (in seconds) and number of steps.
    #[doc(alias = "GetTimeHistoryIntegrationStepInfo")]
    pub fn time_history_integration_step_info(&self) -> Result<TimeHistoryStepInfo> {
        let res = self.inner.invoke(
            "GetTimeHistoryIntegrationStepInfo",
            &[InvokeArg::OutScalar(ScalarOutKind::F64)],
        )?;
        let step_count = out_usize(&res.return_value, "GetTimeHistoryIntegrationStepInfo")?;
        let (_, outs) = res.into_out_values("GetTimeHistoryIntegrationStepInfo", 1)?;
        let time_step = outs[0].as_f64("GetTimeHistoryIntegrationStepInfo")?;
        Ok(TimeHistoryStepInfo {
            time_step,
            step_count,
        })
    }

    /// Returns the time-history response at `node` for `dof` and `response_type` at `at_time` seconds.
    #[doc(alias = "GetTimeHistoryResponseAtTime")]
    pub fn time_history_response_at_time(
        &self,
        load_case: impl Into<LoadCaseId>,
        node: impl Into<NodeId>,
        dof: TimeHistoryDof,
        response_type: TimeHistoryResponseType,
        at_time: f64,
    ) -> Result<f64> {
        self.query_scalar_f64(
            "GetTimeHistoryResponseAtTime",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::I32(dof.as_code())),
                InvokeArg::In(ComValue::I32(response_type.as_code())),
                InvokeArg::In(ComValue::F64(at_time)),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns time-history response values at `node` across all integration steps for `dof`
    /// and `response_type`.
    #[doc(alias = "GetTimeHistoryResponse")]
    pub fn time_history_response(
        &self,
        load_case: impl Into<LoadCaseId>,
        node: impl Into<NodeId>,
        dof: TimeHistoryDof,
        response_type: TimeHistoryResponseType,
    ) -> Result<Vec<f64>> {
        let step_info = self.time_history_integration_step_info()?;
        if step_info.step_count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetTimeHistoryResponse",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::I32(dof.as_code())),
                InvokeArg::In(ComValue::I32(response_type.as_code())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: step_info.step_count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetTimeHistoryResponse", 1)?;
        outs.remove(0).into_f64_array("GetTimeHistoryResponse")
    }

    /// Returns the maximum and minimum time-history responses and their occurrence times at `node`.
    #[doc(alias = "GetTimeHistoryResponseMinMax")]
    pub fn time_history_response_min_max(
        &self,
        load_case: impl Into<LoadCaseId>,
        node: impl Into<NodeId>,
        dof: TimeHistoryDof,
        response_type: TimeHistoryResponseType,
    ) -> Result<TimeHistoryMinMax> {
        let res = self.inner.invoke(
            "GetTimeHistoryResponseMinMax",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::I32(dof.as_code())),
                InvokeArg::In(ComValue::I32(response_type.as_code())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetTimeHistoryResponseMinMax", 4)?;
        Ok(TimeHistoryMinMax {
            max: outs[0].as_f64("GetTimeHistoryResponseMinMax")?,
            max_time: outs[1].as_f64("GetTimeHistoryResponseMinMax")?,
            min: outs[2].as_f64("GetTimeHistoryResponseMinMax")?,
            min_time: outs[3].as_f64("GetTimeHistoryResponseMinMax")?,
        })
    }

    /// Returns the critical steel design utilization ratio for `beam`.
    #[doc(alias = "GetMemberSteelDesignRatio")]
    pub fn member_steel_design_ratio(&self, beam: impl Into<BeamId>) -> Result<f64> {
        self.query_scalar_f64(
            "GetMemberSteelDesignRatio",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns the design section name for `beam`, or `None` if unassigned/empty.
    #[doc(alias = "GetMemberDesignSectionName")]
    pub fn member_design_section_name(&self, beam: impl Into<BeamId>) -> Result<Option<String>> {
        let res = self.inner.invoke(
            "GetMemberDesignSectionName",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        let name = res.return_value.into_string("GetMemberDesignSectionName")?;
        if name.is_empty() {
            Ok(None)
        } else {
            Ok(Some(name))
        }
    }

    /// Returns steel design results for `beam` from the last parameter block designed.
    #[doc(alias = "GetMemberSteelDesignResults")]
    pub fn member_steel_design_results(
        &self,
        beam: impl Into<BeamId>,
    ) -> Result<MemberSteelDesignResults> {
        let res = self.inner.invoke(
            "GetMemberSteelDesignResults",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetMemberSteelDesignResults", 10)?;
        let kl_by_r = outs[9].as_f64("GetMemberSteelDesignResults")?;
        let forces = outs
            .remove(8)
            .into_f64_array("GetMemberSteelDesignResults")?;
        let [fx, my, mz] = vec_into_fixed(forces, "GetMemberSteelDesignResults")?;
        let design_section = outs.remove(7).into_string("GetMemberSteelDesignResults")?;
        let critical_clause = outs.remove(6).into_string("GetMemberSteelDesignResults")?;
        let critical_section = outs[5].as_f64("GetMemberSteelDesignResults")?;
        let critical_load_case = LoadCaseId(outs[4].as_i32("GetMemberSteelDesignResults")?);
        let allowable_ratio = outs[3].as_f64("GetMemberSteelDesignResults")?;
        let critical_ratio = outs[2].as_f64("GetMemberSteelDesignResults")?;
        let design_status = outs.remove(1).into_string("GetMemberSteelDesignResults")?;
        let design_code = outs.remove(0).into_string("GetMemberSteelDesignResults")?;
        Ok(MemberSteelDesignResults {
            design_code,
            design_status,
            critical_ratio,
            allowable_ratio,
            critical_load_case,
            critical_section,
            critical_clause,
            design_section,
            design_forces: MemberSteelDesignForces { fx, my, mz },
            kl_by_r,
        })
    }

    /// Returns the minimum steel design failure ratio across all members in the model.
    #[doc(alias = "GetMemberSteelDesignMinFailureRatio")]
    pub fn member_steel_design_min_failure_ratio(&self) -> Result<f64> {
        self.query_scalar_f64(
            "GetMemberSteelDesignMinFailureRatio",
            &[InvokeArg::OutScalar(ScalarOutKind::F64)],
        )
    }

    /// Returns the maximum steel design failure ratio across all members in the model.
    #[doc(alias = "GetMemberSteelDesignMaxFailureRatio")]
    pub fn member_steel_design_max_failure_ratio(&self) -> Result<f64> {
        self.query_scalar_f64(
            "GetMemberSteelDesignMaxFailureRatio",
            &[InvokeArg::OutScalar(ScalarOutKind::F64)],
        )
    }

    /// Returns `true` if steel design results from multiple parameter blocks are available.
    #[doc(alias = "IsMultipleMemberSteelDesignResultsAvailable")]
    pub fn is_multiple_member_steel_design_results_available(&self) -> Result<bool> {
        let res = self
            .inner
            .invoke("IsMultipleMemberSteelDesignResultsAvailable", &[])?;
        res.return_value
            .as_bool("IsMultipleMemberSteelDesignResultsAvailable")
    }

    /// Returns the number of steel design parameter blocks in the model.
    #[doc(alias = "GetSteelDesignParameterBlockCount")]
    pub fn steel_design_parameter_block_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetSteelDesignParameterBlockCount")
    }

    /// Returns the steel design parameter block name at 0-based `index`.
    #[doc(alias = "GetSteelDesignParameterBlockNameByIndex")]
    pub fn steel_design_parameter_block_name_by_index(&self, index: i32) -> Result<String> {
        let res = self.inner.invoke(
            "GetSteelDesignParameterBlockNameByIndex",
            &[
                InvokeArg::In(ComValue::I32(index)),
                InvokeArg::OutScalar(ScalarOutKind::String),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetSteelDesignParameterBlockNameByIndex", 1)?;
        outs.remove(0)
            .into_string("GetSteelDesignParameterBlockNameByIndex")
    }

    /// Returns the critical steel design ratio for `beam` under `param_block_name`.
    #[doc(alias = "GetMultipleMemberSteelDesignRatio")]
    pub fn multiple_member_steel_design_ratio(
        &self,
        param_block_name: &str,
        beam: impl Into<BeamId>,
    ) -> Result<f64> {
        self.query_scalar_f64(
            "GetMultipleMemberSteelDesignRatio",
            &[
                InvokeArg::In(ComValue::String(param_block_name.to_string())),
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns steel design results for `beam` under `param_block_name`.
    #[doc(alias = "GetMultipleMemberSteelDesignResults")]
    pub fn multiple_member_steel_design_results(
        &self,
        param_block_name: &str,
        beam: impl Into<BeamId>,
    ) -> Result<MultipleMemberSteelDesignResults> {
        let res = self.inner.invoke(
            "GetMultipleMemberSteelDesignResults",
            &[
                InvokeArg::In(ComValue::String(param_block_name.to_string())),
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetMultipleMemberSteelDesignResults", 7)?;
        let design_section = outs
            .remove(6)
            .into_string("GetMultipleMemberSteelDesignResults")?;
        let critical_clause = outs
            .remove(5)
            .into_string("GetMultipleMemberSteelDesignResults")?;
        let critical_load_case = LoadCaseId(outs[4].as_i32("GetMultipleMemberSteelDesignResults")?);
        let allowable_ratio = outs[3].as_f64("GetMultipleMemberSteelDesignResults")?;
        let critical_ratio = outs[2].as_f64("GetMultipleMemberSteelDesignResults")?;
        let design_status = outs
            .remove(1)
            .into_string("GetMultipleMemberSteelDesignResults")?;
        let design_code = outs
            .remove(0)
            .into_string("GetMultipleMemberSteelDesignResults")?;
        Ok(MultipleMemberSteelDesignResults {
            design_code,
            design_status,
            critical_ratio,
            allowable_ratio,
            critical_load_case,
            critical_clause,
            design_section,
        })
    }

    /// Returns the maximum critical steel design ratio across all parameter blocks for `beam`.
    #[doc(alias = "GetMultipleMemberSteelDesignMaxRatio")]
    pub fn multiple_member_steel_design_max_ratio(&self, beam: impl Into<BeamId>) -> Result<f64> {
        self.query_scalar_f64(
            "GetMultipleMemberSteelDesignMaxRatio",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockObject;
    use crate::output::test_support::setup_staad_with_output;
    use crate::transport::InvokeResult;

    #[test]
    fn queries_modal_and_buckling_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetNoOfModesExtracted",
            Ok(InvokeResult {
                return_value: ComValue::I32(6),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetModeFrequency",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(3.45)],
            }),
        )?;
        out_mock.push_response(
            "GetModalDisplacementAtNode",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![0.1, 0.2, 0.3, 0.0, 0.0, 0.0])],
            }),
        )?;
        out_mock.push_response(
            "GetModalMassParticipationFactors",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(72.5), ComValue::F64(0.5), ComValue::F64(12.0)],
            }),
        )?;
        out_mock.push_response(
            "IsBucklingAnalysisResultsAvailable",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetNoOfBucklingFactors",
            Ok(InvokeResult {
                return_value: ComValue::I32(4),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetBucklingFactor",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(4.12)],
            }),
        )?;
        out_mock.push_response(
            "GetBucklingModeDisplacementAtNode",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0])],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        assert_eq!(out.extracted_mode_count()?, 6);
        assert!((out.mode_frequency(1)? - 3.45).abs() < f64::EPSILON);
        assert!((out.modal_displacement_at_node(1, 1)?.dz - 0.3).abs() < f64::EPSILON);
        assert!((out.modal_mass_participation_factors(1)?.x - 72.5).abs() < f64::EPSILON);

        assert!(out.is_buckling_analysis_results_available()?);
        assert_eq!(out.buckling_factor_count()?, 4);
        assert!((out.buckling_factor(1)? - 4.12).abs() < f64::EPSILON);
        assert!((out.buckling_mode_displacement_at_node(1, 1)?.dx - 1.0).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn queries_time_history_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetTimeHistoryIntegrationStepInfo",
            Ok(InvokeResult {
                return_value: ComValue::I32(3),
                out_values: vec![ComValue::F64(0.01)],
            }),
        )?;
        out_mock.push_response(
            "GetTimeHistoryResponseAtTime",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::F64(0.25)],
            }),
        )?;
        out_mock.push_response(
            "GetTimeHistoryIntegrationStepInfo",
            Ok(InvokeResult {
                return_value: ComValue::I32(3),
                out_values: vec![ComValue::F64(0.01)],
            }),
        )?;
        out_mock.push_response(
            "GetTimeHistoryResponse",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::F64Array(vec![0.0, 0.12, 0.25])],
            }),
        )?;
        out_mock.push_response(
            "GetTimeHistoryIntegrationStepInfo",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::F64(0.01)],
            }),
        )?;
        out_mock.push_response(
            "GetTimeHistoryResponseMinMax",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::F64(0.5),
                    ComValue::F64(1.2),
                    ComValue::F64(-0.4),
                    ComValue::F64(2.4),
                ],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        let th_info = out.time_history_integration_step_info()?;
        assert_eq!(th_info.step_count, 3);
        assert!(
            (out.time_history_response_at_time(
                0,
                1,
                TimeHistoryDof::Fx,
                TimeHistoryResponseType::Velocity,
                1.0
            )? - 0.25)
                .abs()
                < f64::EPSILON
        );
        assert_eq!(
            out.time_history_response(0, 1, TimeHistoryDof::Fx, TimeHistoryResponseType::Velocity)?,
            vec![0.0, 0.12, 0.25]
        );
        assert_eq!(
            out.time_history_response(0, 1, TimeHistoryDof::Fx, TimeHistoryResponseType::Velocity)?,
            Vec::new()
        );
        let th_mm = out.time_history_response_min_max(
            0,
            1,
            TimeHistoryDof::Fx,
            TimeHistoryResponseType::Displacement,
        )?;
        assert!((th_mm.max - 0.5).abs() < f64::EPSILON);
        assert!((th_mm.min_time - 2.4).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn queries_single_block_steel_design_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetMemberSteelDesignRatio",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(0.78)],
            }),
        )?;
        out_mock.push_response(
            "GetMemberDesignSectionName",
            Ok(InvokeResult {
                return_value: ComValue::String("W14X90".to_string()),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetMemberDesignSectionName",
            Ok(InvokeResult {
                return_value: ComValue::String(String::new()),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetMemberSteelDesignResults",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::String("AISC 360-16".to_string()),
                    ComValue::String("PASS".to_string()),
                    ComValue::F64(0.78),
                    ComValue::F64(1.0),
                    ComValue::I32(101),
                    ComValue::F64(2.5),
                    ComValue::String("H1-1b".to_string()),
                    ComValue::String("W14X90".to_string()),
                    ComValue::F64Array(vec![150.0, 12.0, 85.0]),
                    ComValue::F64(42.5),
                ],
            }),
        )?;
        out_mock.push_response(
            "GetMemberSteelDesignMinFailureRatio",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(0.15)],
            }),
        )?;
        out_mock.push_response(
            "GetMemberSteelDesignMaxFailureRatio",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(0.95)],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        assert!((out.member_steel_design_ratio(1)? - 0.78).abs() < f64::EPSILON);
        assert_eq!(
            out.member_design_section_name(1)?,
            Some("W14X90".to_string())
        );
        assert_eq!(out.member_design_section_name(2)?, None);

        let dgn = out.member_steel_design_results(1)?;
        assert_eq!(dgn.critical_load_case, LoadCaseId(101));
        assert!((dgn.design_forces.mz - 85.0).abs() < f64::EPSILON);
        assert!((dgn.kl_by_r - 42.5).abs() < f64::EPSILON);

        assert!((out.member_steel_design_min_failure_ratio()? - 0.15).abs() < f64::EPSILON);
        assert!((out.member_steel_design_max_failure_ratio()? - 0.95).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn queries_multiple_block_steel_design_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "IsMultipleMemberSteelDesignResultsAvailable",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetSteelDesignParameterBlockCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetSteelDesignParameterBlockNameByIndex",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::String("BLOCK_1".to_string())],
            }),
        )?;
        out_mock.push_response(
            "GetMultipleMemberSteelDesignRatio",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(0.62)],
            }),
        )?;
        out_mock.push_response(
            "GetMultipleMemberSteelDesignResults",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::String("AISC 360-16".to_string()),
                    ComValue::String("PASS".to_string()),
                    ComValue::F64(0.62),
                    ComValue::F64(1.0),
                    ComValue::I32(102),
                    ComValue::String("F2-1".to_string()),
                    ComValue::String("W14X90".to_string()),
                ],
            }),
        )?;
        out_mock.push_response(
            "GetMultipleMemberSteelDesignMaxRatio",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::F64(0.84)],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        assert!(out.is_multiple_member_steel_design_results_available()?);
        assert_eq!(out.steel_design_parameter_block_count()?, 2);
        assert_eq!(
            out.steel_design_parameter_block_name_by_index(0)?,
            "BLOCK_1"
        );
        assert!(
            (out.multiple_member_steel_design_ratio("BLOCK_1", 1)? - 0.62).abs() < f64::EPSILON
        );

        let mdgn = out.multiple_member_steel_design_results("BLOCK_1", 1)?;
        assert_eq!(mdgn.critical_clause, "F2-1");
        assert!((out.multiple_member_steel_design_max_ratio(1)? - 0.84).abs() < f64::EPSILON);
        Ok(())
    }
}

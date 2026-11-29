//! Analytical and physical member force, stress, and displacement output queries.

use crate::error::Result;
use crate::helpers::check_optional_status;
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, CoordinateSystem, Force6, GlobalAxis, IntermediateDeflection, LoadCaseId,
    MaxBeamStresses, MemberEnd, MemberEndForces, MinMaxExtrema, MomentDirection, NodeDisplacements,
    PhysicalMemberId, Point3, SectionDisplacementExtrema, ShearDirection,
};

use super::Output;

impl Output {
    /// Returns `(dx, dy, dz)` end displacements for `beam` at `end` under `load_case`.
    #[doc(alias = "GetMemberEndDisplacements")]
    pub fn member_end_displacements(
        &self,
        beam: impl Into<BeamId>,
        end: MemberEnd,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<Point3> {
        let [dx, dy, dz] = self.query_f64_fixed::<3>(
            "GetMemberEndDisplacements",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        Ok(Point3::new(dx, dy, dz))
    }

    /// Returns member end forces `[FX, FY, FZ, MX, MY, MZ]` at `end` under `load_case`
    /// in either `Local` or `Global` coordinates.
    #[doc(alias = "GetMemberEndForces")]
    pub fn member_end_forces(
        &self,
        beam: impl Into<BeamId>,
        end: MemberEnd,
        load_case: impl Into<LoadCaseId>,
        coords: CoordinateSystem,
    ) -> Result<MemberEndForces> {
        let values = self.query_f64_fixed::<6>(
            "GetMemberEndForces",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
                InvokeArg::In(ComValue::I32(coords.as_code())),
            ],
        )?;
        Ok(Self::parse_force6(values))
    }

    /// Returns minimum/maximum bending moment and locations for `beam` along `direction`.
    #[doc(alias = "GetMinMaxBendingMoment")]
    pub fn min_max_bending_moment(
        &self,
        beam: impl Into<BeamId>,
        direction: MomentDirection,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<MinMaxExtrema> {
        self.query_min_max(
            "GetMinMaxBendingMoment",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::String(direction.as_str().to_string())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns minimum/maximum shear force and locations for `beam` along `direction`.
    #[doc(alias = "GetMinMaxShearForce")]
    pub fn min_max_shear_force(
        &self,
        beam: impl Into<BeamId>,
        direction: ShearDirection,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<MinMaxExtrema> {
        self.query_min_max(
            "GetMinMaxShearForce",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::String(direction.as_str().to_string())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns minimum/maximum axial force and locations for `beam` under `load_case`.
    #[doc(alias = "GetMinMaxAxialForce")]
    pub fn min_max_axial_force(
        &self,
        beam: impl Into<BeamId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<MinMaxExtrema> {
        self.query_min_max(
            "GetMinMaxAxialForce",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }

    /// Returns the maximum section displacement and its position along `beam` in global `axis`
    /// direction under `load_case`.
    #[doc(alias = "GetMaxSectionDisplacement")]
    pub fn max_section_displacement(
        &self,
        beam: impl Into<BeamId>,
        axis: GlobalAxis,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<SectionDisplacementExtrema> {
        let (max_displacement, position) = self.query_f64_pair(
            "GetMaxSectionDisplacement",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::String(axis.as_str().to_string())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        Ok(SectionDisplacementExtrema {
            max_displacement,
            position,
        })
    }

    /// Returns maximum compressive/tensile stresses and corner indices for `beam` under `load_case`.
    #[doc(alias = "GetMaxBeamStresses")]
    pub fn max_beam_stresses(
        &self,
        beam: impl Into<BeamId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<MaxBeamStresses> {
        let res = self.inner.invoke(
            "GetMaxBeamStresses",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetMaxBeamStresses", 4)?;
        Ok(MaxBeamStresses {
            max_compressive_stress: outs[0].as_f64("GetMaxBeamStresses")?,
            compressive_corner: outs[1].as_i32("GetMaxBeamStresses")?,
            max_tensile_stress: outs[2].as_f64("GetMaxBeamStresses")?,
            tensile_corner: outs[3].as_i32("GetMaxBeamStresses")?,
        })
    }

    /// Returns relative intermediate section displacements at `distance` from member start
    /// under `load_case`.
    #[doc(alias = "GetIntermediateMemberTransDisplacements")]
    pub fn intermediate_member_trans_displacements(
        &self,
        beam: impl Into<BeamId>,
        distance: f64,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<NodeDisplacements> {
        let values = self.query_f64_fixed::<6>(
            "GetIntermediateMemberTransDisplacements",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::F64(distance)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Self::parse_node_displacements(values))
    }

    /// Returns absolute intermediate section displacements at `distance` from member start
    /// under `load_case`.
    #[doc(alias = "GetIntermediateMemberAbsTransDisplacements")]
    pub fn intermediate_member_abs_trans_displacements(
        &self,
        beam: impl Into<BeamId>,
        distance: f64,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<NodeDisplacements> {
        let values = self.query_f64_fixed::<6>(
            "GetIntermediateMemberAbsTransDisplacements",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::F64(distance)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Self::parse_node_displacements(values))
    }

    /// Returns local section forces `[FX, FY, FZ, MX, MY, MZ]` at `distance` from `beam` start
    /// under `load_case`.
    #[doc(alias = "GetIntermediateMemberForcesAtDistance")]
    pub fn intermediate_member_forces_at_distance(
        &self,
        beam: impl Into<BeamId>,
        distance: f64,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<Force6> {
        let values = self.query_f64_fixed::<6>(
            "GetIntermediateMemberForcesAtDistance",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::F64(distance)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Self::parse_force6(values))
    }

    /// Returns intermediate local Y and Z deflections at `distance` from `beam` start
    /// under `load_case`.
    #[doc(alias = "GetIntermediateDeflectionAtDistance")]
    pub fn intermediate_deflection_at_distance(
        &self,
        beam: impl Into<BeamId>,
        distance: f64,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<IntermediateDeflection> {
        let (dy, dz) = self.query_f64_pair(
            "GetIntermediateDeflectionAtDistance",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::F64(distance)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        Ok(IntermediateDeflection { dy, dz })
    }

    /// Returns end forces `[FX, FY, FZ, MX, MY, MZ]` for physical member `member` at `end`
    /// under `load_case` in `coords`.
    #[doc(alias = "GetPMemberEndForces")]
    pub fn pmember_end_forces(
        &self,
        member: impl Into<PhysicalMemberId>,
        end: MemberEnd,
        load_case: impl Into<LoadCaseId>,
        coords: CoordinateSystem,
    ) -> Result<MemberEndForces> {
        let values = self.query_f64_fixed::<6>(
            "GetPMemberEndForces",
            &[
                InvokeArg::In(ComValue::I32(member.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
                InvokeArg::In(ComValue::I32(coords.as_code())),
            ],
        )?;
        Ok(Self::parse_force6(values))
    }

    /// Returns local section forces `[FX, FY, FZ, MX, MY, MZ]` at `distance` along physical
    /// member `member` under `load_case`.
    #[doc(alias = "GetPMemberIntermediateForcesAtDistance")]
    pub fn pmember_intermediate_forces_at_distance(
        &self,
        member: impl Into<PhysicalMemberId>,
        distance: f64,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<Force6> {
        let values = self.query_f64_fixed::<6>(
            "GetPMemberIntermediateForcesAtDistance",
            &[
                InvokeArg::In(ComValue::I32(member.into().get())),
                InvokeArg::In(ComValue::F64(distance)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Self::parse_force6(values))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockObject;
    use crate::output::test_support::setup_staad_with_output;
    use crate::transport::InvokeResult;

    #[test]
    fn queries_member_end_and_extrema_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetMemberEndDisplacements",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![0.1, -0.2, 0.05])],
            }),
        )?;
        out_mock.set_handler("GetMemberEndForces", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(1001)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 6
                    },
                    InvokeArg::In(ComValue::I32(0)),
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![50.0, 12.0, 0.0, 0.0, 0.0, 35.0])],
            })
        })?;
        out_mock.push_response(
            "GetMinMaxBendingMoment",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64(-40.0),
                    ComValue::F64(0.0),
                    ComValue::F64(25.0),
                    ComValue::F64(4.5),
                ],
            }),
        )?;
        out_mock.push_response(
            "GetMinMaxShearForce",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64(-15.0),
                    ComValue::F64(3.0),
                    ComValue::F64(18.0),
                    ComValue::F64(0.0),
                ],
            }),
        )?;
        out_mock.push_response(
            "GetMinMaxAxialForce",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64(-120.0),
                    ComValue::F64(0.0),
                    ComValue::F64(10.0),
                    ComValue::F64(5.0),
                ],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        let end_disp = out.member_end_displacements(1, MemberEnd::Start, 1)?;
        assert!((end_disp.y - (-0.2)).abs() < f64::EPSILON);

        let forces = out.member_end_forces(1, MemberEnd::Start, 1001, CoordinateSystem::Local)?;
        assert!((forces.fx - 50.0).abs() < f64::EPSILON);

        let mz = out.min_max_bending_moment(1, MomentDirection::Mz, 1001)?;
        assert!((mz.min - (-40.0)).abs() < f64::EPSILON);
        assert!((mz.max_position - 4.5).abs() < f64::EPSILON);

        let fy = out.min_max_shear_force(1, ShearDirection::Fy, 1)?;
        assert!((fy.max - 18.0).abs() < f64::EPSILON);

        let fx = out.min_max_axial_force(1, 1)?;
        assert!((fx.min - (-120.0)).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn queries_max_section_disp_and_beam_stresses() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetMaxSectionDisplacement",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(-12.4), ComValue::F64(2.5)],
            }),
        )?;
        out_mock.push_response(
            "GetMaxBeamStresses",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::F64(145.0),
                    ComValue::I32(1),
                    ComValue::F64(132.0),
                    ComValue::I32(3),
                ],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        let max_disp = out.max_section_displacement(1, GlobalAxis::Y, 1)?;
        assert!((max_disp.max_displacement - (-12.4)).abs() < f64::EPSILON);
        assert!((max_disp.position - 2.5).abs() < f64::EPSILON);

        let stresses = out.max_beam_stresses(1, 1)?;
        assert_eq!(stresses.compressive_corner, 1);
        assert_eq!(stresses.tensile_corner, 3);
        Ok(())
    }

    #[test]
    fn queries_intermediate_and_pmember_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetIntermediateMemberTransDisplacements",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![0.0, -1.5, 0.1, 0.0, 0.0, 0.0])],
            }),
        )?;
        out_mock.push_response(
            "GetIntermediateMemberAbsTransDisplacements",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![0.2, -3.5, 0.4, 0.0, 0.0, 0.0])],
            }),
        )?;
        out_mock.push_response(
            "GetIntermediateMemberForcesAtDistance",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![45.0, 8.0, 1.0, 0.5, 2.0, 22.0])],
            }),
        )?;
        out_mock.push_response(
            "GetIntermediateDeflectionAtDistance",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(-3.2), ComValue::F64(0.4)],
            }),
        )?;
        out_mock.push_response(
            "GetPMemberEndForces",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![60.0, 10.0, 2.0, 0.0, 3.0, 40.0])],
            }),
        )?;
        out_mock.push_response(
            "GetPMemberIntermediateForcesAtDistance",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![55.0, 5.0, 1.5, 0.2, 1.0, 18.0])],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        let rel = out.intermediate_member_trans_displacements(1, 1.5, 1)?;
        assert!((rel.dy - (-1.5)).abs() < f64::EPSILON);

        let abs = out.intermediate_member_abs_trans_displacements(1, 1.5, 1)?;
        assert!((abs.dy - (-3.5)).abs() < f64::EPSILON);

        let mid_forces = out.intermediate_member_forces_at_distance(1, 1.5, 1)?;
        assert!((mid_forces.mz - 22.0).abs() < f64::EPSILON);

        let defl = out.intermediate_deflection_at_distance(1, 1.5, 1)?;
        assert!((defl.dy - (-3.2)).abs() < f64::EPSILON);

        let pm_end = out.pmember_end_forces(1, MemberEnd::Start, 1, CoordinateSystem::Local)?;
        assert!((pm_end.fx - 60.0).abs() < f64::EPSILON);

        let pm_mid = out.pmember_intermediate_forces_at_distance(1, 2.0, 1)?;
        assert!((pm_mid.mz - 18.0).abs() < f64::EPSILON);
        Ok(())
    }
}

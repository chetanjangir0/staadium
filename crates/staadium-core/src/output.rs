//! Read-only `OpenSTAAD` `Output` automation wrapper (post-analysis results).

use std::rc::Rc;

use crate::error::Result;
use crate::helpers::{check_truthy_status, query_unit_bstr, vec_into_fixed};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, CoordinateSystem, Force6, LoadCaseId, MemberEnd, MemberEndForces, MinMaxExtrema,
    MomentDirection, NodeDisplacements, NodeId, Point3, ShearDirection, SupportReactions,
};

/// Wrapper around `OpenSTAAD`'s `Output` COM sub-object (`staad.Output`).
#[derive(Debug, Clone)]
pub struct Output {
    inner: Rc<dyn ComObject>,
}

impl Output {
    /// Creates an [`Output`] wrapper from an acquired `Output` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    fn query_f64_fixed<const N: usize>(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<[f64; N]> {
        let res = self.inner.invoke(method, args)?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(method, 1)?;
        let values = outs.remove(0).into_f64_array(method)?;
        vec_into_fixed(values, method)
    }

    fn query_min_max(&self, method: &'static str, args: &[InvokeArg]) -> Result<MinMaxExtrema> {
        let res = self.inner.invoke(method, args)?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values(method, 4)?;
        Ok(MinMaxExtrema {
            min: outs[0].as_f64(method)?,
            min_position: outs[1].as_f64(method)?,
            max: outs[2].as_f64(method)?,
            max_position: outs[3].as_f64(method)?,
        })
    }

    /// Returns the output unit string for nodal displacement (e.g. `"mm"`, `"in"`).
    #[doc(alias = "GetOutputUnitForDisplacement")]
    pub fn output_unit_for_displacement(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForDisplacement")
    }

    /// Returns the output unit string for nodal rotation (e.g. `"rad"`).
    #[doc(alias = "GetOutputUnitForRotation")]
    pub fn output_unit_for_rotation(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForRotation")
    }

    /// Returns the output unit string for forces (e.g. `"kN"`, `"kip"`).
    #[doc(alias = "GetOutputUnitForForce")]
    pub fn output_unit_for_force(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForForce")
    }

    /// Returns the output unit string for moments (e.g. `"kN-m"`, `"kip-ft"`).
    #[doc(alias = "GetOutputUnitForMoment")]
    pub fn output_unit_for_moment(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForMoment")
    }

    /// Returns the output unit string for stresses (e.g. `"MPa"`, `"ksi"`).
    #[doc(alias = "GetOutputUnitForStress")]
    pub fn output_unit_for_stress(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForStress")
    }

    /// Returns `true` if analysis results are available for the active model.
    #[doc(alias = "AreResultsAvailable")]
    pub fn are_results_available(&self) -> Result<bool> {
        let res = self.inner.invoke("AreResultsAvailable", &[])?;
        res.return_value.as_bool("AreResultsAvailable")
    }

    /// Returns the 6-DOF nodal displacements `(dx, dy, dz, rx, ry, rz)` for `node` under `load_case`.
    #[doc(alias = "GetNodeDisplacements")]
    pub fn node_displacements(
        &self,
        node: impl Into<NodeId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<NodeDisplacements> {
        let [dx, dy, dz, rx, ry, rz] = self.query_f64_fixed::<6>(
            "GetNodeDisplacements",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(NodeDisplacements {
            dx,
            dy,
            dz,
            rx,
            ry,
            rz,
        })
    }

    /// Returns global support reactions `[FX, FY, FZ, MX, MY, MZ]` for `node` under `load_case`.
    #[doc(alias = "GetSupportReactions")]
    pub fn support_reactions(
        &self,
        node: impl Into<NodeId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<SupportReactions> {
        let [fx, fy, fz, mx, my, mz] = self.query_f64_fixed::<6>(
            "GetSupportReactions",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Force6 {
            fx,
            fy,
            fz,
            mx,
            my,
            mz,
        })
    }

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
        let [fx, fy, fz, mx, my, mz] = self.query_f64_fixed::<6>(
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
        Ok(Force6 {
            fx,
            fy,
            fz,
            mx,
            my,
            mz,
        })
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

    /// Returns the critical steel design utilization ratio for `beam`.
    #[doc(alias = "GetMemberSteelDesignRatio")]
    pub fn member_steel_design_ratio(&self, beam: impl Into<BeamId>) -> Result<f64> {
        let res = self.inner.invoke(
            "GetMemberSteelDesignRatio",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetMemberSteelDesignRatio", 1)?;
        outs[0].as_f64("GetMemberSteelDesignRatio")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

    fn setup_staad_with_output(out_mock: &Rc<MockObject>) -> Result<Staadium> {
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Output",
            Ok(ComValue::Object(Rc::clone(out_mock) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        Staadium::connect_with(&transport)
    }

    #[test]
    fn queries_displacements_reactions_and_member_forces() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "AreResultsAvailable",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetNodeDisplacements",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![1.0, -2.5, 0.2, 0.0, 0.0, 0.01])],
            }),
        )?;
        out_mock.push_response(
            "GetSupportReactions",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::F64Array(vec![10.0, 120.5, -5.0, 0.0, 15.0, 2.0])],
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
            "GetMemberSteelDesignRatio",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(0.78)],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        assert!(out.are_results_available()?);
        let disp = out.node_displacements(1, 1001)?;
        assert!((disp.dy - (-2.5)).abs() < f64::EPSILON);

        let rxn = out.support_reactions(1, 1001)?;
        assert!((rxn.fy - 120.5).abs() < f64::EPSILON);

        let forces = out.member_end_forces(1, MemberEnd::Start, 1001, CoordinateSystem::Local)?;
        assert!((forces.fx - 50.0).abs() < f64::EPSILON);

        let mz = out.min_max_bending_moment(1, MomentDirection::Mz, 1001)?;
        assert!((mz.min - (-40.0)).abs() < f64::EPSILON);
        assert!((mz.max_position - 4.5).abs() < f64::EPSILON);

        let ratio = out.member_steel_design_ratio(1)?;
        assert!((ratio - 0.78).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn false_return_value_raises_openstaad_error() -> Result<()> {
        use crate::error::Error;
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetSupportReactions",
            Ok(InvokeResult {
                return_value: ComValue::Bool(false),
                out_values: vec![ComValue::F64Array(vec![0.0; 6])],
            }),
        )?;
        out_mock.push_response(
            "GetOutputUnitForForce",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String("kN".to_string())],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;
        let err = out.support_reactions(99, 1);
        assert!(matches!(err, Err(Error::OpenStaad { code: -1, .. })));
        assert_eq!(out.output_unit_for_force()?, "kN");
        Ok(())
    }
}

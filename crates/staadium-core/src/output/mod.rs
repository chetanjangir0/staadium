//! Read-only `OpenSTAAD` `Output` automation wrapper (post-analysis results).
//!
//! Fixes upstream `openstaadpy` bugs documented in `UPSTREAM_BUGS.md`.

mod dynamic_design;
mod member;
mod plate_solid;
mod units;

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{check_truthy_status, query_count_with_args, vec_into_fixed};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BasePressure, Force6, LoadCaseId, MatInfluenceArea, MinMaxExtrema, NodeDisplacements, NodeId,
    NonlinearNodeDisplacements, StaticCheckResult, SupportReactions,
};

/// Wrapper around `OpenSTAAD`'s `Output` COM sub-object (`staad.Output`).
#[derive(Debug, Clone)]
pub struct Output {
    pub(super) inner: Rc<dyn ComObject>,
}

impl Output {
    /// Creates an [`Output`] wrapper from an acquired `Output` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    pub(super) fn query_f64_fixed<const N: usize>(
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

    pub(super) fn query_scalar_f64(&self, method: &'static str, args: &[InvokeArg]) -> Result<f64> {
        let res = self.inner.invoke(method, args)?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values(method, 1)?;
        outs[0].as_f64(method)
    }

    pub(super) fn query_f64_pair(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<(f64, f64)> {
        let res = self.inner.invoke(method, args)?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values(method, 2)?;
        Ok((outs[0].as_f64(method)?, outs[1].as_f64(method)?))
    }

    pub(super) fn query_min_max(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<MinMaxExtrema> {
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

    pub(super) const fn parse_force6(values: [f64; 6]) -> Force6 {
        let [fx, fy, fz, mx, my, mz] = values;
        Force6 {
            fx,
            fy,
            fz,
            mx,
            my,
            mz,
        }
    }

    pub(super) const fn parse_node_displacements(values: [f64; 6]) -> NodeDisplacements {
        let [dx, dy, dz, rx, ry, rz] = values;
        NodeDisplacements {
            dx,
            dy,
            dz,
            rx,
            ry,
            rz,
        }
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
        let values = self.query_f64_fixed::<6>(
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
        Ok(Self::parse_node_displacements(values))
    }

    /// Returns global support reactions `[FX, FY, FZ, MX, MY, MZ]` for `node` under `load_case`.
    #[doc(alias = "GetSupportReactions")]
    pub fn support_reactions(
        &self,
        node: impl Into<NodeId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<SupportReactions> {
        let values = self.query_f64_fixed::<6>(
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
        Ok(Self::parse_force6(values))
    }

    /// Returns the number of nonlinear load steps for `load_case`.
    #[doc(alias = "GetNLLoadStep")]
    pub fn nl_load_step(&self, load_case: impl Into<LoadCaseId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetNLLoadStep",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )
    }

    /// Returns the load level and 6-DOF nodal displacements for `node` under `load_case` at `load_step`.
    #[doc(alias = "GetNLNodeDisplacements")]
    pub fn nl_node_displacements(
        &self,
        node: impl Into<NodeId>,
        load_case: impl Into<LoadCaseId>,
        load_step: i32,
    ) -> Result<NonlinearNodeDisplacements> {
        let res = self.inner.invoke(
            "GetNLNodeDisplacements",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(load_step)),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetNLNodeDisplacements", 2)?;
        let disp = outs.remove(1).into_f64_array("GetNLNodeDisplacements")?;
        let load_level = outs[0].as_f64("GetNLNodeDisplacements")?;
        let fixed = vec_into_fixed::<f64, 6>(disp, "GetNLNodeDisplacements")?;
        Ok(NonlinearNodeDisplacements {
            load_level,
            displacements: Self::parse_node_displacements(fixed),
        })
    }

    /// Returns the statics check loads and support reactions for `load_case`.
    #[doc(alias = "GetStaticCheckResult")]
    pub fn static_check_result(
        &self,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<StaticCheckResult> {
        let res = self.inner.invoke(
            "GetStaticCheckResult",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetStaticCheckResult", 2)?;
        let reactions = outs.remove(1).into_f64_array("GetStaticCheckResult")?;
        let loads = outs.remove(0).into_f64_array("GetStaticCheckResult")?;
        Ok(StaticCheckResult {
            loads: Self::parse_force6(vec_into_fixed(loads, "GetStaticCheckResult")?),
            reactions: Self::parse_force6(vec_into_fixed(reactions, "GetStaticCheckResult")?),
        })
    }

    /// Returns elastic mat influence areas `(yz, zx, xy)` for each node in `nodes`.
    ///
    /// Unlike `openstaadpy` (which erroneously sized output arrays using `GetSupportCount()`),
    /// this sizes all three output buffers to `nodes.len()` and short-circuits empty input.
    #[doc(alias = "GetMatInfluenceAreas")]
    pub fn mat_influence_areas(&self, nodes: &[NodeId]) -> Result<Vec<MatInfluenceArea>> {
        if nodes.is_empty() {
            return Ok(Vec::new());
        }
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let count = nodes.len();
        let res = self.inner.invoke(
            "GetMatInfluenceAreas",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_nodes)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetMatInfluenceAreas", 3)?;
        let xy = outs.remove(2).into_f64_array("GetMatInfluenceAreas")?;
        let zx = outs.remove(1).into_f64_array("GetMatInfluenceAreas")?;
        let yz = outs.remove(0).into_f64_array("GetMatInfluenceAreas")?;
        if yz.len() != count || zx.len() != count || xy.len() != count {
            return Err(Error::TypeMismatch {
                operation: "GetMatInfluenceAreas",
                expected: "three equal-length influence area arrays",
                actual: format!(
                    "expected {count}, got ({}, {}, {})",
                    yz.len(),
                    zx.len(),
                    xy.len()
                ),
            });
        }
        Ok(yz
            .into_iter()
            .zip(zx)
            .zip(xy)
            .map(|((yz_val, zx_val), xy_val)| MatInfluenceArea {
                yz: yz_val,
                zx: zx_val,
                xy: xy_val,
            })
            .collect())
    }

    /// Returns global X, Y, and Z base pressures for each node in `nodes` under `load_case`.
    #[doc(alias = "GetBasePressures")]
    pub fn base_pressures(
        &self,
        load_case: impl Into<LoadCaseId>,
        nodes: &[NodeId],
    ) -> Result<Vec<BasePressure>> {
        if nodes.is_empty() {
            return Ok(Vec::new());
        }
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let count = nodes.len();
        let res = self.inner.invoke(
            "GetBasePressures",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::InByRef(ComValue::I32Array(raw_nodes)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetBasePressures", 3)?;
        let z = outs.remove(2).into_f64_array("GetBasePressures")?;
        let y = outs.remove(1).into_f64_array("GetBasePressures")?;
        let x = outs.remove(0).into_f64_array("GetBasePressures")?;
        if x.len() != count || y.len() != count || z.len() != count {
            return Err(Error::TypeMismatch {
                operation: "GetBasePressures",
                expected: "three equal-length base pressure arrays",
                actual: format!(
                    "expected {count}, got ({}, {}, {})",
                    x.len(),
                    y.len(),
                    z.len()
                ),
            });
        }
        Ok(x.into_iter()
            .zip(y)
            .zip(z)
            .map(|((bx, by), bz)| BasePressure {
                x: bx,
                y: by,
                z: bz,
            })
            .collect())
    }
}

#[cfg(test)]
pub(super) mod test_support {
    use std::rc::Rc;

    use crate::client::Staadium;
    use crate::error::Result;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::ComValue;

    pub(super) fn setup_staad_with_output(out_mock: &Rc<MockObject>) -> Result<Staadium> {
        let root = MockObject::new("OSRoot");
        root.set_property("Output", Ok(ComValue::Object(Rc::clone(out_mock) as Rc<_>)))?;
        let transport = MockTransport::with_root(root);
        Staadium::connect_with(&transport)
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::setup_staad_with_output;
    use super::*;
    use crate::mock::MockObject;
    use crate::transport::InvokeResult;

    #[test]
    fn queries_nodal_reactions_and_static_check() -> Result<()> {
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
        out_mock.push_response(
            "GetNLLoadStep",
            Ok(InvokeResult {
                return_value: ComValue::I32(30),
                out_values: vec![],
            }),
        )?;
        out_mock.push_response(
            "GetNLNodeDisplacements",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64(0.75),
                    ComValue::F64Array(vec![0.1, -0.2, 0.3, 0.01, 0.02, 0.03]),
                ],
            }),
        )?;
        out_mock.push_response(
            "GetStaticCheckResult",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64Array(vec![0.0, -100.0, 0.0, 0.0, 0.0, 0.0]),
                    ComValue::F64Array(vec![0.0, 100.0, 0.0, 0.0, 0.0, 0.0]),
                ],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        assert!(out.are_results_available()?);
        let disp = out.node_displacements(1, 1001)?;
        assert!((disp.dy - (-2.5)).abs() < f64::EPSILON);

        let rxn = out.support_reactions(1, 1001)?;
        assert!((rxn.fy - 120.5).abs() < f64::EPSILON);

        assert_eq!(out.nl_load_step(1)?, 30);
        let nl = out.nl_node_displacements(1, 1, 30)?;
        assert!((nl.load_level - 0.75).abs() < f64::EPSILON);
        assert!((nl.displacements.dz - 0.3).abs() < f64::EPSILON);

        let statics = out.static_check_result(1)?;
        assert!((statics.loads.fy - (-100.0)).abs() < f64::EPSILON);
        assert!((statics.reactions.fy - 100.0).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn queries_mat_influence_areas_and_base_pressures() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.set_handler("GetMatInfluenceAreas", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::InByRef(ComValue::I32Array(nodes)),
                    InvokeArg::OutArray { kind: ArrayOutKind::F64, len: 2 },
                    InvokeArg::OutArray { kind: ArrayOutKind::F64, len: 2 },
                    InvokeArg::OutArray { kind: ArrayOutKind::F64, len: 2 },
                ] if nodes == &[1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64Array(vec![1.5, 2.5]),
                    ComValue::F64Array(vec![3.0, 4.0]),
                    ComValue::F64Array(vec![5.0, 6.0]),
                ],
            })
        })?;
        out_mock.push_response(
            "GetBasePressures",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64Array(vec![1.0, 2.0]),
                    ComValue::F64Array(vec![-50.0, -60.0]),
                    ComValue::F64Array(vec![0.5, 0.6]),
                ],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        assert_eq!(out.mat_influence_areas(&[])?, Vec::new());
        let areas = out.mat_influence_areas(&[NodeId(1), NodeId(2)])?;
        assert_eq!(areas.len(), 2);
        assert!((areas[1].xy - 6.0).abs() < f64::EPSILON);

        assert_eq!(out.base_pressures(1, &[])?, Vec::new());
        let pressures = out.base_pressures(1, &[NodeId(1), NodeId(2)])?;
        assert!((pressures[0].y - (-50.0)).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn false_return_value_raises_openstaad_error() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetSupportReactions",
            Ok(InvokeResult {
                return_value: ComValue::Bool(false),
                out_values: vec![ComValue::F64Array(vec![0.0; 6])],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;
        let err = out.support_reactions(99, 1);
        assert!(matches!(err, Err(Error::OpenStaad { code: -1, .. })));
        Ok(())
    }
}

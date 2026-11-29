//! Self-weight, nodal loads, support displacements, member loads, temperature, and strain loads.

use crate::error::Result;
use crate::helpers::{check_optional_status, check_truthy_status, query_count_with_args};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg};
use crate::types::{
    BeamId, Force6, GlobalAxis, MemberConcentratedLoad, MemberLinearVaryingLoad,
    MemberLoadDirection, MemberTrapezoidalLoad, MemberUniformLoad, NodeId,
};

use super::Load;

impl Load {
    /// Adds self-weight along `direction` with `factor` to the specified `entity_ids`
    /// (beams, plates, or solids) in the active load case.
    #[doc(alias = "AddSelfWeightInXYZToGeometry")]
    pub fn add_self_weight_to_geometry(
        &self,
        entity_ids: &[i32],
        direction: GlobalAxis,
        factor: f64,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AddSelfWeightInXYZToGeometry",
            &[
                InvokeArg::In(ComValue::I32Array(entity_ids.to_vec())),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(factor)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a support displacement along `direction` to `nodes` in the active load case.
    #[doc(alias = "AddSupportDisplacement")]
    pub fn add_support_displacement(
        &self,
        nodes: &[NodeId],
        direction: GlobalAxis,
        displacement: f64,
    ) -> Result<()> {
        let raw_nodes = Self::raw_node_ids(nodes);
        let res = self.inner.invoke(
            "AddSupportDisplacement",
            &[
                InvokeArg::In(ComValue::I32Array(raw_nodes)),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(displacement)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Returns the number of nodal loads applied to `node` in the active load case.
    #[doc(alias = "GetNodalLoadCount")]
    pub fn nodal_load_count(&self, node: impl Into<NodeId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetNodalLoadCount",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )
    }

    /// Returns all nodal force/moment vectors applied to `node` in the active load case.
    #[doc(alias = "GetNodalLoads")]
    pub fn nodal_loads(&self, node: impl Into<NodeId>) -> Result<Vec<Force6>> {
        let node_id = node.into();
        let count = self.nodal_load_count(node_id)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetNodalLoads",
            &[
                InvokeArg::In(ComValue::I32(node_id.get())),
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
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetNodalLoads", 6)?;
        let fx = outs.remove(0).into_f64_array("GetNodalLoads")?;
        let fy = outs.remove(0).into_f64_array("GetNodalLoads")?;
        let fz = outs.remove(0).into_f64_array("GetNodalLoads")?;
        let mx = outs.remove(0).into_f64_array("GetNodalLoads")?;
        let my = outs.remove(0).into_f64_array("GetNodalLoads")?;
        let mz = outs.remove(0).into_f64_array("GetNodalLoads")?;

        let mut loads = Vec::with_capacity(count);
        for i in 0..fx
            .len()
            .min(fy.len())
            .min(fz.len())
            .min(mx.len())
            .min(my.len())
            .min(mz.len())
        {
            loads.push(Force6 {
                fx: fx[i],
                fy: fy[i],
                fz: fz[i],
                mx: mx[i],
                my: my[i],
                mz: mz[i],
            });
        }
        Ok(loads)
    }

    /// Returns the number of uniformly distributed forces applied to `beam`.
    #[doc(alias = "GetUDLLoadCount")]
    pub fn udl_load_count(&self, beam: impl Into<BeamId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetUDLLoadCount",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns all uniformly distributed forces applied to `beam`.
    #[doc(alias = "GetUDLLoads")]
    pub fn udl_loads(&self, beam: impl Into<BeamId>) -> Result<Vec<MemberUniformLoad>> {
        let beam_id = beam.into();
        let count = self.udl_load_count(beam_id)?;
        let Some((dirs, mag, d1, d2, d3)) =
            self.query_beam_1i_4f("GetUDLLoads", beam_id, count, true)?
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..dirs
            .len()
            .min(mag.len())
            .min(d1.len())
            .min(d2.len())
            .min(d3.len())
        {
            out.push(MemberUniformLoad {
                direction: MemberLoadDirection::try_from_code(dirs[i], "GetUDLLoads")?,
                magnitude: mag[i],
                d1: d1[i],
                d2: d2[i],
                d3: d3[i],
            });
        }
        Ok(out)
    }

    /// Adds a uniformly distributed moment to `beams` in the active load case.
    #[doc(alias = "AddMemberUniformMoment")]
    pub fn add_member_uniform_moment(
        &self,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        moment: f64,
        d1: f64,
        d2: f64,
        d3: f64,
    ) -> Result<()> {
        self.invoke_member_load_4f(
            "AddMemberUniformMoment",
            beams,
            direction,
            moment,
            d1,
            d2,
            d3,
        )
    }

    /// Returns the number of uniformly distributed moments applied to `beam`.
    #[doc(alias = "GetUNIMomentCount")]
    pub fn uni_moment_count(&self, beam: impl Into<BeamId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetUNIMomentCount",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns all uniformly distributed moments applied to `beam`.
    #[doc(alias = "GetUNIMoments")]
    pub fn uni_moments(&self, beam: impl Into<BeamId>) -> Result<Vec<MemberUniformLoad>> {
        let beam_id = beam.into();
        let count = self.uni_moment_count(beam_id)?;
        let Some((dirs, mag, d1, d2, d3)) =
            self.query_beam_1i_4f("GetUNIMoments", beam_id, count, false)?
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..dirs
            .len()
            .min(mag.len())
            .min(d1.len())
            .min(d2.len())
            .min(d3.len())
        {
            out.push(MemberUniformLoad {
                direction: MemberLoadDirection::try_from_code(dirs[i], "GetUNIMoments")?,
                magnitude: mag[i],
                d1: d1[i],
                d2: d2[i],
                d3: d3[i],
            });
        }
        Ok(out)
    }

    /// Adds a concentrated force to `beams` in the active load case (`direction` in `LocalX..=GlobalZ`).
    #[doc(alias = "AddMemberConcForce")]
    pub fn add_member_conc_force(
        &self,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        force: f64,
        d1: f64,
        d2: f64,
    ) -> Result<()> {
        self.invoke_member_load_3f("AddMemberConcForce", beams, direction, force, d1, d2)
    }

    /// Returns the number of concentrated forces applied to `beam`.
    #[doc(alias = "GetConcForceCount")]
    pub fn conc_force_count(&self, beam: impl Into<BeamId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetConcForceCount",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns all concentrated forces applied to `beam`.
    #[doc(alias = "GetConcForces")]
    pub fn conc_forces(&self, beam: impl Into<BeamId>) -> Result<Vec<MemberConcentratedLoad>> {
        let beam_id = beam.into();
        let count = self.conc_force_count(beam_id)?;
        let Some((dirs, mag, d1, d2)) = self.query_beam_1i_3f("GetConcForces", beam_id, count)?
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..dirs.len().min(mag.len()).min(d1.len()).min(d2.len()) {
            out.push(MemberConcentratedLoad {
                direction: MemberLoadDirection::try_from_code(dirs[i], "GetConcForces")?,
                magnitude: mag[i],
                d1: d1[i],
                d2: d2[i],
            });
        }
        Ok(out)
    }

    /// Adds a concentrated moment to `beams` in the active load case (`direction` in `LocalX..=GlobalZ`).
    #[doc(alias = "AddMemberConcMoment")]
    pub fn add_member_conc_moment(
        &self,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        moment: f64,
        d1: f64,
        d2: f64,
    ) -> Result<()> {
        self.invoke_member_load_3f("AddMemberConcMoment", beams, direction, moment, d1, d2)
    }

    /// Returns the number of concentrated moments applied to `beam`.
    #[doc(alias = "GetConcMomentCount")]
    pub fn conc_moment_count(&self, beam: impl Into<BeamId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetConcMomentCount",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns all concentrated moments applied to `beam`.
    #[doc(alias = "GetConcMoments")]
    pub fn conc_moments(&self, beam: impl Into<BeamId>) -> Result<Vec<MemberConcentratedLoad>> {
        let beam_id = beam.into();
        let count = self.conc_moment_count(beam_id)?;
        let Some((dirs, mag, d1, d2)) = self.query_beam_1i_3f("GetConcMoments", beam_id, count)?
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..dirs.len().min(mag.len()).min(d1.len()).min(d2.len()) {
            out.push(MemberConcentratedLoad {
                direction: MemberLoadDirection::try_from_code(dirs[i], "GetConcMoments")?,
                magnitude: mag[i],
                d1: d1[i],
                d2: d2[i],
            });
        }
        Ok(out)
    }

    /// Adds a linearly varying load to `beams` (`direction` in `LocalX..=LocalZ`).
    #[doc(alias = "AddMemberLinearVari")]
    pub fn add_member_linear_varying(
        &self,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        w1: f64,
        w2: f64,
        w3: f64,
    ) -> Result<()> {
        self.invoke_member_load_3f("AddMemberLinearVari", beams, direction, w1, w2, w3)
    }

    /// Returns the number of linearly varying loads applied to `beam`.
    #[doc(alias = "GetLinearVaryingLoadCount")]
    pub fn linear_varying_load_count(&self, beam: impl Into<BeamId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetLinearVaryingLoadCount",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns all linearly varying loads applied to `beam`.
    ///
    /// Unlike `openstaadpy` (which erroneously passed the load count instead of `beam`),
    /// this passes `beam` as the first COM argument.
    #[doc(alias = "GetLinearVaryingLoads")]
    pub fn linear_varying_loads(
        &self,
        beam: impl Into<BeamId>,
    ) -> Result<Vec<MemberLinearVaryingLoad>> {
        let beam_id = beam.into();
        let count = self.linear_varying_load_count(beam_id)?;
        let Some((dirs, w1, w2, w3)) =
            self.query_beam_1i_3f("GetLinearVaryingLoads", beam_id, count)?
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..dirs.len().min(w1.len()).min(w2.len()).min(w3.len()) {
            out.push(MemberLinearVaryingLoad {
                direction: MemberLoadDirection::try_from_code(dirs[i], "GetLinearVaryingLoads")?,
                w1: w1[i],
                w2: w2[i],
                w3: w3[i],
            });
        }
        Ok(out)
    }

    /// Adds a trapezoidal load to `beams` in the active load case.
    #[doc(alias = "AddMemberTrapezoidal")]
    pub fn add_member_trapezoidal(
        &self,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        w1: f64,
        w2: f64,
        d1: f64,
        d2: f64,
    ) -> Result<()> {
        self.invoke_member_load_4f("AddMemberTrapezoidal", beams, direction, w1, w2, d1, d2)
    }

    /// Returns the number of trapezoidal loads applied to `beam`.
    #[doc(alias = "GetTrapLoadCount")]
    pub fn trap_load_count(&self, beam: impl Into<BeamId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetTrapLoadCount",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns all trapezoidal loads applied to `beam`.
    #[doc(alias = "GetTrapLoads")]
    pub fn trap_loads(&self, beam: impl Into<BeamId>) -> Result<Vec<MemberTrapezoidalLoad>> {
        let beam_id = beam.into();
        let count = self.trap_load_count(beam_id)?;
        let Some((dirs, w1, w2, d1, d2)) =
            self.query_beam_1i_4f("GetTrapLoads", beam_id, count, false)?
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::with_capacity(count);
        for i in 0..dirs
            .len()
            .min(w1.len())
            .min(w2.len())
            .min(d1.len())
            .min(d2.len())
        {
            out.push(MemberTrapezoidalLoad {
                direction: MemberLoadDirection::try_from_code(dirs[i], "GetTrapLoads")?,
                w1: w1[i],
                w2: w2[i],
                d1: d1[i],
                d2: d2[i],
            });
        }
        Ok(out)
    }

    /// Adds an area load of magnitude `load` to `beams` in the active load case.
    #[doc(alias = "AddMemberAreaLoad")]
    pub fn add_member_area_load(&self, beams: &[BeamId], load: f64) -> Result<()> {
        let raw_beams = Self::raw_beam_ids(beams);
        let res = self.inner.invoke(
            "AddMemberAreaLoad",
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::F64(load)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds fixed-end forces (`load_start` and `load_end`) to `beams` in the active load case.
    #[doc(alias = "AddMemberFixedEnd")]
    pub fn add_member_fixed_end(
        &self,
        beams: &[BeamId],
        load_start: Force6,
        load_end: Force6,
    ) -> Result<()> {
        let raw_beams = Self::raw_beam_ids(beams);
        let res = self.inner.invoke(
            "AddMemberFixedEnd",
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::F64Array(Self::force6_to_vec(load_start))),
                InvokeArg::In(ComValue::F64Array(Self::force6_to_vec(load_end))),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a temperature load to `elements` (beams or plates) in the active load case.
    #[doc(alias = "AddTemperatureLoad")]
    pub fn add_temperature_load(
        &self,
        elements: &[i32],
        axial_temp_change: f64,
        top_bottom_diff: f64,
        side_to_side_diff: f64,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AddTemperatureLoad",
            &[
                InvokeArg::In(ComValue::I32Array(elements.to_vec())),
                InvokeArg::In(ComValue::F64(axial_temp_change)),
                InvokeArg::In(ComValue::F64(top_bottom_diff)),
                InvokeArg::In(ComValue::F64(side_to_side_diff)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds an initial axial strain load (`axial_elongation`) to `elements` (beams or plates).
    #[doc(alias = "AddStrainLoad")]
    pub fn add_strain_load(&self, elements: &[i32], axial_elongation: f64) -> Result<()> {
        let res = self.inner.invoke(
            "AddStrainLoad",
            &[
                InvokeArg::In(ComValue::I32Array(elements.to_vec())),
                InvokeArg::In(ComValue::F64(axial_elongation)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    fn invoke_member_load_3f(
        &self,
        method: &'static str,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        v1: f64,
        v2: f64,
        v3: f64,
    ) -> Result<()> {
        let raw_beams = Self::raw_beam_ids(beams);
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(v1)),
                InvokeArg::In(ComValue::F64(v2)),
                InvokeArg::In(ComValue::F64(v3)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    #[allow(clippy::too_many_arguments)]
    fn invoke_member_load_4f(
        &self,
        method: &'static str,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        v1: f64,
        v2: f64,
        v3: f64,
        v4: f64,
    ) -> Result<()> {
        let raw_beams = Self::raw_beam_ids(beams);
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(v1)),
                InvokeArg::In(ComValue::F64(v2)),
                InvokeArg::In(ComValue::F64(v3)),
                InvokeArg::In(ComValue::F64(v4)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    #[allow(clippy::type_complexity)]
    fn query_beam_1i_4f(
        &self,
        method: &'static str,
        beam: BeamId,
        count: usize,
        false_means_empty: bool,
    ) -> Result<Option<(Vec<i32>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>)>> {
        if count == 0 {
            return Ok(None);
        }
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32(beam.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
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
        check_optional_status(&res.return_value)?;
        if false_means_empty && matches!(res.return_value, ComValue::Bool(false) | ComValue::I32(0))
        {
            return Ok(None);
        }
        let (_, mut outs) = res.into_out_values(method, 5)?;
        Ok(Some((
            outs.remove(0).into_i32_array(method)?,
            outs.remove(0).into_f64_array(method)?,
            outs.remove(0).into_f64_array(method)?,
            outs.remove(0).into_f64_array(method)?,
            outs.remove(0).into_f64_array(method)?,
        )))
    }

    #[allow(clippy::type_complexity)]
    fn query_beam_1i_3f(
        &self,
        method: &'static str,
        beam: BeamId,
        count: usize,
    ) -> Result<Option<(Vec<i32>, Vec<f64>, Vec<f64>, Vec<f64>)>> {
        if count == 0 {
            return Ok(None);
        }
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32(beam.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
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
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(method, 4)?;
        Ok(Some((
            outs.remove(0).into_i32_array(method)?,
            outs.remove(0).into_f64_array(method)?,
            outs.remove(0).into_f64_array(method)?,
            outs.remove(0).into_f64_array(method)?,
        )))
    }

    fn force6_to_vec(f: Force6) -> Vec<f64> {
        vec![f.fx, f.fy, f.fz, f.mx, f.my, f.mz]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::{ComObject, InvokeResult};
    use std::rc::Rc;

    fn setup_staad_with_load(load_mock: &Rc<MockObject>) -> Result<Staadium> {
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Load",
            Ok(ComValue::Object(Rc::clone(load_mock) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        Staadium::connect_with(&transport)
    }

    #[test]
    fn adds_nodal_and_member_loads() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        for method in [
            "AddSelfWeightInXYZToGeometry",
            "AddSupportDisplacement",
            "AddMemberUniformMoment",
            "AddMemberConcForce",
            "AddMemberConcMoment",
            "AddMemberLinearVari",
            "AddMemberTrapezoidal",
            "AddMemberAreaLoad",
            "AddMemberFixedEnd",
        ] {
            load_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Bool(true),
                    out_values: vec![],
                }),
            )?;
        }
        load_mock.push_response(
            "AddTemperatureLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "AddStrainLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.add_self_weight_to_geometry(&[1, 2], GlobalAxis::Y, -1.0)?;
        load.add_support_displacement(&[NodeId(1)], GlobalAxis::Y, -0.01)?;
        load.add_member_uniform_moment(
            &[BeamId(1)],
            MemberLoadDirection::LocalZ,
            5.0,
            0.0,
            3.0,
            0.0,
        )?;
        load.add_member_conc_force(&[BeamId(1)], MemberLoadDirection::GlobalY, -20.0, 1.5, 0.0)?;
        load.add_member_conc_moment(&[BeamId(1)], MemberLoadDirection::LocalZ, 12.0, 1.5, 0.0)?;
        load.add_member_linear_varying(&[BeamId(1)], MemberLoadDirection::LocalY, 0.0, -5.0, 0.0)?;
        load.add_member_trapezoidal(
            &[BeamId(1)],
            MemberLoadDirection::GlobalY,
            -2.0,
            -6.0,
            0.5,
            3.5,
        )?;
        load.add_member_area_load(&[BeamId(1)], -5.0)?;
        let f = Force6 {
            fx: 1.0,
            fy: -2.0,
            fz: 0.0,
            mx: 0.0,
            my: 0.0,
            mz: 3.0,
        };
        load.add_member_fixed_end(&[BeamId(1)], f, f)?;
        load.add_temperature_load(&[1], 25.0, 10.0, 0.0)?;
        load.add_strain_load(&[1], 0.001)?;
        Ok(())
    }

    #[test]
    fn queries_nodal_and_beam_loads_including_linear_varying_id_fix() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "GetNodalLoadCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetNodalLoads",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::F64Array(vec![1.0]),
                    ComValue::F64Array(vec![-10.0]),
                    ComValue::F64Array(vec![0.0]),
                    ComValue::F64Array(vec![0.0]),
                    ComValue::F64Array(vec![0.0]),
                    ComValue::F64Array(vec![2.5]),
                ],
            }),
        )?;
        load_mock.push_response(
            "GetUDLLoadCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetUDLLoads",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![5]),
                    ComValue::F64Array(vec![-12.5]),
                    ComValue::F64Array(vec![0.0]),
                    ComValue::F64Array(vec![4.0]),
                    ComValue::F64Array(vec![0.0]),
                ],
            }),
        )?;
        load_mock.push_response(
            "GetLinearVaryingLoadCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetLinearVaryingLoads", |args| {
            // Verify beam ID (42), NOT load count (1), is passed as arg 0.
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(42)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 1
                    },
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 1
                    },
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 1
                    },
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 1
                    },
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![2]),
                    ComValue::F64Array(vec![-1.0]),
                    ComValue::F64Array(vec![-5.0]),
                    ComValue::F64Array(vec![0.0]),
                ],
            })
        })?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        assert_eq!(load.nodal_loads(1)?.len(), 1);
        assert_eq!(load.udl_loads(42)?.len(), 1);
        assert_eq!(
            load.linear_varying_loads(42)?,
            vec![MemberLinearVaryingLoad {
                direction: MemberLoadDirection::LocalY,
                w1: -1.0,
                w2: -5.0,
                w3: 0.0,
            }]
        );
        Ok(())
    }
}

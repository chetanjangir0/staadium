//! Plate element loads, floor loads, influence areas, and enclosed zone loading.

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, checked_i32_len, query_count, query_count_with_args,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg};
use crate::types::{
    AxisBounds3, BeamId, BeamInfluenceArea, ElementConcLoad, ElementPressureSpec,
    ElementTrapezoidalPressureSpec, FloorLoadSpec, FloorLoadTarget, GlobalAxis,
    MemberLoadDirection, NodeId, PlateId,
};

use super::Load;

impl Load {
    /// Adds a full, partial, or concentrated pressure load to `plates` in the active load case.
    #[doc(alias = "AddElementPressure")]
    pub fn add_element_pressure(
        &self,
        plates: &[PlateId],
        spec: &ElementPressureSpec,
    ) -> Result<()> {
        let raw_plates = Self::raw_plate_ids(plates);
        let res = self.inner.invoke(
            "AddElementPressure",
            &[
                InvokeArg::In(ComValue::I32Array(raw_plates)),
                InvokeArg::In(ComValue::I32(spec.direction.as_code())),
                InvokeArg::In(ComValue::F64(spec.pressure)),
                InvokeArg::In(ComValue::F64(spec.x1)),
                InvokeArg::In(ComValue::F64(spec.y1)),
                InvokeArg::In(ComValue::F64(spec.x2)),
                InvokeArg::In(ComValue::F64(spec.y2)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a hydrostatic pressure load to `plates` (`load_direction` in `LocalZ..=GlobalZ`).
    #[doc(alias = "AddElementHydrostaticPressure")]
    pub fn add_element_hydrostatic_pressure(
        &self,
        plates: &[PlateId],
        load_direction: MemberLoadDirection,
        interpolate_axis: GlobalAxis,
        min_load: f64,
        max_load: f64,
    ) -> Result<()> {
        let raw_plates = Self::raw_plate_ids(plates);
        let res = self.inner.invoke(
            "AddElementHydrostaticPressure",
            &[
                InvokeArg::In(ComValue::I32Array(raw_plates)),
                InvokeArg::In(ComValue::I32(load_direction.as_code())),
                InvokeArg::In(ComValue::I32(interpolate_axis.as_code())),
                InvokeArg::In(ComValue::F64(min_load)),
                InvokeArg::In(ComValue::F64(max_load)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a trapezoidal pressure load to `plates` in the active load case.
    #[doc(alias = "AddElementTrapPressureEx")]
    pub fn add_element_trapezoidal_pressure(
        &self,
        plates: &[PlateId],
        spec: &ElementTrapezoidalPressureSpec,
    ) -> Result<()> {
        let raw_plates = Self::raw_plate_ids(plates);
        let res = self.inner.invoke(
            "AddElementTrapPressureEx",
            &[
                InvokeArg::In(ComValue::I32Array(raw_plates)),
                InvokeArg::In(ComValue::I32(spec.load_direction.as_code())),
                InvokeArg::In(ComValue::I32(spec.vary_direction.as_code())),
                InvokeArg::In(ComValue::F64(spec.start_pressure)),
                InvokeArg::In(ComValue::F64(spec.end_pressure)),
                InvokeArg::In(ComValue::F64(spec.pressure3)),
                InvokeArg::In(ComValue::F64(spec.pressure4)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Returns the number of pressure loads applied to `plate` in the active load case.
    #[doc(alias = "GetElementPressureLoadCount")]
    pub fn element_pressure_load_count(&self, plate: impl Into<PlateId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetElementPressureLoadCount",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Returns all pressure loads applied to `plate` in the active load case.
    ///
    /// Unlike `openstaadpy` (which erroneously passed the load count instead of `plate`),
    /// this passes `plate` as the first COM argument.
    #[doc(alias = "GetElementPressureLoads")]
    pub fn element_pressure_loads(
        &self,
        plate: impl Into<PlateId>,
    ) -> Result<Vec<ElementPressureSpec>> {
        let plate_id = plate.into();
        let count = self.element_pressure_load_count(plate_id)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetElementPressureLoads",
            &[
                InvokeArg::In(ComValue::I32(plate_id.get())),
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
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetElementPressureLoads", 6)?;
        let dirs = outs.remove(0).into_i32_array("GetElementPressureLoads")?;
        let p = outs.remove(0).into_f64_array("GetElementPressureLoads")?;
        let x1 = outs.remove(0).into_f64_array("GetElementPressureLoads")?;
        let y1 = outs.remove(0).into_f64_array("GetElementPressureLoads")?;
        let x2 = outs.remove(0).into_f64_array("GetElementPressureLoads")?;
        let y2 = outs.remove(0).into_f64_array("GetElementPressureLoads")?;

        let mut loads = Vec::with_capacity(count);
        for i in 0..dirs
            .len()
            .min(p.len())
            .min(x1.len())
            .min(y1.len())
            .min(x2.len())
            .min(y2.len())
        {
            loads.push(ElementPressureSpec {
                direction: MemberLoadDirection::try_from_code(dirs[i], "GetElementPressureLoads")?,
                pressure: p[i],
                x1: x1[i],
                y1: y1[i],
                x2: x2[i],
                y2: y2[i],
            });
        }
        Ok(loads)
    }

    /// Returns the number of concentrated loads applied to `plate` in the active load case.
    #[doc(alias = "GetElementConcLoadCount")]
    pub fn element_conc_load_count(&self, plate: impl Into<PlateId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetElementConcLoadCount",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Returns all concentrated loads applied to `plate` in the active load case.
    ///
    /// Unlike `openstaadpy` (which erroneously passed the load count instead of `plate`),
    /// this passes `plate` as the first COM argument.
    #[doc(alias = "GetElementConcLoads")]
    pub fn element_conc_loads(&self, plate: impl Into<PlateId>) -> Result<Vec<ElementConcLoad>> {
        let plate_id = plate.into();
        let count = self.element_conc_load_count(plate_id)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetElementConcLoads",
            &[
                InvokeArg::In(ComValue::I32(plate_id.get())),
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
        let (_, mut outs) = res.into_out_values("GetElementConcLoads", 4)?;
        let dirs = outs.remove(0).into_i32_array("GetElementConcLoads")?;
        let p = outs.remove(0).into_f64_array("GetElementConcLoads")?;
        let x = outs.remove(0).into_f64_array("GetElementConcLoads")?;
        let y = outs.remove(0).into_f64_array("GetElementConcLoads")?;

        let mut loads = Vec::with_capacity(count);
        for i in 0..dirs.len().min(p.len()).min(x.len()).min(y.len()) {
            loads.push(ElementConcLoad {
                direction: MemberLoadDirection::try_from_zero_based_code(
                    dirs[i],
                    "GetElementConcLoads",
                )?,
                pressure: p[i],
                x: x[i],
                y: y[i],
            });
        }
        Ok(loads)
    }

    /// Adds a floor load over `bounds` in the active load case (Global X with Y-range).
    #[doc(alias = "AddMemberFloorLoad")]
    pub fn add_member_floor_load(&self, pressure: f64, bounds: AxisBounds3) -> Result<()> {
        let res = self.inner.invoke(
            "AddMemberFloorLoad",
            &[
                InvokeArg::In(ComValue::F64(pressure)),
                InvokeArg::In(ComValue::F64(bounds.y_min)),
                InvokeArg::In(ComValue::F64(bounds.y_max)),
                InvokeArg::In(ComValue::F64(bounds.z_min)),
                InvokeArg::In(ComValue::F64(bounds.z_max)),
                InvokeArg::In(ComValue::F64(bounds.x_min)),
                InvokeArg::In(ComValue::F64(bounds.x_max)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a directional or group-based floor load according to `spec` in the active load case.
    #[doc(alias = "AddMemberFloorLoadEx")]
    pub fn add_member_floor_load_ex(&self, spec: &FloorLoadSpec) -> Result<()> {
        let res = self
            .inner
            .invoke("AddMemberFloorLoadEx", &Self::floor_load_spec_args(spec))?;
        check_truthy_status(&res.return_value)
    }

    /// Returns the number of beams in the floor region bounded by `bounds` along `direction`.
    #[doc(alias = "GetBeamCountAtFloor")]
    pub fn beam_count_at_floor(&self, bounds: AxisBounds3, direction: GlobalAxis) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetBeamCountAtFloor",
            &[
                InvokeArg::In(ComValue::F64(bounds.x_min)),
                InvokeArg::In(ComValue::F64(bounds.x_max)),
                InvokeArg::In(ComValue::F64(bounds.y_min)),
                InvokeArg::In(ComValue::F64(bounds.y_max)),
                InvokeArg::In(ComValue::F64(bounds.z_min)),
                InvokeArg::In(ComValue::F64(bounds.z_max)),
                InvokeArg::In(ComValue::I32(direction.as_code())),
            ],
        )
    }

    /// Returns tributary influence areas for beams in the floor region bounded by `bounds` along `direction`.
    #[doc(alias = "GetInfluenceArea")]
    pub fn influence_area(
        &self,
        bounds: AxisBounds3,
        direction: GlobalAxis,
    ) -> Result<Vec<BeamInfluenceArea>> {
        let count = self.beam_count_at_floor(bounds, direction)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetInfluenceArea",
            &[
                InvokeArg::In(ComValue::F64(bounds.x_min)),
                InvokeArg::In(ComValue::F64(bounds.x_max)),
                InvokeArg::In(ComValue::F64(bounds.y_min)),
                InvokeArg::In(ComValue::F64(bounds.y_max)),
                InvokeArg::In(ComValue::F64(bounds.z_min)),
                InvokeArg::In(ComValue::F64(bounds.z_max)),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetInfluenceArea", 2)?;
        let ids = outs.remove(0).into_i32_array("GetInfluenceArea")?;
        let areas = outs.remove(0).into_f64_array("GetInfluenceArea")?;
        Ok(ids
            .into_iter()
            .zip(areas)
            .map(|(id, area)| BeamInfluenceArea {
                beam: BeamId(id),
                area,
            })
            .collect())
    }

    /// Defines an enclosed floor zone named `zone_name` from `boundary_nodes` (minimum 3 nodes).
    #[doc(alias = "DefineEnclosedZone")]
    pub fn define_enclosed_zone(&self, zone_name: &str, boundary_nodes: &[NodeId]) -> Result<()> {
        self.invoke_zone_i32_list(
            "DefineEnclosedZone",
            zone_name,
            &Self::raw_node_ids(boundary_nodes),
        )
    }

    /// Adds an opening bounded by `opening_nodes` (minimum 3 nodes) to enclosed zone `zone_name`.
    #[doc(alias = "AddOpeningInEnclosedZone")]
    pub fn add_opening_in_enclosed_zone(
        &self,
        zone_name: &str,
        opening_nodes: &[NodeId],
    ) -> Result<()> {
        self.invoke_zone_i32_list(
            "AddOpeningInEnclosedZone",
            zone_name,
            &Self::raw_node_ids(opening_nodes),
        )
    }

    /// Marks `beams` to be ignored during panel formation in enclosed zone `zone_name`.
    #[doc(alias = "IgnoreMembersForPanelFormationInEnclosedZone")]
    pub fn ignore_members_for_panel_formation_in_enclosed_zone(
        &self,
        zone_name: &str,
        beams: &[BeamId],
    ) -> Result<()> {
        self.invoke_zone_i32_list(
            "IgnoreMembersForPanelFormationInEnclosedZone",
            zone_name,
            &Self::raw_beam_ids(beams),
        )
    }

    /// Marks `beams` to be ignored during load transfer in enclosed zone `zone_name`.
    #[doc(alias = "IgnoreMembersForLoadTransferInEnclosedZone")]
    pub fn ignore_members_for_load_transfer_in_enclosed_zone(
        &self,
        zone_name: &str,
        beams: &[BeamId],
    ) -> Result<()> {
        self.invoke_zone_i32_list(
            "IgnoreMembersForLoadTransferInEnclosedZone",
            zone_name,
            &Self::raw_beam_ids(beams),
        )
    }

    /// Applies a load of `value` along `direction` (`LocalZ` or `GlobalX..=GlobalZ`)
    /// to enclosed zone `zone_name` in the active load case.
    #[doc(alias = "AddEnclosedZoneLoad")]
    pub fn add_enclosed_zone_load(
        &self,
        zone_name: &str,
        direction: MemberLoadDirection,
        value: f64,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AddEnclosedZoneLoad",
            &[
                InvokeArg::In(ComValue::String(zone_name.to_string())),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(value)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the number of enclosed zones defined in the model.
    #[doc(alias = "GetEnclosedZoneCount")]
    pub fn enclosed_zone_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetEnclosedZoneCount")
    }

    /// Returns the names of all enclosed zones defined in the model.
    #[doc(alias = "GetEnclosedZoneNames")]
    pub fn enclosed_zone_names(&self) -> Result<Vec<String>> {
        let count = self.enclosed_zone_count()?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self
            .inner
            .invoke("GetEnclosedZoneNames", &[InvokeArg::OutVariant])?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetEnclosedZoneNames", 1)?;
        outs.remove(0).into_string_array("GetEnclosedZoneNames")
    }

    /// Returns the number of boundary nodes in enclosed zone `zone_name`.
    #[doc(alias = "GetEnclosedZoneBoundaryNodesCount")]
    pub fn enclosed_zone_boundary_node_count(&self, zone_name: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetEnclosedZoneBoundaryNodesCount",
            &[InvokeArg::In(ComValue::String(zone_name.to_string()))],
        )
    }

    /// Returns the boundary node IDs of enclosed zone `zone_name`.
    #[doc(alias = "GetEnclosedZoneBoundaryNodeList")]
    pub fn enclosed_zone_boundary_nodes(&self, zone_name: &str) -> Result<Vec<NodeId>> {
        let count = self.enclosed_zone_boundary_node_count(zone_name)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        self.query_zone_i32_variant("GetEnclosedZoneBoundaryNodeList", zone_name)
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Returns the number of openings in enclosed zone `zone_name`.
    #[doc(alias = "GetEnclosedZoneOpeningCount")]
    pub fn enclosed_zone_opening_count(&self, zone_name: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetEnclosedZoneOpeningCount",
            &[InvokeArg::In(ComValue::String(zone_name.to_string()))],
        )
    }

    /// Returns the node IDs forming the opening at 0-based `opening_index` in `zone_name`.
    #[doc(alias = "GetEnclosedZoneOpeningNodeList")]
    pub fn enclosed_zone_opening_nodes(
        &self,
        zone_name: &str,
        opening_index: usize,
    ) -> Result<Vec<NodeId>> {
        let idx = checked_i32_len(opening_index, "opening_index")?;
        let res = self.inner.invoke(
            "GetEnclosedZoneOpeningNodeList",
            &[
                InvokeArg::In(ComValue::String(zone_name.to_string())),
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutVariant,
            ],
        )?;
        let status =
            Error::check_status(res.return_value.as_i32("GetEnclosedZoneOpeningNodeList")?)?;
        if status == 0 {
            return Ok(Vec::new());
        }
        let (_, mut outs) = res.into_out_values("GetEnclosedZoneOpeningNodeList", 1)?;
        outs.remove(0)
            .into_i32_array("GetEnclosedZoneOpeningNodeList")
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Returns the number of beams ignored for panel formation in enclosed zone `zone_name`.
    #[doc(alias = "GetCountOfMembersIgnoredForPanelFormationInEnclosedZone")]
    pub fn enclosed_zone_ignored_panel_member_count(&self, zone_name: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetCountOfMembersIgnoredForPanelFormationInEnclosedZone",
            &[InvokeArg::In(ComValue::String(zone_name.to_string()))],
        )
    }

    /// Returns the beam IDs ignored for panel formation in enclosed zone `zone_name`.
    #[doc(alias = "GetMembersIgnoredForPanelFormationInEnclosedZone")]
    pub fn enclosed_zone_ignored_panel_members(&self, zone_name: &str) -> Result<Vec<BeamId>> {
        let count = self.enclosed_zone_ignored_panel_member_count(zone_name)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        self.query_zone_i32_variant(
            "GetMembersIgnoredForPanelFormationInEnclosedZone",
            zone_name,
        )
        .map(|ids| ids.into_iter().map(BeamId).collect())
    }

    /// Returns the number of beams ignored for load transfer in enclosed zone `zone_name`.
    #[doc(alias = "GetCountOfMembersIgnoredForLoadTransferInEnclosedZone")]
    pub fn enclosed_zone_ignored_load_member_count(&self, zone_name: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetCountOfMembersIgnoredForLoadTransferInEnclosedZone",
            &[InvokeArg::In(ComValue::String(zone_name.to_string()))],
        )
    }

    /// Returns the beam IDs ignored for load transfer in enclosed zone `zone_name`.
    #[doc(alias = "GetMembersIgnoredForLoadTransferInEnclosedZone")]
    pub fn enclosed_zone_ignored_load_members(&self, zone_name: &str) -> Result<Vec<BeamId>> {
        let count = self.enclosed_zone_ignored_load_member_count(zone_name)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        self.query_zone_i32_variant("GetMembersIgnoredForLoadTransferInEnclosedZone", zone_name)
            .map(|ids| ids.into_iter().map(BeamId).collect())
    }

    /// Deletes enclosed zone `zone_name` from the model.
    #[doc(alias = "DeleteEnclosedZone")]
    pub fn delete_enclosed_zone(&self, zone_name: &str) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteEnclosedZone",
            &[InvokeArg::In(ComValue::String(zone_name.to_string()))],
        )?;
        check_optional_status(&res.return_value)
    }

    pub(super) fn floor_load_spec_args(spec: &FloorLoadSpec) -> [InvokeArg; 10] {
        let target_arg = match &spec.target {
            FloorLoadTarget::TwoWay => ComValue::I32(0),
            FloorLoadTarget::OneWay => ComValue::String("0".to_string()),
            FloorLoadTarget::Group(name) => ComValue::String(name.clone()),
        };
        [
            InvokeArg::In(ComValue::I32(spec.range_type.as_code())),
            InvokeArg::In(ComValue::I32(spec.direction.as_code())),
            InvokeArg::In(ComValue::F64(spec.pressure)),
            InvokeArg::In(target_arg),
            InvokeArg::In(ComValue::F64(spec.bounds.y_min)),
            InvokeArg::In(ComValue::F64(spec.bounds.y_max)),
            InvokeArg::In(ComValue::F64(spec.bounds.z_min)),
            InvokeArg::In(ComValue::F64(spec.bounds.z_max)),
            InvokeArg::In(ComValue::F64(spec.bounds.x_min)),
            InvokeArg::In(ComValue::F64(spec.bounds.x_max)),
        ]
    }

    fn invoke_zone_i32_list(
        &self,
        method: &'static str,
        zone_name: &str,
        ids: &[i32],
    ) -> Result<()> {
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::String(zone_name.to_string())),
                InvokeArg::In(ComValue::I32Array(ids.to_vec())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    fn query_zone_i32_variant(&self, method: &'static str, zone_name: &str) -> Result<Vec<i32>> {
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::String(zone_name.to_string())),
                InvokeArg::OutVariant,
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(method, 1)?;
        outs.remove(0).into_i32_array(method)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::{ComObject, InvokeResult};
    use crate::types::{ElementTrapezoidalVaryDirection, FloorLoadDirection, FloorLoadRangeType};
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
    fn adds_and_queries_element_loads_with_plate_id_fix() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        for method in [
            "AddElementPressure",
            "AddElementHydrostaticPressure",
            "AddElementTrapPressureEx",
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
            "GetElementPressureLoadCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetElementPressureLoads", |args| {
            // Verify plate ID (77), NOT load count (1), is passed as arg 0.
            assert!(matches!(args[0], InvokeArg::In(ComValue::I32(77))));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![3]),
                    ComValue::F64Array(vec![-5.0]),
                    ComValue::F64Array(vec![0.0]),
                    ComValue::F64Array(vec![0.0]),
                    ComValue::F64Array(vec![0.0]),
                    ComValue::F64Array(vec![0.0]),
                ],
            })
        })?;
        load_mock.push_response(
            "GetElementConcLoadCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetElementConcLoads", |args| {
            assert!(matches!(args[0], InvokeArg::In(ComValue::I32(77))));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![2]),
                    ComValue::F64Array(vec![-10.0]),
                    ComValue::F64Array(vec![0.25]),
                    ComValue::F64Array(vec![0.5]),
                ],
            })
        })?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.add_element_pressure(
            &[PlateId(77)],
            &ElementPressureSpec {
                direction: MemberLoadDirection::LocalZ,
                pressure: -5.0,
                x1: 0.0,
                y1: 0.0,
                x2: 0.0,
                y2: 0.0,
            },
        )?;
        load.add_element_hydrostatic_pressure(
            &[PlateId(77)],
            MemberLoadDirection::LocalZ,
            GlobalAxis::Y,
            0.0,
            10.0,
        )?;
        load.add_element_trapezoidal_pressure(
            &[PlateId(77)],
            &ElementTrapezoidalPressureSpec {
                load_direction: MemberLoadDirection::LocalZ,
                vary_direction: ElementTrapezoidalVaryDirection::X,
                start_pressure: 1.0,
                end_pressure: 5.0,
                pressure3: 0.0,
                pressure4: 0.0,
            },
        )?;
        assert_eq!(load.element_pressure_loads(77)?.len(), 1);
        assert_eq!(load.element_conc_loads(77)?.len(), 1);
        Ok(())
    }

    #[test]
    fn manages_floor_loads_and_influence_area() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "AddMemberFloorLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "AddMemberFloorLoadEx",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetBeamCountAtFloor",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetInfluenceArea",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![10, 11]),
                    ComValue::F64Array(vec![12.5, 14.0]),
                ],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;
        let bounds = AxisBounds3 {
            x_min: 0.0,
            x_max: 10.0,
            y_min: 3.0,
            y_max: 3.0,
            z_min: 0.0,
            z_max: 10.0,
        };

        load.add_member_floor_load(-5.0, bounds)?;
        load.add_member_floor_load_ex(&FloorLoadSpec {
            range_type: FloorLoadRangeType::YRange,
            direction: FloorLoadDirection::GlobalY,
            pressure: -5.0,
            target: FloorLoadTarget::OneWay,
            bounds,
        })?;
        assert_eq!(
            load.influence_area(bounds, GlobalAxis::Y)?,
            vec![
                BeamInfluenceArea {
                    beam: BeamId(10),
                    area: 12.5
                },
                BeamInfluenceArea {
                    beam: BeamId(11),
                    area: 14.0
                },
            ]
        );
        Ok(())
    }

    #[test]
    fn manages_enclosed_zones() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "DefineEnclosedZone",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetEnclosedZoneCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetEnclosedZoneNames",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::StringArray(vec!["ZONE1".to_string()])],
            }),
        )?;
        load_mock.push_response(
            "GetEnclosedZoneOpeningNodeList",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![5, 6, 7])],
            }),
        )?;
        load_mock.push_response(
            "DeleteEnclosedZone",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.define_enclosed_zone("ZONE1", &[NodeId(1), NodeId(2), NodeId(3), NodeId(4)])?;
        assert_eq!(load.enclosed_zone_names()?, vec!["ZONE1".to_string()]);
        assert_eq!(
            load.enclosed_zone_opening_nodes("ZONE1", 0)?,
            vec![NodeId(5), NodeId(6), NodeId(7)]
        );
        load.delete_enclosed_zone("ZONE1")?;
        Ok(())
    }
}

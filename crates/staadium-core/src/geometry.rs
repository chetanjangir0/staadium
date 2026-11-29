//! `OpenSTAAD` `Geometry` automation wrapper.

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, query_count, query_presized_i32_list,
};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, BeamIncidence, BrokenBeams, CircularSurfaceRegion, Cis2MemberIncidence,
    Cis2NodeIncidence, Cis2PlateIncidence, Cis2SolidIncidence, EntityKind, GroupType,
    GroupUpdateAction, HiddenEntityFilter, IntersectMethod, MeshingMethod, NodeId,
    ParametricSurfaceId, ParametricSurfaceInfo, ParametricSurfaceInfoEx, ParametricSurfaceMeshData,
    ParametricSurfaceMeshInfo, ParametricSurfaceSpec, ParametricSurfaceType, PhysicalMemberId,
    PlateId, PlateIncidence, Point3, PropertyId, SolidId, SolidIncidence, SurfaceDensityLine,
    TranslationalRepeatOptions,
};

/// Wrapper around `OpenSTAAD`'s `Geometry` COM sub-object (`staad.Geometry`).
#[derive(Debug, Clone)]
pub struct Geometry {
    inner: Rc<dyn ComObject>,
}

impl Geometry {
    /// Creates a [`Geometry`] wrapper from an acquired `Geometry` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Returns the total number of nodes in the active STAAD model.
    #[doc(alias = "GetNodeCount")]
    pub fn node_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNodeCount")
    }

    /// Returns all node identifiers in the active STAAD model.
    #[doc(alias = "GetNodeList")]
    pub fn node_ids(&self) -> Result<Vec<NodeId>> {
        query_presized_i32_list(&*self.inner, "GetNodeCount", "GetNodeList")
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Returns the global `(x, y, z)` coordinates of `node` in base length units.
    #[doc(alias = "GetNodeCoordinates")]
    pub fn node_coordinates(&self, node: impl Into<NodeId>) -> Result<Point3> {
        self.query_node_point("GetNodeCoordinates", node.into())
    }

    /// Returns the total number of beams/members in the active STAAD model.
    #[doc(alias = "GetMemberCount")]
    pub fn beam_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetMemberCount")
    }

    /// Returns all beam/member identifiers in the active STAAD model.
    #[doc(alias = "GetBeamList")]
    pub fn beam_ids(&self) -> Result<Vec<BeamId>> {
        query_presized_i32_list(&*self.inner, "GetMemberCount", "GetBeamList")
            .map(|ids| ids.into_iter().map(BeamId).collect())
    }

    /// Returns the start and end node connectivity for `beam`.
    #[doc(alias = "GetMemberIncidence")]
    pub fn beam_nodes(&self, beam: impl Into<BeamId>) -> Result<BeamIncidence> {
        let beam_id = beam.into();
        let res = self.inner.invoke(
            "GetMemberIncidence",
            &[
                InvokeArg::In(ComValue::I32(beam_id.get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetMemberIncidence", 2)?;
        Ok(BeamIncidence {
            start: NodeId(outs[0].as_i32("GetMemberIncidence")?),
            end: NodeId(outs[1].as_i32("GetMemberIncidence")?),
        })
    }

    /// Returns the total number of plate finite elements in the active STAAD model.
    #[doc(alias = "GetPlateCount")]
    pub fn plate_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetPlateCount")
    }

    /// Returns all plate identifiers in the active STAAD model.
    #[doc(alias = "GetPlateList")]
    pub fn plate_ids(&self) -> Result<Vec<PlateId>> {
        query_presized_i32_list(&*self.inner, "GetPlateCount", "GetPlateList")
            .map(|ids| ids.into_iter().map(PlateId).collect())
    }

    /// Returns the corner node connectivity (`a`, `b`, `c`, optional `d`) for `plate`.
    #[doc(alias = "GetPlateIncidence")]
    pub fn plate_nodes(&self, plate: impl Into<PlateId>) -> Result<PlateIncidence> {
        let res = self.inner.invoke(
            "GetPlateIncidence",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetPlateIncidence", 4)?;
        let raw_d = outs[3].as_i32("GetPlateIncidence")?;
        Ok(PlateIncidence {
            a: NodeId(outs[0].as_i32("GetPlateIncidence")?),
            b: NodeId(outs[1].as_i32("GetPlateIncidence")?),
            c: NodeId(outs[2].as_i32("GetPlateIncidence")?),
            d: (raw_d > 0).then_some(NodeId(raw_d)),
        })
    }

    /// Returns the number of currently selected nodes in the `STAAD.Pro` UI.
    #[doc(alias = "GetNoOfSelectedNodes")]
    pub fn selected_node_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfSelectedNodes")
    }

    /// Returns the currently selected node identifiers.
    #[doc(alias = "GetSelectedNodes")]
    pub fn selected_nodes(&self) -> Result<Vec<NodeId>> {
        query_presized_i32_list(&*self.inner, "GetNoOfSelectedNodes", "GetSelectedNodes")
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Returns the number of currently selected beams in the `STAAD.Pro` UI.
    #[doc(alias = "GetNoOfSelectedBeams")]
    pub fn selected_beam_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfSelectedBeams")
    }

    /// Returns the currently selected beam identifiers.
    #[doc(alias = "GetSelectedBeams")]
    pub fn selected_beams(&self) -> Result<Vec<BeamId>> {
        query_presized_i32_list(&*self.inner, "GetNoOfSelectedBeams", "GetSelectedBeams")
            .map(|ids| ids.into_iter().map(BeamId).collect())
    }

    /// Selects a single node in the active model.
    #[doc(alias = "SelectNode")]
    pub fn select_node(&self, node: impl Into<NodeId>) -> Result<bool> {
        let res = self.inner.invoke(
            "SelectNode",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )?;
        res.return_value.as_bool("SelectNode")
    }

    /// Selects multiple nodes in the active model via `[in] SAFEARRAY`.
    #[doc(alias = "SelectMultipleNodes")]
    pub fn select_multiple_nodes(&self, nodes: &[NodeId]) -> Result<bool> {
        let raw_ids: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "SelectMultipleNodes",
            &[InvokeArg::In(ComValue::I32Array(raw_ids))],
        )?;
        res.return_value.as_bool("SelectMultipleNodes")
    }

    /// Selects a single beam in the active model.
    #[doc(alias = "SelectBeam")]
    pub fn select_beam(&self, beam: impl Into<BeamId>) -> Result<bool> {
        let res = self.inner.invoke(
            "SelectBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        res.return_value.as_bool("SelectBeam")
    }

    /// Selects multiple beams in the active model via `[in] SAFEARRAY`.
    #[doc(alias = "SelectMultipleBeams")]
    pub fn select_multiple_beams(&self, beams: &[BeamId]) -> Result<()> {
        let raw_ids: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "SelectMultipleBeams",
            &[InvokeArg::In(ComValue::I32Array(raw_ids))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Creates a node with an explicit `node` ID at `point`.
    #[doc(alias = "CreateNode")]
    pub fn create_node(&self, node: impl Into<NodeId>, point: Point3) -> Result<()> {
        let res = self.inner.invoke(
            "CreateNode",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::F64(point.x)),
                InvokeArg::In(ComValue::F64(point.y)),
                InvokeArg::In(ComValue::F64(point.z)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a node at `point` and returns the STAAD-assigned [`NodeId`].
    #[doc(alias = "AddNode")]
    pub fn add_node(&self, point: Point3) -> Result<NodeId> {
        let res = self.inner.invoke(
            "AddNode",
            &[
                InvokeArg::In(ComValue::F64(point.x)),
                InvokeArg::In(ComValue::F64(point.y)),
                InvokeArg::In(ComValue::F64(point.z)),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("AddNode")?)?;
        Ok(NodeId(id))
    }

    /// Deletes `node` from the active model.
    #[doc(alias = "DeleteNode")]
    pub fn delete_node(&self, node: impl Into<NodeId>) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteNode",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Creates a beam with an explicit `beam` ID connecting `start` to `end`.
    #[doc(alias = "CreateBeam")]
    pub fn create_beam(
        &self,
        beam: impl Into<BeamId>,
        start: impl Into<NodeId>,
        end: impl Into<NodeId>,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "CreateBeam",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(start.into().get())),
                InvokeArg::In(ComValue::I32(end.into().get())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a beam between `start` and `end`, returning the STAAD-assigned [`BeamId`].
    #[doc(alias = "AddBeam")]
    pub fn add_beam(&self, start: impl Into<NodeId>, end: impl Into<NodeId>) -> Result<BeamId> {
        let res = self.inner.invoke(
            "AddBeam",
            &[
                InvokeArg::In(ComValue::I32(start.into().get())),
                InvokeArg::In(ComValue::I32(end.into().get())),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("AddBeam")?)?;
        Ok(BeamId(id))
    }

    /// Deletes `beam` from the active model.
    #[doc(alias = "DeleteBeam")]
    pub fn delete_beam(&self, beam: impl Into<BeamId>) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the highest node ID in the model, or `None` if no nodes exist.
    #[doc(alias = "GetLastNodeNo")]
    pub fn last_node_no(&self) -> Result<Option<NodeId>> {
        let res = self.inner.invoke("GetLastNodeNo", &[])?;
        let id = Error::check_status(res.return_value.as_i32("GetLastNodeNo")?)?;
        Ok((id > 0).then_some(NodeId(id)))
    }

    /// Returns the highest beam ID in the model, or `None` if no beams exist.
    #[doc(alias = "GetLastBeamNo")]
    pub fn last_beam_no(&self) -> Result<Option<BeamId>> {
        let res = self.inner.invoke("GetLastBeamNo", &[])?;
        let id = Error::check_status(res.return_value.as_i32("GetLastBeamNo")?)?;
        Ok((id > 0).then_some(BeamId(id)))
    }

    /// Returns the length of `beam` in base length units.
    #[doc(alias = "GetBeamLength")]
    pub fn beam_length(&self, beam: impl Into<BeamId>) -> Result<f64> {
        let res = self.inner.invoke(
            "GetBeamLength",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        let len = res.return_value.as_f64("GetBeamLength")?;
        if len < 0.0 {
            return Err(Error::from_openstaad_code(-3001));
        }
        Ok(len)
    }

    /// Returns the Euclidean distance between nodes `a` and `b`.
    #[doc(alias = "GetNodeDistance")]
    pub fn node_distance(&self, a: impl Into<NodeId>, b: impl Into<NodeId>) -> Result<f64> {
        let res = self.inner.invoke(
            "GetNodeDistance",
            &[
                InvokeArg::In(ComValue::I32(a.into().get())),
                InvokeArg::In(ComValue::I32(b.into().get())),
            ],
        )?;
        let dist = res.return_value.as_f64("GetNodeDistance")?;
        if dist < 0.0 {
            return Err(Error::from_openstaad_code(-2001));
        }
        Ok(dist)
    }

    /// Looks up the node ID at exact coordinates `point`, returning `None` if `0`.
    #[doc(alias = "GetNodeNumber")]
    pub fn node_number(&self, point: Point3) -> Result<Option<NodeId>> {
        let res = self.inner.invoke(
            "GetNodeNumber",
            &[
                InvokeArg::In(ComValue::F64(point.x)),
                InvokeArg::In(ComValue::F64(point.y)),
                InvokeArg::In(ComValue::F64(point.z)),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("GetNodeNumber")?)?;
        Ok((id > 0).then_some(NodeId(id)))
    }

    /// Returns the number of beams connected to `node`.
    #[doc(alias = "GetNoOfBeamsConnectedAtNode")]
    pub fn connected_beam_count(&self, node: impl Into<NodeId>) -> Result<usize> {
        let res = self.inner.invoke(
            "GetNoOfBeamsConnectedAtNode",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )?;
        let count = Error::check_status(res.return_value.as_i32("GetNoOfBeamsConnectedAtNode")?)?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "GetNoOfBeamsConnectedAtNode",
            expected: "non-negative count",
            actual: count.to_string(),
        })
    }

    /// Returns the beam IDs connected at `node`.
    #[doc(alias = "GetBeamsConnectedAtNode")]
    pub fn connected_beams(&self, node: impl Into<NodeId>) -> Result<Vec<BeamId>> {
        let node_id = node.into();
        let count = self.connected_beam_count(node_id)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetBeamsConnectedAtNode",
            &[
                InvokeArg::In(ComValue::I32(node_id.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetBeamsConnectedAtNode", 1)?;
        let raw_ids = outs.remove(0).into_i32_array("GetBeamsConnectedAtNode")?;
        Ok(raw_ids.into_iter().map(BeamId).collect())
    }

    /// Returns the number of defined groups for `group_type`.
    #[doc(alias = "GetGroupCount")]
    pub fn group_count(&self, group_type: GroupType) -> Result<usize> {
        let res = self.inner.invoke(
            "GetGroupCount",
            &[InvokeArg::In(ComValue::I32(group_type.as_code()))],
        )?;
        let count = Error::check_status(res.return_value.as_i32("GetGroupCount")?)?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "GetGroupCount",
            expected: "non-negative count",
            actual: count.to_string(),
        })
    }

    /// Returns the names of all groups for `group_type`.
    #[doc(alias = "GetGroupNames")]
    pub fn group_names(&self, group_type: GroupType) -> Result<Vec<String>> {
        let count = self.group_count(group_type)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetGroupNames",
            &[
                InvokeArg::In(ComValue::I32(group_type.as_code())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::String,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetGroupNames", 1)?;
        outs.remove(0).into_string_array("GetGroupNames")
    }

    /// Returns the number of entities belonging to `group_name`.
    #[doc(alias = "GetGroupEntityCount")]
    pub fn group_entity_count(&self, group_name: &str) -> Result<usize> {
        let res = self.inner.invoke(
            "GetGroupEntityCount",
            &[InvokeArg::In(ComValue::String(group_name.to_string()))],
        )?;
        let count = Error::check_status(res.return_value.as_i32("GetGroupEntityCount")?)?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "GetGroupEntityCount",
            expected: "non-negative count",
            actual: count.to_string(),
        })
    }

    /// Returns the entity IDs belonging to `group_name`.
    #[doc(alias = "GetGroupEntities")]
    pub fn group_entities(&self, group_name: &str) -> Result<Vec<i32>> {
        let count = self.group_entity_count(group_name)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetGroupEntities",
            &[
                InvokeArg::In(ComValue::String(group_name.to_string())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetGroupEntities", 1)?;
        outs.remove(0).into_i32_array("GetGroupEntities")
    }

    /// Returns the total number of solid finite elements in the active STAAD model.
    #[doc(alias = "GetSolidCount")]
    pub fn solid_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetSolidCount")
    }

    /// Returns all solid identifiers in the active STAAD model.
    #[doc(alias = "GetSolidList")]
    pub fn solid_ids(&self) -> Result<Vec<SolidId>> {
        query_presized_i32_list(&*self.inner, "GetSolidCount", "GetSolidList")
            .map(|ids| ids.into_iter().map(SolidId).collect())
    }

    /// Returns the 4- to 8-node connectivity (`a`..`d` plus optional `e`..`h`) for `solid`.
    #[doc(alias = "GetSolidIncidence")]
    pub fn solid_nodes(&self, solid: impl Into<SolidId>) -> Result<SolidIncidence> {
        let res = self.inner.invoke(
            "GetSolidIncidence",
            &[
                InvokeArg::In(ComValue::I32(solid.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetSolidIncidence", 8)?;
        parse_solid_incidence(&outs, "GetSolidIncidence")
    }

    /// Creates a plate with an explicit `plate` ID using corner `incidence`.
    #[doc(alias = "CreatePlate")]
    pub fn create_plate(&self, plate: impl Into<PlateId>, incidence: PlateIncidence) -> Result<()> {
        let res = self.inner.invoke(
            "CreatePlate",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(incidence.a.get())),
                InvokeArg::In(ComValue::I32(incidence.b.get())),
                InvokeArg::In(ComValue::I32(incidence.c.get())),
                InvokeArg::In(ComValue::I32(incidence.d.map_or(0, NodeId::get))),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a plate using corner `incidence` and returns the STAAD-assigned [`PlateId`].
    #[doc(alias = "AddPlate")]
    pub fn add_plate(&self, incidence: PlateIncidence) -> Result<PlateId> {
        let res = self.inner.invoke(
            "AddPlate",
            &[
                InvokeArg::In(ComValue::I32(incidence.a.get())),
                InvokeArg::In(ComValue::I32(incidence.b.get())),
                InvokeArg::In(ComValue::I32(incidence.c.get())),
                InvokeArg::In(ComValue::I32(incidence.d.map_or(0, NodeId::get))),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("AddPlate")?)?;
        Ok(PlateId(id))
    }

    /// Deletes `plate` from the active model.
    #[doc(alias = "DeletePlate")]
    pub fn delete_plate(&self, plate: impl Into<PlateId>) -> Result<()> {
        self.invoke_i32_void("DeletePlate", plate.into().get())
    }

    /// Returns the highest plate ID in the model, or `None` if no plates exist.
    #[doc(alias = "GetLastPlateNo")]
    pub fn last_plate_no(&self) -> Result<Option<PlateId>> {
        self.last_entity_no("GetLastPlateNo")
            .map(|id| id.map(PlateId))
    }

    /// Selects a single plate in the active model.
    #[doc(alias = "SelectPlate")]
    pub fn select_plate(&self, plate: impl Into<PlateId>) -> Result<bool> {
        self.invoke_i32_bool("SelectPlate", plate.into().get())
    }

    /// Clears the current plate selection in the `STAAD.Pro` UI.
    #[doc(alias = "ClearPlateSelection")]
    pub fn clear_plate_selection(&self) -> Result<()> {
        self.clear_selection("ClearPlateSelection")
    }

    /// Returns the number of currently selected plates in the `STAAD.Pro` UI.
    #[doc(alias = "GetNoOfSelectedPlates")]
    pub fn selected_plate_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfSelectedPlates")
    }

    /// Returns the currently selected plate identifiers, optionally sorted ascending.
    #[doc(alias = "GetSelectedPlates")]
    pub fn selected_plates(&self, sorted: bool) -> Result<Vec<PlateId>> {
        self.query_selected_sorted_ids("GetNoOfSelectedPlates", "GetSelectedPlates", sorted)
            .map(|ids| ids.into_iter().map(PlateId).collect())
    }

    /// Selects multiple plates in the active model via `[in] SAFEARRAY`.
    #[doc(alias = "SelectMultiplePlates")]
    pub fn select_multiple_plates(&self, plates: &[PlateId]) -> Result<bool> {
        let raw_ids: Vec<i32> = plates.iter().map(|p| p.get()).collect();
        self.invoke_i32_array_bool("SelectMultiplePlates", raw_ids)
    }

    /// Returns the number of corner nodes in `plate` (`3` for triangular, `4` for quad).
    #[doc(alias = "GetPlateNodeCount")]
    pub fn plate_node_count(&self, plate: impl Into<PlateId>) -> Result<usize> {
        let res = self.inner.invoke(
            "GetPlateNodeCount",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )?;
        let count = Error::check_status(res.return_value.as_i32("GetPlateNodeCount")?)?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "GetPlateNodeCount",
            expected: "non-negative node count",
            actual: count.to_string(),
        })
    }

    /// Returns the surface area of each requested plate in base length squared units.
    #[doc(alias = "GetAreaOfPlates")]
    pub fn area_of_plates(&self, plates: &[PlateId]) -> Result<Vec<f64>> {
        if plates.is_empty() {
            return Ok(Vec::new());
        }
        let raw_ids: Vec<i32> = plates.iter().map(|p| p.get()).collect();
        let res = self.inner.invoke(
            "GetAreaOfPlates",
            &[
                InvokeArg::In(ComValue::I32Array(raw_ids)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: plates.len(),
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetAreaOfPlates", 1)?;
        outs.remove(0).into_f64_array("GetAreaOfPlates")
    }

    /// Creates a solid element with an explicit `solid` ID using corner `incidence`.
    #[doc(alias = "CreateSolid")]
    pub fn create_solid(&self, solid: impl Into<SolidId>, incidence: SolidIncidence) -> Result<()> {
        let res = self.inner.invoke(
            "CreateSolid",
            &[
                InvokeArg::In(ComValue::I32(solid.into().get())),
                InvokeArg::In(ComValue::I32(incidence.a.get())),
                InvokeArg::In(ComValue::I32(incidence.b.get())),
                InvokeArg::In(ComValue::I32(incidence.c.get())),
                InvokeArg::In(ComValue::I32(incidence.d.get())),
                InvokeArg::In(ComValue::I32(incidence.e.map_or(0, NodeId::get))),
                InvokeArg::In(ComValue::I32(incidence.f.map_or(0, NodeId::get))),
                InvokeArg::In(ComValue::I32(incidence.g.map_or(0, NodeId::get))),
                InvokeArg::In(ComValue::I32(incidence.h.map_or(0, NodeId::get))),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a solid element using corner `incidence` and returns the STAAD-assigned [`SolidId`].
    #[doc(alias = "AddSolid")]
    pub fn add_solid(&self, incidence: SolidIncidence) -> Result<SolidId> {
        let res = self.inner.invoke(
            "AddSolid",
            &[
                InvokeArg::In(ComValue::I32(incidence.a.get())),
                InvokeArg::In(ComValue::I32(incidence.b.get())),
                InvokeArg::In(ComValue::I32(incidence.c.get())),
                InvokeArg::In(ComValue::I32(incidence.d.get())),
                InvokeArg::In(ComValue::I32(incidence.e.map_or(0, NodeId::get))),
                InvokeArg::In(ComValue::I32(incidence.f.map_or(0, NodeId::get))),
                InvokeArg::In(ComValue::I32(incidence.g.map_or(0, NodeId::get))),
                InvokeArg::In(ComValue::I32(incidence.h.map_or(0, NodeId::get))),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("AddSolid")?)?;
        Ok(SolidId(id))
    }

    /// Deletes `solid` from the active model.
    #[doc(alias = "DeleteSolid")]
    pub fn delete_solid(&self, solid: impl Into<SolidId>) -> Result<()> {
        self.invoke_i32_void("DeleteSolid", solid.into().get())
    }

    /// Returns the highest solid ID in the model, or `None` if no solids exist.
    #[doc(alias = "GetLastSolidNo")]
    pub fn last_solid_no(&self) -> Result<Option<SolidId>> {
        self.last_entity_no("GetLastSolidNo")
            .map(|id| id.map(SolidId))
    }

    /// Returns the number of currently selected solids in the `STAAD.Pro` UI.
    #[doc(alias = "GetNoOfSelectedSolids")]
    pub fn selected_solid_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfSelectedSolids")
    }

    /// Returns the currently selected solid identifiers, optionally sorted ascending.
    #[doc(alias = "GetSelectedSolids")]
    pub fn selected_solids(&self, sorted: bool) -> Result<Vec<SolidId>> {
        self.query_selected_sorted_ids("GetNoOfSelectedSolids", "GetSelectedSolids", sorted)
            .map(|ids| ids.into_iter().map(SolidId).collect())
    }

    /// Selects a single solid in the active model.
    #[doc(alias = "SelectSolid")]
    pub fn select_solid(&self, solid: impl Into<SolidId>) -> Result<bool> {
        self.invoke_i32_bool("SelectSolid", solid.into().get())
    }

    /// Selects multiple solids in the active model via `[in] SAFEARRAY`.
    #[doc(alias = "SelectMultipleSolids")]
    pub fn select_multiple_solids(&self, solids: &[SolidId]) -> Result<bool> {
        let raw_ids: Vec<i32> = solids.iter().map(|s| s.get()).collect();
        self.invoke_i32_array_bool("SelectMultipleSolids", raw_ids)
    }

    /// Clears the current solid selection in the `STAAD.Pro` UI.
    #[doc(alias = "ClearSolidSelection")]
    pub fn clear_solid_selection(&self) -> Result<()> {
        self.clear_selection("ClearSolidSelection")
    }

    /// Adds multiple nodes at the specified `points` and returns their assigned [`NodeId`]s.
    #[doc(alias = "AddMultipleNodes")]
    pub fn add_multiple_nodes(&self, points: &[Point3]) -> Result<Vec<NodeId>> {
        points.iter().copied().map(|p| self.add_node(p)).collect()
    }

    /// Creates multiple nodes with explicit `(NodeId, Point3)` pairs.
    #[doc(alias = "CreateMultipleNodes")]
    pub fn create_multiple_nodes(&self, nodes: &[(NodeId, Point3)]) -> Result<()> {
        for &(id, point) in nodes {
            self.create_node(id, point)?;
        }
        Ok(())
    }

    /// Adds multiple beams for the given `incidences` and returns their assigned [`BeamId`]s.
    #[doc(alias = "AddMultipleBeams")]
    pub fn add_multiple_beams(&self, incidences: &[BeamIncidence]) -> Result<Vec<BeamId>> {
        incidences
            .iter()
            .copied()
            .map(|inc| self.add_beam(inc.start, inc.end))
            .collect()
    }

    /// Creates multiple beams with explicit `(BeamId, BeamIncidence)` pairs.
    #[doc(alias = "CreateMultipleBeams")]
    pub fn create_multiple_beams(&self, beams: &[(BeamId, BeamIncidence)]) -> Result<()> {
        for &(id, inc) in beams {
            self.create_beam(id, inc.start, inc.end)?;
        }
        Ok(())
    }

    /// Adds multiple plates for the given `incidences` and returns their assigned [`PlateId`]s.
    #[doc(alias = "AddMultiplePlates")]
    pub fn add_multiple_plates(&self, incidences: &[PlateIncidence]) -> Result<Vec<PlateId>> {
        incidences
            .iter()
            .copied()
            .map(|inc| self.add_plate(inc))
            .collect()
    }

    /// Creates multiple plates with explicit `(PlateId, PlateIncidence)` pairs.
    #[doc(alias = "CreateMultiplePlates")]
    pub fn create_multiple_plates(&self, plates: &[(PlateId, PlateIncidence)]) -> Result<()> {
        for &(id, inc) in plates {
            self.create_plate(id, inc)?;
        }
        Ok(())
    }

    /// Adds multiple solid elements for the given `incidences` and returns their assigned [`SolidId`]s.
    #[doc(alias = "AddMultipleSolids")]
    pub fn add_multiple_solids(&self, incidences: &[SolidIncidence]) -> Result<Vec<SolidId>> {
        incidences
            .iter()
            .copied()
            .map(|inc| self.add_solid(inc))
            .collect()
    }

    /// Updates the global `(x, y, z)` coordinates of existing `node`.
    #[doc(alias = "SetNodeCoordinate")]
    pub fn set_node_coordinate(&self, node: impl Into<NodeId>, point: Point3) -> Result<()> {
        let res = self.inner.invoke(
            "SetNodeCoordinate",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::In(ComValue::F64(point.x)),
                InvokeArg::In(ComValue::F64(point.y)),
                InvokeArg::In(ComValue::F64(point.z)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Clears the current node selection in the `STAAD.Pro` UI.
    #[doc(alias = "ClearNodeSelection")]
    pub fn clear_node_selection(&self) -> Result<()> {
        self.clear_selection("ClearNodeSelection")
    }

    /// Clears the current beam/member selection in the `STAAD.Pro` UI.
    #[doc(alias = "ClearMemberSelection")]
    pub fn clear_beam_selection(&self) -> Result<()> {
        self.clear_selection("ClearMemberSelection")
    }

    /// Assigns an external unique string identifier to `node`.
    #[doc(alias = "SetNodeUniqueID")]
    pub fn set_node_unique_id(&self, node: impl Into<NodeId>, unique_id: &str) -> Result<()> {
        self.set_unique_id("SetNodeUniqueID", node.into().get(), unique_id)
    }

    /// Returns the external unique string identifier of `node`.
    #[doc(alias = "GetNodeUniqueID")]
    pub fn node_unique_id(&self, node: impl Into<NodeId>) -> Result<String> {
        self.get_unique_id("GetNodeUniqueID", node.into().get())
    }

    /// Assigns an external unique string identifier to `beam`.
    #[doc(alias = "SetMemberUniqueID")]
    pub fn set_beam_unique_id(&self, beam: impl Into<BeamId>, unique_id: &str) -> Result<()> {
        self.set_unique_id("SetMemberUniqueID", beam.into().get(), unique_id)
    }

    /// Returns the external unique string identifier of `beam`.
    #[doc(alias = "GetMemberUniqueID")]
    pub fn beam_unique_id(&self, beam: impl Into<BeamId>) -> Result<String> {
        self.get_unique_id("GetMemberUniqueID", beam.into().get())
    }

    /// Assigns an external unique string identifier to `plate`.
    #[doc(alias = "SetPlateUniqueID")]
    pub fn set_plate_unique_id(&self, plate: impl Into<PlateId>, unique_id: &str) -> Result<()> {
        self.set_unique_id("SetPlateUniqueID", plate.into().get(), unique_id)
    }

    /// Returns the external unique string identifier of `plate`.
    #[doc(alias = "GetPlateUniqueID")]
    pub fn plate_unique_id(&self, plate: impl Into<PlateId>) -> Result<String> {
        self.get_unique_id("GetPlateUniqueID", plate.into().get())
    }

    /// Assigns an external unique string identifier to `solid`.
    #[doc(alias = "SetSolidUniqueID")]
    pub fn set_solid_unique_id(&self, solid: impl Into<SolidId>, unique_id: &str) -> Result<()> {
        self.set_unique_id("SetSolidUniqueID", solid.into().get(), unique_id)
    }

    /// Returns the external unique string identifier of `solid`.
    #[doc(alias = "GetSolidUniqueID")]
    pub fn solid_unique_id(&self, solid: impl Into<SolidId>) -> Result<String> {
        self.get_unique_id("GetSolidUniqueID", solid.into().get())
    }

    fn invoke_i32_void(&self, method: &'static str, id: i32) -> Result<()> {
        let res = self
            .inner
            .invoke(method, &[InvokeArg::In(ComValue::I32(id))])?;
        check_optional_status(&res.return_value)
    }

    fn invoke_i32_bool(&self, method: &'static str, id: i32) -> Result<bool> {
        let res = self
            .inner
            .invoke(method, &[InvokeArg::In(ComValue::I32(id))])?;
        res.return_value.as_bool(method)
    }

    fn invoke_i32_array_bool(&self, method: &'static str, ids: Vec<i32>) -> Result<bool> {
        let res = self
            .inner
            .invoke(method, &[InvokeArg::In(ComValue::I32Array(ids))])?;
        res.return_value.as_bool(method)
    }

    fn clear_selection(&self, method: &'static str) -> Result<()> {
        let res = self.inner.invoke(method, &[])?;
        check_optional_status(&res.return_value)
    }

    fn last_entity_no(&self, method: &'static str) -> Result<Option<i32>> {
        let res = self.inner.invoke(method, &[])?;
        let id = Error::check_status(res.return_value.as_i32(method)?)?;
        Ok((id > 0).then_some(id))
    }

    fn query_selected_sorted_ids(
        &self,
        count_method: &'static str,
        list_method: &'static str,
        sorted: bool,
    ) -> Result<Vec<i32>> {
        let count = query_count(&*self.inner, count_method)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            list_method,
            &[
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::In(ComValue::Bool(sorted)),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(list_method, 1)?;
        outs.remove(0).into_i32_array(list_method)
    }

    fn set_unique_id(&self, method: &'static str, id: i32, unique_id: &str) -> Result<()> {
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32(id)),
                InvokeArg::In(ComValue::String(unique_id.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    fn get_unique_id(&self, method: &'static str, id: i32) -> Result<String> {
        let res = self
            .inner
            .invoke(method, &[InvokeArg::In(ComValue::I32(id))])?;
        res.return_value.into_string(method)
    }

    /// Returns the global `(x, y, z)` coordinates of `node` via `GetNodeIncidence`.
    #[doc(alias = "GetNodeIncidence")]
    pub fn node_incidence(&self, node: impl Into<NodeId>) -> Result<Point3> {
        self.query_node_point("GetNodeIncidence", node.into())
    }

    /// Returns `true` if `node` is not connected to any structural element.
    #[doc(alias = "IsOrphanNode")]
    pub fn is_orphan_node(&self, node: impl Into<NodeId>) -> Result<bool> {
        self.invoke_i32_bool("IsOrphanNode", node.into().get())
    }

    /// Merges `nodes` into `target_node`, returning `true` if the merge succeeded.
    #[doc(alias = "MergeNodes")]
    pub fn merge_nodes(&self, target_node: impl Into<NodeId>, nodes: &[NodeId]) -> Result<bool> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "MergeNodes",
            &[
                InvokeArg::In(ComValue::I32(target_node.into().get())),
                InvokeArg::In(ComValue::I32Array(raw_nodes)),
            ],
        )?;
        res.return_value.as_bool("MergeNodes")
    }

    /// Splits `beam` into `parts` equal segments.
    #[doc(alias = "SplitBeamInEqlParts")]
    pub fn split_beam_in_equal_parts(&self, beam: impl Into<BeamId>, parts: usize) -> Result<()> {
        if parts == 0 {
            return Err(Error::InvalidArgument {
                parameter: "parts",
                reason: "SplitBeamInEqlParts requires at least 1 part".to_string(),
            });
        }
        let n_parts = checked_i32_len(parts, "parts")?;
        let res = self.inner.invoke(
            "SplitBeamInEqlParts",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(n_parts)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Splits `beam` by inserting interior nodes at the specified `distances` from start node A.
    #[doc(alias = "SplitBeam")]
    pub fn split_beam(&self, beam: impl Into<BeamId>, distances: &[f64]) -> Result<()> {
        if distances.is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "distances",
                reason: "SplitBeam requires at least one split distance".to_string(),
            });
        }
        let count = checked_i32_len(distances.len(), "distances")?;
        let res = self.inner.invoke(
            "SplitBeam",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(count)),
                InvokeArg::In(ComValue::F64Array(distances.to_vec())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns `true` if `beam` is classified as a horizontal beam within `tolerance_angle`.
    #[doc(alias = "IsBeam")]
    pub fn is_beam(&self, beam: impl Into<BeamId>, tolerance_angle: f64) -> Result<bool> {
        self.check_member_orientation("IsBeam", beam.into(), tolerance_angle)
    }

    /// Returns `true` if `column` is classified as a vertical column within `tolerance_angle`.
    #[doc(alias = "IsColumn")]
    pub fn is_column(&self, column: impl Into<BeamId>, tolerance_angle: f64) -> Result<bool> {
        self.check_member_orientation("IsColumn", column.into(), tolerance_angle)
    }

    /// Renumbers `old_beam` to `new_beam`, returning `true` if successful.
    #[doc(alias = "RenumberBeam")]
    pub fn renumber_beam(
        &self,
        old_beam: impl Into<BeamId>,
        new_beam: impl Into<BeamId>,
    ) -> Result<bool> {
        let res = self.inner.invoke(
            "RenumberBeam",
            &[
                InvokeArg::In(ComValue::I32(old_beam.into().get())),
                InvokeArg::In(ComValue::I32(new_beam.into().get())),
            ],
        )?;
        res.return_value.as_bool("RenumberBeam")
    }

    /// Returns the number of intersecting beams among `beams` (empty slice = all beams).
    #[doc(alias = "GetIntersectBeamsCount")]
    pub fn intersect_beams_count(&self, beams: &[BeamId], tolerance: f64) -> Result<usize> {
        if tolerance < 0.0 {
            return Err(Error::InvalidArgument {
                parameter: "tolerance",
                reason: "GetIntersectBeamsCount tolerance must be non-negative".to_string(),
            });
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "GetIntersectBeamsCount",
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::F64(tolerance)),
            ],
        )?;
        let count = Error::check_status(res.return_value.as_i32("GetIntersectBeamsCount")?)?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "GetIntersectBeamsCount",
            expected: "non-negative count",
            actual: count.to_string(),
        })
    }

    /// Highlights or intersects intersecting beams (empty `beams` checks the whole model).
    #[doc(alias = "IntersectBeams")]
    pub fn intersect_beams(
        &self,
        method: IntersectMethod,
        beams: &[BeamId],
        tolerance: f64,
    ) -> Result<Vec<BeamId>> {
        let count = self.intersect_beams_count(beams, tolerance)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "IntersectBeams",
            &[
                InvokeArg::In(ComValue::I32(method.as_code())),
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::F64(tolerance)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("IntersectBeams", 1)?;
        let ids = outs.remove(0).into_i32_array("IntersectBeams")?;
        Ok(ids.into_iter().map(BeamId).collect())
    }

    /// Merges collinear `beams` into a single beam with `new_id`, `property_id`, `beta_angle`, and `material_name`.
    #[doc(alias = "MergeBeams")]
    pub fn merge_beams(
        &self,
        beams: &[BeamId],
        new_id: impl Into<BeamId>,
        property_id: impl Into<PropertyId>,
        beta_angle: f64,
        material_name: &str,
    ) -> Result<bool> {
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "MergeBeams",
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::I32(new_id.into().get())),
                InvokeArg::In(ComValue::I32(property_id.into().get())),
                InvokeArg::In(ComValue::F64(beta_angle)),
                InvokeArg::In(ComValue::String(material_name.to_string())),
            ],
        )?;
        res.return_value.as_bool("MergeBeams")
    }

    /// Returns the number of beams that can be broken at `nodes`.
    #[doc(alias = "GetCountOfBreakableBeamsAtSpecificNodes")]
    pub fn breakable_beams_at_nodes_count(&self, nodes: &[NodeId]) -> Result<usize> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "GetCountOfBreakableBeamsAtSpecificNodes",
            &[InvokeArg::In(ComValue::I32Array(raw_nodes))],
        )?;
        let count = Error::check_status(
            res.return_value
                .as_i32("GetCountOfBreakableBeamsAtSpecificNodes")?,
        )?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "GetCountOfBreakableBeamsAtSpecificNodes",
            expected: "non-negative count",
            actual: count.to_string(),
        })
    }

    /// Breaks beams passing through `nodes` and returns the broken and newly created [`BeamId`]s.
    #[doc(alias = "BreakBeamsAtSpecificNodes")]
    pub fn break_beams_at_specific_nodes(&self, nodes: &[NodeId]) -> Result<BrokenBeams> {
        let count = self.breakable_beams_at_nodes_count(nodes)?;
        if count == 0 {
            return Ok(BrokenBeams::default());
        }
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "BreakBeamsAtSpecificNodes",
            &[
                InvokeArg::In(ComValue::I32Array(raw_nodes)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("BreakBeamsAtSpecificNodes", 2)?;
        let broken = outs
            .remove(0)
            .into_i32_array("BreakBeamsAtSpecificNodes")?
            .into_iter()
            .map(BeamId)
            .collect();
        let created = outs
            .remove(0)
            .into_i32_array("BreakBeamsAtSpecificNodes")?
            .into_iter()
            .map(BeamId)
            .collect();
        Ok(BrokenBeams { broken, created })
    }

    /// Repeats selected geometry translationally according to `options`.
    #[doc(alias = "DoTranslationalRepeat")]
    pub fn do_translational_repeat(&self, options: &TranslationalRepeatOptions) -> Result<bool> {
        if options.spacings.is_empty() || options.spacings.len() > 100 {
            return Err(Error::InvalidArgument {
                parameter: "spacings",
                reason: "DoTranslationalRepeat requires between 1 and 100 bay spacings".to_string(),
            });
        }
        let no_of_bays = checked_i32_len(options.spacings.len(), "spacings")?;
        let (renumber_bays, renumber_arg) = match &options.bay_start_members {
            Some(ids) => {
                if ids.len() != options.spacings.len() {
                    return Err(Error::InvalidArgument {
                        parameter: "bay_start_members",
                        reason: "length must match spacings length".to_string(),
                    });
                }
                let raw_ids: Vec<i32> = ids.iter().map(|b| b.get()).collect();
                (1, ComValue::I32Array(raw_ids))
            }
            None => (0, ComValue::Empty),
        };
        let res = self.inner.invoke(
            "DoTranslationalRepeat",
            &[
                InvokeArg::In(ComValue::I32(i32::from(options.link_bays))),
                InvokeArg::In(ComValue::I32(i32::from(options.open_base))),
                InvokeArg::In(ComValue::I32(options.axis.as_zero_based_code())),
                InvokeArg::In(ComValue::F64Array(options.spacings.clone())),
                InvokeArg::In(ComValue::I32(no_of_bays)),
                InvokeArg::In(ComValue::I32(renumber_bays)),
                InvokeArg::In(renumber_arg),
                InvokeArg::In(ComValue::I32(i32::from(options.geometry_only))),
            ],
        )?;
        res.return_value.as_bool("DoTranslationalRepeat")
    }

    /// Returns the number of generated quadrilateral panels for the selected beams.
    #[doc(alias = "GetNoOfGeneratedQuadPanels")]
    pub fn generated_quad_panel_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfGeneratedQuadPanels")
    }

    /// Returns the corner node incidences for all generated quadrilateral panels.
    #[doc(alias = "GetGeneratedQuadPanelIncidences")]
    pub fn generated_quad_panel_incidences(&self) -> Result<Vec<PlateIncidence>> {
        let count = self.generated_quad_panel_count()?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetGeneratedQuadPanelIncidences",
            &[
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetGeneratedQuadPanelIncidences", 4)?;
        let a = outs
            .remove(0)
            .into_i32_array("GetGeneratedQuadPanelIncidences")?;
        let b = outs
            .remove(0)
            .into_i32_array("GetGeneratedQuadPanelIncidences")?;
        let c = outs
            .remove(0)
            .into_i32_array("GetGeneratedQuadPanelIncidences")?;
        let d = outs
            .remove(0)
            .into_i32_array("GetGeneratedQuadPanelIncidences")?;
        if a.len() != b.len() || a.len() != c.len() || a.len() != d.len() {
            return Err(Error::TypeMismatch {
                operation: "GetGeneratedQuadPanelIncidences",
                expected: "four equal-length corner arrays",
                actual: format!("{}, {}, {}, {}", a.len(), b.len(), c.len(), d.len()),
            });
        }
        Ok(a.into_iter()
            .zip(b)
            .zip(c)
            .zip(d)
            .map(|(((na, nb), nc), nd)| PlateIncidence {
                a: NodeId(na),
                b: NodeId(nb),
                c: NodeId(nc),
                d: (nd > 0).then_some(NodeId(nd)),
            })
            .collect())
    }

    /// Returns `true` if the global Z axis is configured as the vertical (up) axis.
    #[doc(alias = "IsZUp")]
    pub fn is_z_up(&self) -> Result<bool> {
        let res = self.inner.invoke("IsZUp", &[])?;
        res.return_value.as_bool("IsZUp")
    }

    /// Creates an empty group of `group_type` named `name`.
    #[doc(alias = "CreateGroup")]
    pub fn create_group(&self, group_type: GroupType, name: &str) -> Result<()> {
        let res = self.inner.invoke(
            "CreateGroup",
            &[
                InvokeArg::In(ComValue::I32(group_type.as_code())),
                InvokeArg::In(ComValue::String(name.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the total number of groups across all entity categories.
    #[doc(alias = "GetGroupCountAll")]
    pub fn total_group_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetGroupCountAll")
    }

    /// Creates a group of `group_type` named `name` pre-populated with `entities`.
    #[doc(alias = "CreateGroupEx")]
    pub fn create_group_ex(
        &self,
        group_type: GroupType,
        name: &str,
        entities: &[i32],
    ) -> Result<()> {
        if entities.is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "entities",
                reason: "CreateGroupEx requires at least one entity ID".to_string(),
            });
        }
        let count = checked_i32_len(entities.len(), "entities")?;
        let res = self.inner.invoke(
            "CreateGroupEx",
            &[
                InvokeArg::In(ComValue::I32(group_type.as_code())),
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::I32(count)),
                InvokeArg::In(ComValue::I32Array(entities.to_vec())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Deletes the group named `name`.
    #[doc(alias = "DeleteGroup")]
    pub fn delete_group(&self, name: &str) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteGroup",
            &[InvokeArg::In(ComValue::String(name.to_string()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Replaces, removes, or adds `entities` on the group named `name`.
    #[doc(alias = "UpdateGroup")]
    pub fn update_group(
        &self,
        name: &str,
        action: GroupUpdateAction,
        entities: &[i32],
    ) -> Result<()> {
        let count = checked_i32_len(entities.len(), "entities")?;
        let res = self.inner.invoke(
            "UpdateGroup",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::I32(action.as_code())),
                InvokeArg::In(ComValue::I32(count)),
                InvokeArg::In(ComValue::I32Array(entities.to_vec())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the Property ID (`property_id`) of entity `entity_id` of kind `kind`.
    #[doc(alias = "SetPID")]
    pub fn set_pid(
        &self,
        entity_id: i32,
        kind: EntityKind,
        property_id: impl Into<PropertyId>,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetPID",
            &[
                InvokeArg::In(ComValue::I32(entity_id)),
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::I32(property_id.into().get())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the Property ID assigned to entity `entity_id` of kind `kind`.
    #[doc(alias = "GetPID")]
    pub fn pid(&self, entity_id: i32, kind: EntityKind) -> Result<PropertyId> {
        let res = self.inner.invoke(
            "GetPID",
            &[
                InvokeArg::In(ComValue::I32(entity_id)),
                InvokeArg::In(ComValue::I32(kind.as_code())),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("GetPID")?)?;
        Ok(PropertyId(id))
    }

    /// Enables or disables duplicate checking when adding entities of `kind`.
    #[doc(alias = "SetCheckForIdenticalEntity")]
    pub fn set_check_for_identical_entity(&self, kind: EntityKind, enabled: bool) -> Result<bool> {
        let res = self.inner.invoke(
            "SetCheckForIdenticalEntity",
            &[
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::I32(i32::from(enabled))),
            ],
        )?;
        res.return_value.as_bool("SetCheckForIdenticalEntity")
    }

    /// Returns how hidden entities are handled in node/plate count and list queries.
    #[doc(alias = "GetFlagForHiddenEntities")]
    pub fn hidden_entity_filter(&self) -> Result<HiddenEntityFilter> {
        let res = self.inner.invoke("GetFlagForHiddenEntities", &[])?;
        let code = Error::check_status(res.return_value.as_i32("GetFlagForHiddenEntities")?)?;
        Ok(HiddenEntityFilter::from_code(code))
    }

    /// Configures how hidden entities are handled in node/plate count and list queries.
    #[doc(alias = "SetFlagForHiddenEntities")]
    pub fn set_hidden_entity_filter(&self, filter: HiddenEntityFilter) -> Result<()> {
        let res = self.inner.invoke(
            "SetFlagForHiddenEntities",
            &[InvokeArg::In(ComValue::I32(filter.as_code()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the CIS/2 unique ID and start/end connectivity of `beam`.
    #[doc(alias = "GetMemberIncidence_CIS2")]
    pub fn beam_incidence_cis2(&self, beam: impl Into<BeamId>) -> Result<Cis2MemberIncidence> {
        let res = self.inner.invoke(
            "GetMemberIncidence_CIS2",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetMemberIncidence_CIS2", 3)?;
        let unique_id = outs.remove(0).into_string("GetMemberIncidence_CIS2")?;
        let start = NodeId(outs.remove(0).as_i32("GetMemberIncidence_CIS2")?);
        let end = NodeId(outs.remove(0).as_i32("GetMemberIncidence_CIS2")?);
        Ok(Cis2MemberIncidence {
            unique_id,
            incidence: BeamIncidence { start, end },
        })
    }

    /// Returns the CIS/2 unique ID and coordinates of `node`.
    #[doc(alias = "GetNodeIncidence_CIS2")]
    pub fn node_incidence_cis2(&self, node: impl Into<NodeId>) -> Result<Cis2NodeIncidence> {
        let res = self.inner.invoke(
            "GetNodeIncidence_CIS2",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetNodeIncidence_CIS2", 4)?;
        let unique_id = outs.remove(0).into_string("GetNodeIncidence_CIS2")?;
        let x = outs.remove(0).as_f64("GetNodeIncidence_CIS2")?;
        let y = outs.remove(0).as_f64("GetNodeIncidence_CIS2")?;
        let z = outs.remove(0).as_f64("GetNodeIncidence_CIS2")?;
        Ok(Cis2NodeIncidence {
            unique_id,
            coordinates: Point3::new(x, y, z),
        })
    }

    /// Returns the CIS/2 unique ID and corner node connectivity of `plate`.
    #[doc(alias = "GetPlateIncidence_CIS2")]
    pub fn plate_incidence_cis2(&self, plate: impl Into<PlateId>) -> Result<Cis2PlateIncidence> {
        let res = self.inner.invoke(
            "GetPlateIncidence_CIS2",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetPlateIncidence_CIS2", 5)?;
        let unique_id = outs.remove(0).into_string("GetPlateIncidence_CIS2")?;
        let a = NodeId(outs[0].as_i32("GetPlateIncidence_CIS2")?);
        let b = NodeId(outs[1].as_i32("GetPlateIncidence_CIS2")?);
        let c = NodeId(outs[2].as_i32("GetPlateIncidence_CIS2")?);
        let d = optional_node(&outs[3], "GetPlateIncidence_CIS2")?;
        Ok(Cis2PlateIncidence {
            unique_id,
            incidence: PlateIncidence { a, b, c, d },
        })
    }

    /// Returns the CIS/2 unique ID and corner node connectivity of `solid`.
    #[doc(alias = "GetSolidIncidence_CIS2")]
    pub fn solid_incidence_cis2(&self, solid: impl Into<SolidId>) -> Result<Cis2SolidIncidence> {
        let res = self.inner.invoke(
            "GetSolidIncidence_CIS2",
            &[
                InvokeArg::In(ComValue::I32(solid.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetSolidIncidence_CIS2", 9)?;
        let unique_id = outs.remove(0).into_string("GetSolidIncidence_CIS2")?;
        Ok(Cis2SolidIncidence {
            unique_id,
            incidence: parse_solid_incidence(&outs, "GetSolidIncidence_CIS2")?,
        })
    }

    fn query_node_point(&self, method: &'static str, node: NodeId) -> Result<Point3> {
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32(node.get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values(method, 3)?;
        Ok(Point3::new(
            outs[0].as_f64(method)?,
            outs[1].as_f64(method)?,
            outs[2].as_f64(method)?,
        ))
    }

    fn check_member_orientation(
        &self,
        method: &'static str,
        beam: BeamId,
        tolerance_angle: f64,
    ) -> Result<bool> {
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32(beam.get())),
                InvokeArg::In(ComValue::F64(tolerance_angle)),
            ],
        )?;
        if let ComValue::I32(code) = res.return_value {
            Error::check_status(code)?;
        }
        res.return_value.as_bool(method)
    }

    /// Clears the current selection of physical members.
    #[doc(alias = "ClearPhysicalMemberSelection")]
    pub fn clear_physical_member_selection(&self) -> Result<()> {
        self.clear_selection("ClearPhysicalMemberSelection")
    }

    /// Creates a physical member grouping the analytical `beams`, returning its [`PhysicalMemberId`].
    #[doc(alias = "CreatePhysicalMember")]
    pub fn create_physical_member(&self, beams: &[BeamId]) -> Result<PhysicalMemberId> {
        if beams.is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "beams",
                reason: "CreatePhysicalMember requires at least one analytical beam".to_string(),
            });
        }
        let count = checked_i32_len(beams.len(), "beams")?;
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "CreatePhysicalMember",
            &[
                InvokeArg::In(ComValue::I32(count)),
                InvokeArg::In(ComValue::I32Array(raw_beams)),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreatePhysicalMember")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(PhysicalMemberId(id))
    }

    /// Deletes the physical member identified by `member`.
    #[doc(alias = "DeletePhysicalMember")]
    pub fn delete_physical_member(&self, member: impl Into<PhysicalMemberId>) -> Result<bool> {
        self.invoke_i32_bool("DeletePhysicalMember", member.into().get())
    }

    /// Returns the number of analytical beams belonging to physical `member`.
    #[doc(alias = "GetAnalyticalMemberCountForPhysicalMember")]
    pub fn physical_member_analytical_count(
        &self,
        member: impl Into<PhysicalMemberId>,
    ) -> Result<usize> {
        let res = self.inner.invoke(
            "GetAnalyticalMemberCountForPhysicalMember",
            &[InvokeArg::In(ComValue::I32(member.into().get()))],
        )?;
        let count = Error::check_status(
            res.return_value
                .as_i32("GetAnalyticalMemberCountForPhysicalMember")?,
        )?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "GetAnalyticalMemberCountForPhysicalMember",
            expected: "non-negative analytical member count",
            actual: count.to_string(),
        })
    }

    /// Returns the analytical [`BeamId`]s belonging to physical `member`.
    #[doc(alias = "GetAnalyticalMembersForPhysicalMember")]
    pub fn physical_member_analytical_beams(
        &self,
        member: impl Into<PhysicalMemberId>,
    ) -> Result<Vec<BeamId>> {
        let member_id = member.into();
        let count = self.physical_member_analytical_count(member_id)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let count_i32 = checked_i32_len(count, "count")?;
        let res = self.inner.invoke(
            "GetAnalyticalMembersForPhysicalMember",
            &[
                InvokeArg::In(ComValue::I32(member_id.get())),
                InvokeArg::In(ComValue::I32(count_i32)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetAnalyticalMembersForPhysicalMember", 1)?;
        let raw_ids = outs
            .remove(0)
            .into_i32_array("GetAnalyticalMembersForPhysicalMember")?;
        Ok(raw_ids.into_iter().map(BeamId).collect())
    }

    /// Returns the highest physical member ID in the model, or `None` if none exist.
    #[doc(alias = "GetLastPhysicalMemberNo")]
    pub fn last_physical_member_no(&self) -> Result<Option<PhysicalMemberId>> {
        self.last_entity_no("GetLastPhysicalMemberNo")
            .map(|id| id.map(PhysicalMemberId))
    }

    /// Returns the number of currently selected physical members.
    #[doc(alias = "GetNoOfSelectedPhysicalMembers")]
    pub fn selected_physical_member_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfSelectedPhysicalMembers")
    }

    /// Returns the currently selected [`PhysicalMemberId`]s.
    #[doc(alias = "GetSelectedPhysicalMembers")]
    pub fn selected_physical_members(&self) -> Result<Vec<PhysicalMemberId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetNoOfSelectedPhysicalMembers",
            "GetSelectedPhysicalMembers",
        )
        .map(|ids| ids.into_iter().map(PhysicalMemberId).collect())
    }

    /// Returns the total number of physical members in the active model.
    #[doc(alias = "GetPhysicalMemberCount")]
    pub fn physical_member_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetPhysicalMemberCount")
    }

    /// Returns all [`PhysicalMemberId`]s in the active model.
    #[doc(alias = "GetPhysicalMemberList")]
    pub fn physical_member_ids(&self) -> Result<Vec<PhysicalMemberId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetPhysicalMemberCount",
            "GetPhysicalMemberList",
        )
        .map(|ids| ids.into_iter().map(PhysicalMemberId).collect())
    }

    /// Returns the external unique string identifier of physical `member`.
    #[doc(alias = "GetPhysicalMemberUniqueID")]
    pub fn physical_member_unique_id(&self, member: impl Into<PhysicalMemberId>) -> Result<String> {
        self.get_unique_id("GetPhysicalMemberUniqueID", member.into().get())
    }

    /// Returns the total number of physical members via `GetPMemberCount`.
    #[doc(alias = "GetPMemberCount")]
    pub fn pmember_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetPMemberCount")
    }

    /// Selects multiple physical members in the active model.
    #[doc(alias = "SelectMultiplePhysicalMembers")]
    pub fn select_multiple_physical_members(&self, members: &[PhysicalMemberId]) -> Result<()> {
        let raw_ids: Vec<i32> = members.iter().map(|m| m.get()).collect();
        let res = self.inner.invoke(
            "SelectMultiplePhysicalMembers",
            &[InvokeArg::In(ComValue::I32Array(raw_ids))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Selects a single physical member in the active model.
    #[doc(alias = "SelectPhysicalMember")]
    pub fn select_physical_member(&self, member: impl Into<PhysicalMemberId>) -> Result<()> {
        self.invoke_i32_void("SelectPhysicalMember", member.into().get())
    }

    /// Assigns an external unique string identifier to physical `member`.
    #[doc(alias = "SetPhysicalMemberUniqueID")]
    pub fn set_physical_member_unique_id(
        &self,
        member: impl Into<PhysicalMemberId>,
        unique_id: &str,
    ) -> Result<()> {
        self.set_unique_id("SetPhysicalMemberUniqueID", member.into().get(), unique_id)
    }

    /// Returns all unique floor elevation coordinates in base length units.
    #[doc(alias = "GetFloorLevels")]
    pub fn floor_levels(&self) -> Result<Vec<f64>> {
        match self.query_out_variant_list("GetFloorLevels", None)? {
            Some(val) => val.into_f64_array("GetFloorLevels"),
            None => Ok(Vec::new()),
        }
    }

    /// Returns all node IDs located at `floor_level` in base length units.
    #[doc(alias = "GetFloorNodesAtLevel")]
    pub fn floor_nodes_at_level(&self, floor_level: f64) -> Result<Vec<NodeId>> {
        match self
            .query_out_variant_list("GetFloorNodesAtLevel", Some(ComValue::F64(floor_level)))?
        {
            Some(val) => val
                .into_i32_array("GetFloorNodesAtLevel")
                .map(|ids| ids.into_iter().map(NodeId).collect()),
            None => Ok(Vec::new()),
        }
    }

    /// Returns all beam IDs located at `floor_level` in base length units.
    #[doc(alias = "GetFloorBeamsAtLevel")]
    pub fn floor_beams_at_level(&self, floor_level: f64) -> Result<Vec<BeamId>> {
        match self
            .query_out_variant_list("GetFloorBeamsAtLevel", Some(ComValue::F64(floor_level)))?
        {
            Some(val) => val
                .into_i32_array("GetFloorBeamsAtLevel")
                .map(|ids| ids.into_iter().map(BeamId).collect()),
            None => Ok(Vec::new()),
        }
    }

    /// Identifies enclosed sub-floor boundaries formed by `nodes`, returning the boundary count.
    #[doc(alias = "IdentifyFloorBoundariesFromNodes")]
    pub fn identify_floor_boundaries_from_nodes(&self, nodes: &[NodeId]) -> Result<usize> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "IdentifyFloorBoundariesFromNodes",
            &[InvokeArg::In(ComValue::I32Array(raw_nodes))],
        )?;
        let count = Error::check_status(
            res.return_value
                .as_i32("IdentifyFloorBoundariesFromNodes")?,
        )?;
        usize::try_from(count).map_err(|_| Error::TypeMismatch {
            operation: "IdentifyFloorBoundariesFromNodes",
            expected: "non-negative boundary count",
            actual: count.to_string(),
        })
    }

    /// Returns the perimeter node IDs of the sub-floor at 0-based `boundary_index`.
    #[doc(alias = "GetFloorBoundaryNodesByIndex")]
    pub fn floor_boundary_nodes_by_index(&self, boundary_index: usize) -> Result<Vec<NodeId>> {
        let index = checked_i32_len(boundary_index, "boundary_index")?;
        match self
            .query_out_variant_list("GetFloorBoundaryNodesByIndex", Some(ComValue::I32(index)))?
        {
            Some(val) => val
                .into_i32_array("GetFloorBoundaryNodesByIndex")
                .map(|ids| ids.into_iter().map(NodeId).collect()),
            None => Ok(Vec::new()),
        }
    }

    /// Returns the perimeter beam IDs of the sub-floor at 0-based `boundary_index`.
    #[doc(alias = "GetFloorBoundaryBeamsByIndex")]
    pub fn floor_boundary_beams_by_index(&self, boundary_index: usize) -> Result<Vec<BeamId>> {
        let index = checked_i32_len(boundary_index, "boundary_index")?;
        match self
            .query_out_variant_list("GetFloorBoundaryBeamsByIndex", Some(ComValue::I32(index)))?
        {
            Some(val) => val
                .into_i32_array("GetFloorBoundaryBeamsByIndex")
                .map(|ids| ids.into_iter().map(BeamId).collect()),
            None => Ok(Vec::new()),
        }
    }

    /// Returns the enclosed area of the sub-floor at 0-based `boundary_index` in base length squared units.
    #[doc(alias = "GetFloorBoundaryAreaByIndex")]
    pub fn floor_boundary_area_by_index(&self, boundary_index: usize) -> Result<f64> {
        let index = checked_i32_len(boundary_index, "boundary_index")?;
        let res = self.inner.invoke(
            "GetFloorBoundaryAreaByIndex",
            &[InvokeArg::In(ComValue::I32(index)), InvokeArg::OutVariant],
        )?;
        Error::check_status(res.return_value.as_i32("GetFloorBoundaryAreaByIndex")?)?;
        let (_, mut outs) = res.into_out_values("GetFloorBoundaryAreaByIndex", 1)?;
        outs.remove(0).as_f64("GetFloorBoundaryAreaByIndex")
    }

    fn query_out_variant_list(
        &self,
        method: &'static str,
        first_arg: Option<ComValue>,
    ) -> Result<Option<ComValue>> {
        let res = match first_arg {
            Some(arg) => self
                .inner
                .invoke(method, &[InvokeArg::In(arg), InvokeArg::OutVariant])?,
            None => self.inner.invoke(method, &[InvokeArg::OutVariant])?,
        };
        let count = Error::check_status(res.return_value.as_i32(method)?)?;
        if count == 0 {
            return Ok(None);
        }
        let (_, mut outs) = res.into_out_values(method, 1)?;
        Ok(Some(outs.remove(0)))
    }

    /// Defines a new parametric surface from `spec` and returns its [`ParametricSurfaceId`].
    #[doc(alias = "DefineParametricSurface")]
    pub fn define_parametric_surface(
        &self,
        spec: &ParametricSurfaceSpec,
    ) -> Result<ParametricSurfaceId> {
        if spec.vertices.is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "vertices",
                reason: "DefineParametricSurface requires at least one vertex node".to_string(),
            });
        }
        let vertex_count = checked_i32_len(spec.vertices.len(), "vertices")?;
        let raw_vertices: Vec<i32> = spec.vertices.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "DefineParametricSurface",
            &[
                InvokeArg::In(ComValue::String(spec.name.clone())),
                InvokeArg::In(ComValue::I32(spec.surface_type.as_code())),
                InvokeArg::In(ComValue::I32(spec.origin_node.get())),
                InvokeArg::In(ComValue::I32(spec.x_vertex_node.get())),
                InvokeArg::In(ComValue::I32(spec.y_vertex_node.get())),
                InvokeArg::In(ComValue::I32(vertex_count)),
                InvokeArg::In(ComValue::I32Array(raw_vertices)),
                InvokeArg::In(ComValue::I32(i32::from(spec.auto_generate))),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("DefineParametricSurface")?)?;
        Ok(ParametricSurfaceId(id))
    }

    /// Adds the definition of parametric `surface` to the active STAAD model.
    #[doc(alias = "AddParametricSurfaceToModel")]
    pub fn add_parametric_surface_to_model(
        &self,
        surface: impl Into<ParametricSurfaceId>,
    ) -> Result<bool> {
        self.invoke_i32_bool("AddParametricSurfaceToModel", surface.into().get())
    }

    /// Commits (merges) the mesh of parametric `surface` into the active model.
    #[doc(alias = "CommitParametricSurfaceMesh")]
    pub fn commit_parametric_surface_mesh(
        &self,
        surface: impl Into<ParametricSurfaceId>,
    ) -> Result<bool> {
        self.invoke_i32_bool("CommitParametricSurfaceMesh", surface.into().get())
    }

    /// Removes the mesh of parametric `surface` from the active model.
    #[doc(alias = "RemoveParametricSurfaceMesh")]
    pub fn remove_parametric_surface_mesh(
        &self,
        surface: impl Into<ParametricSurfaceId>,
    ) -> Result<bool> {
        self.invoke_i32_bool("RemoveParametricSurfaceMesh", surface.into().get())
    }

    /// Attaches a mesh density point (`point_data` COM payload) to parametric `surface`.
    #[doc(alias = "AddDensityPointToSurface")]
    pub fn add_density_point_to_surface(
        &self,
        surface: impl Into<ParametricSurfaceId>,
        point_data: ComValue,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AddDensityPointToSurface",
            &[
                InvokeArg::In(ComValue::I32(surface.into().get())),
                InvokeArg::In(point_data),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a density line to parametric `surface`, returning its 0-based index.
    #[doc(alias = "AddDensityLineToSurface")]
    pub fn add_density_line_to_surface(
        &self,
        surface: impl Into<ParametricSurfaceId>,
        line: SurfaceDensityLine,
    ) -> Result<usize> {
        let res = self.inner.invoke(
            "AddDensityLineToSurface",
            &[
                InvokeArg::In(ComValue::I32(surface.into().get())),
                InvokeArg::In(ComValue::F64(line.start.x)),
                InvokeArg::In(ComValue::F64(line.start.y)),
                InvokeArg::In(ComValue::F64(line.start.z)),
                InvokeArg::In(ComValue::I32(line.start_density)),
                InvokeArg::In(ComValue::F64(line.end.x)),
                InvokeArg::In(ComValue::F64(line.end.y)),
                InvokeArg::In(ComValue::F64(line.end.z)),
                InvokeArg::In(ComValue::I32(line.end_density)),
                InvokeArg::In(ComValue::I32(line.divisions)),
            ],
        )?;
        status_to_index(
            &res.return_value,
            "AddDensityLineToSurface",
            "non-negative density line index",
        )
    }

    /// Adds a circular region or opening to parametric `surface`, returning its 0-based index.
    #[doc(alias = "AddCircularRegionToSurface")]
    pub fn add_circular_region_to_surface(
        &self,
        surface: impl Into<ParametricSurfaceId>,
        region: CircularSurfaceRegion,
    ) -> Result<usize> {
        let res = self.inner.invoke(
            "AddCircularRegionToSurface",
            &[
                InvokeArg::In(ComValue::I32(surface.into().get())),
                InvokeArg::In(ComValue::F64(region.center.x)),
                InvokeArg::In(ComValue::F64(region.center.y)),
                InvokeArg::In(ComValue::F64(region.center.z)),
                InvokeArg::In(ComValue::F64(region.radius)),
                InvokeArg::In(ComValue::I32(region.divisions)),
                InvokeArg::In(ComValue::I32(region.density)),
                InvokeArg::In(ComValue::I32(i32::from(region.is_opening))),
            ],
        )?;
        status_to_index(
            &res.return_value,
            "AddCircularRegionToSurface",
            "non-negative circular region index",
        )
    }

    /// Adds a polygonal region (`region_data` COM payload) to parametric `surface`.
    #[doc(alias = "AddPolygonalRegionToSurface")]
    pub fn add_polygonal_region_to_surface(
        &self,
        surface: impl Into<ParametricSurfaceId>,
        region_data: ComValue,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AddPolygonalRegionToSurface",
            &[
                InvokeArg::In(ComValue::I32(surface.into().get())),
                InvokeArg::In(region_data),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the total number of parametric surfaces in the active model.
    #[doc(alias = "GetParametricSurfaceCount")]
    pub fn parametric_surface_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetParametricSurfaceCount")
    }

    /// Returns basic metadata for parametric `surface`.
    #[doc(alias = "GetParametricSurfaceInfo")]
    pub fn parametric_surface_info(
        &self,
        surface: impl Into<ParametricSurfaceId>,
    ) -> Result<ParametricSurfaceInfo> {
        let res = self.inner.invoke(
            "GetParametricSurfaceInfo",
            &[
                InvokeArg::In(ComValue::I32(surface.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetParametricSurfaceInfo", 6)?;
        Ok(ParametricSurfaceInfo {
            name: outs.remove(0).into_string("GetParametricSurfaceInfo")?,
            surface_type: outs.remove(0).into_string("GetParametricSurfaceInfo")?,
            boundary_points: out_usize(&outs[0], "GetParametricSurfaceInfo")?,
            density_points: out_usize(&outs[1], "GetParametricSurfaceInfo")?,
            openings: out_usize(&outs[2], "GetParametricSurfaceInfo")?,
            regions: out_usize(&outs[3], "GetParametricSurfaceInfo")?,
        })
    }

    /// Returns full 17-field metadata for parametric `surface`.
    ///
    /// Unlike the other 0-based parametric surface APIs in `OpenSTAAD`, the underlying
    /// `GetParametricSurfaceInfoEx` COM method expects a 1-based surface index; this wrapper
    /// keeps `surface` uniformly 0-based (matching [`Self::define_parametric_surface`]) by
    /// translating `surface + 1` before invoking COM.
    #[doc(alias = "GetParametricSurfaceInfoEx")]
    pub fn parametric_surface_info_ex(
        &self,
        surface: impl Into<ParametricSurfaceId>,
    ) -> Result<ParametricSurfaceInfoEx> {
        let surface_id = surface.into().get();
        let com_surface_no = if surface_id >= 0 {
            surface_id
                .checked_add(1)
                .ok_or_else(|| Error::InvalidArgument {
                    parameter: "surface",
                    reason: "parametric surface ID overflows 1-based COM index".to_string(),
                })?
        } else {
            return Err(Error::InvalidArgument {
                parameter: "surface",
                reason: format!("parametric surface ID must be non-negative, got {surface_id}"),
            });
        };
        let res = self.inner.invoke(
            "GetParametricSurfaceInfoEx",
            &[
                InvokeArg::In(ComValue::I32(com_surface_no)),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        Error::check_status(res.return_value.as_i32("GetParametricSurfaceInfoEx")?)?;
        let (_, mut outs) = res.into_out_values("GetParametricSurfaceInfoEx", 17)?;
        let name = outs.remove(0).into_string("GetParametricSurfaceInfoEx")?;
        let surface_type =
            ParametricSurfaceType::from_code(outs.remove(0).as_i32("GetParametricSurfaceInfoEx")?);
        let sub_type = outs.remove(0).into_string("GetParametricSurfaceInfoEx")?;
        Ok(ParametricSurfaceInfoEx {
            name,
            surface_type,
            sub_type,
            vertex_count: out_usize(&outs[0], "GetParametricSurfaceInfoEx")?,
            mesh_size: outs[1].as_f64("GetParametricSurfaceInfoEx")?,
            divisions: out_usize(&outs[2], "GetParametricSurfaceInfoEx")?,
            meshing_method: MeshingMethod::from_code(outs[3].as_i32("GetParametricSurfaceInfoEx")?),
            is_quad: outs[4].as_bool("GetParametricSurfaceInfoEx")?,
            origin_node: NodeId(outs[5].as_i32("GetParametricSurfaceInfoEx")?),
            x_node: NodeId(outs[6].as_i32("GetParametricSurfaceInfoEx")?),
            y_node: NodeId(outs[7].as_i32("GetParametricSurfaceInfoEx")?),
            circular_openings: out_usize(&outs[8], "GetParametricSurfaceInfoEx")?,
            polygonal_openings: out_usize(&outs[9], "GetParametricSurfaceInfoEx")?,
            circular_regions: out_usize(&outs[10], "GetParametricSurfaceInfoEx")?,
            polygonal_regions: out_usize(&outs[11], "GetParametricSurfaceInfoEx")?,
            density_points: out_usize(&outs[12], "GetParametricSurfaceInfoEx")?,
            density_lines: out_usize(&outs[13], "GetParametricSurfaceInfoEx")?,
        })
    }

    /// Returns the node and plate element counts of the mesh generated for `surface`.
    #[doc(alias = "GetParametricSurfaceMeshInfo")]
    pub fn parametric_surface_mesh_info(
        &self,
        surface: impl Into<ParametricSurfaceId>,
    ) -> Result<ParametricSurfaceMeshInfo> {
        let res = self.inner.invoke(
            "GetParametricSurfaceMeshInfo",
            &[
                InvokeArg::In(ComValue::I32(surface.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetParametricSurfaceMeshInfo", 2)?;
        Ok(ParametricSurfaceMeshInfo {
            node_count: out_usize(&outs[0], "GetParametricSurfaceMeshInfo")?,
            element_count: out_usize(&outs[1], "GetParametricSurfaceMeshInfo")?,
        })
    }

    /// Returns the generated node and plate element IDs for parametric `surface`.
    #[doc(alias = "GetParametricSurfaceMeshData")]
    pub fn parametric_surface_mesh_data(
        &self,
        surface: impl Into<ParametricSurfaceId>,
    ) -> Result<ParametricSurfaceMeshData> {
        let surface_id = surface.into();
        let info = self.parametric_surface_mesh_info(surface_id)?;
        if info.node_count == 0 && info.element_count == 0 {
            return Ok(ParametricSurfaceMeshData::default());
        }
        let res = self.inner.invoke(
            "GetParametricSurfaceMeshData",
            &[
                InvokeArg::In(ComValue::I32(surface_id.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: info.node_count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: info.element_count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetParametricSurfaceMeshData", 2)?;
        let nodes = outs
            .remove(0)
            .into_i32_array("GetParametricSurfaceMeshData")?
            .into_iter()
            .map(NodeId)
            .collect();
        let elements = outs
            .remove(0)
            .into_i32_array("GetParametricSurfaceMeshData")?
            .into_iter()
            .map(PlateId)
            .collect();
        Ok(ParametricSurfaceMeshData { nodes, elements })
    }

    /// Assigns an external unique string identifier to parametric `surface_name`.
    #[doc(alias = "SetParametricSurfaceUniqueID")]
    pub fn set_parametric_surface_unique_id(
        &self,
        surface_name: &str,
        unique_id: &str,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetParametricSurfaceUniqueID",
            &[
                InvokeArg::In(ComValue::String(surface_name.to_string())),
                InvokeArg::In(ComValue::String(unique_id.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the external unique string identifier of parametric `surface_name`.
    #[doc(alias = "GetParametricSurfaceUniqueID")]
    pub fn parametric_surface_unique_id(&self, surface_name: &str) -> Result<String> {
        let res = self.inner.invoke(
            "GetParametricSurfaceUniqueID",
            &[InvokeArg::In(ComValue::String(surface_name.to_string()))],
        )?;
        res.return_value.into_string("GetParametricSurfaceUniqueID")
    }

    /// Sets the subtype string for parametric `surface_name`.
    #[doc(alias = "SetParametricSurfaceSubType")]
    pub fn set_parametric_surface_sub_type(
        &self,
        surface_name: &str,
        sub_type: &str,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetParametricSurfaceSubType",
            &[
                InvokeArg::In(ComValue::String(surface_name.to_string())),
                InvokeArg::In(ComValue::String(sub_type.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the subtype string of parametric `surface_name`.
    #[doc(alias = "GetParametricSurfaceSubType")]
    pub fn parametric_surface_sub_type(&self, surface_name: &str) -> Result<String> {
        let res = self.inner.invoke(
            "GetParametricSurfaceSubType",
            &[InvokeArg::In(ComValue::String(surface_name.to_string()))],
        )?;
        res.return_value.into_string("GetParametricSurfaceSubType")
    }
}

fn parse_solid_incidence(outs: &[ComValue], operation: &'static str) -> Result<SolidIncidence> {
    Ok(SolidIncidence {
        a: NodeId(outs[0].as_i32(operation)?),
        b: NodeId(outs[1].as_i32(operation)?),
        c: NodeId(outs[2].as_i32(operation)?),
        d: NodeId(outs[3].as_i32(operation)?),
        e: optional_node(&outs[4], operation)?,
        f: optional_node(&outs[5], operation)?,
        g: optional_node(&outs[6], operation)?,
        h: optional_node(&outs[7], operation)?,
    })
}

fn optional_node(value: &ComValue, operation: &'static str) -> Result<Option<NodeId>> {
    let raw = value.as_i32(operation)?;
    Ok((raw > 0).then_some(NodeId(raw)))
}

fn checked_i32_len(len: usize, parameter: &'static str) -> Result<i32> {
    i32::try_from(len).map_err(|_| Error::InvalidArgument {
        parameter,
        reason: format!("count {len} exceeds i32 range"),
    })
}

fn out_usize(value: &ComValue, operation: &'static str) -> Result<usize> {
    let raw = value.as_i32(operation)?;
    usize::try_from(raw).map_err(|_| Error::TypeMismatch {
        operation,
        expected: "non-negative count",
        actual: raw.to_string(),
    })
}

fn status_to_index(
    value: &ComValue,
    operation: &'static str,
    expected: &'static str,
) -> Result<usize> {
    let index = Error::check_status(value.as_i32(operation)?)?;
    usize::try_from(index).map_err(|_| Error::TypeMismatch {
        operation,
        expected,
        actual: index.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::error::{Error, OpenStaadErrorKind};
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::{ArrayOutKind, InvokeResult};

    fn setup_staad_with_geometry(geom: &Rc<MockObject>) -> Result<Staadium> {
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Geometry",
            Ok(ComValue::Object(Rc::clone(geom) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        Staadium::connect_with(&transport)
    }

    #[test]
    fn queries_nodes_and_beams_with_presized_arrays() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetNodeCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(3),
                out_values: vec![],
            }),
        )?;
        geom.set_handler("GetNodeList", |args| {
            assert!(matches!(
                args,
                [InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 3
                }]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::I32Array(vec![1, 2, 10])],
            })
        })?;
        geom.push_response(
            "GetNodeCoordinates",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::F64(1.5), ComValue::F64(3.0), ComValue::F64(-2.25)],
            }),
        )?;
        geom.push_response(
            "GetMemberCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        geom.set_handler("GetBeamList", |args| {
            assert!(matches!(
                args,
                [InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 2
                }]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::I32Array(vec![101, 102])],
            })
        })?;
        geom.push_response(
            "GetMemberIncidence",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::I32(1), ComValue::I32(10)],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(g.node_ids()?, vec![NodeId(1), NodeId(2), NodeId(10)]);
        assert_eq!(g.node_coordinates(2)?, Point3::new(1.5, 3.0, -2.25));
        assert_eq!(g.beam_ids()?, vec![BeamId(101), BeamId(102)]);
        assert_eq!(
            g.beam_nodes(101)?,
            BeamIncidence {
                start: NodeId(1),
                end: NodeId(10)
            }
        );
        Ok(())
    }

    #[test]
    fn empty_model_skips_list_calls() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetNodeCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetMemberCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(g.node_ids()?, Vec::<NodeId>::new());
        assert_eq!(g.beam_ids()?, Vec::<BeamId>::new());
        assert_eq!(geom.calls()?.len(), 2);
        Ok(())
    }

    #[test]
    fn propagates_openstaad_error_codes() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetMemberIncidence",
            Ok(InvokeResult {
                return_value: ComValue::I32(-3001),
                out_values: vec![ComValue::I32(0), ComValue::I32(0)],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let err = staad.geometry()?.beam_nodes(999);
        assert!(matches!(
            err,
            Err(Error::OpenStaad {
                code: -3001,
                kind: OpenStaadErrorKind::BeamNotFound,
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn queries_plates_selection_and_creates_entities() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetPlateCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetPlateList",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::I32Array(vec![501])],
            }),
        )?;
        geom.push_response(
            "GetPlateIncidence",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::I32(1),
                    ComValue::I32(2),
                    ComValue::I32(3),
                    ComValue::I32(0),
                ],
            }),
        )?;
        geom.set_handler("SelectMultipleNodes", |args| {
            assert!(matches!(
                args,
                [InvokeArg::In(ComValue::I32Array(ids))] if *ids == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        geom.push_response(
            "AddNode",
            Ok(InvokeResult {
                return_value: ComValue::I32(26),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "AddBeam",
            Ok(InvokeResult {
                return_value: ComValue::I32(26),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(g.plate_ids()?, vec![PlateId(501)]);
        assert_eq!(
            g.plate_nodes(501)?,
            PlateIncidence {
                a: NodeId(1),
                b: NodeId(2),
                c: NodeId(3),
                d: None,
            }
        );
        assert!(g.select_multiple_nodes(&[NodeId(1), NodeId(2)])?);
        assert_eq!(g.add_node(Point3::new(1.0, 2.0, 3.0))?, NodeId(26));
        assert_eq!(g.add_beam(1, 26)?, BeamId(26));
        Ok(())
    }

    #[test]
    fn queries_topology_distances_and_groups() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetBeamLength",
            Ok(InvokeResult {
                return_value: ComValue::F64(6.5),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetNodeDistance",
            Ok(InvokeResult {
                return_value: ComValue::F64(5.0),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetNodeNumber",
            Ok(InvokeResult {
                return_value: ComValue::I32(4),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetNoOfBeamsConnectedAtNode",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetBeamsConnectedAtNode",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::I32Array(vec![1, 7])],
            }),
        )?;
        geom.push_response(
            "GetGroupCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        geom.set_handler("GetGroupNames", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::String,
                        len: 2
                    }
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::StringArray(vec![
                    "_COLUMNS".to_string(),
                    "_RAFTERS".to_string(),
                ])],
            })
        })?;
        geom.push_response(
            "GetGroupEntityCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(3),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetGroupEntities",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::I32Array(vec![1, 3, 5])],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert!((g.beam_length(1)? - 6.5).abs() < f64::EPSILON);
        assert!((g.node_distance(1, 2)? - 5.0).abs() < f64::EPSILON);
        assert_eq!(g.node_number(Point3::new(0.0, 0.0, 0.0))?, Some(NodeId(4)));
        assert_eq!(g.connected_beams(1)?, vec![BeamId(1), BeamId(7)]);
        assert_eq!(
            g.group_names(GroupType::Members)?,
            vec!["_COLUMNS".to_string(), "_RAFTERS".to_string()]
        );
        assert_eq!(g.group_entities("_COLUMNS")?, vec![1, 3, 5]);
        Ok(())
    }

    #[test]
    fn handles_plates_and_areas() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetLastPlateNo",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "CreatePlate",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "AddPlate",
            Ok(InvokeResult {
                return_value: ComValue::I32(12),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetNoOfSelectedPlates",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        geom.set_handler("GetAreaOfPlates", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32Array(ids)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 2
                    }
                ] if *ids == [10, 12]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::F64Array(vec![16.0, 8.5])],
            })
        })?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(g.last_plate_no()?, None);
        g.create_plate(10, PlateIncidence::quad(1, 2, 3, 4))?;
        assert_eq!(g.add_plate(PlateIncidence::triangle(1, 2, 3))?, PlateId(12));
        assert_eq!(g.selected_plates(true)?, Vec::<PlateId>::new());
        assert_eq!(g.area_of_plates(&[])?, Vec::<f64>::new());
        assert_eq!(
            g.area_of_plates(&[PlateId(10), PlateId(12)])?,
            vec![16.0, 8.5]
        );
        Ok(())
    }

    #[test]
    fn handles_solids() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetSolidCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetSolidList",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::I32Array(vec![301])],
            }),
        )?;
        geom.push_response(
            "GetSolidIncidence",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::I32(1),
                    ComValue::I32(2),
                    ComValue::I32(3),
                    ComValue::I32(4),
                    ComValue::I32(5),
                    ComValue::I32(6),
                    ComValue::I32(0),
                    ComValue::I32(0),
                ],
            }),
        )?;
        geom.push_response(
            "AddSolid",
            Ok(InvokeResult {
                return_value: ComValue::I32(302),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(g.solid_ids()?, vec![SolidId(301)]);
        assert_eq!(
            g.solid_nodes(301)?,
            SolidIncidence::prism([
                NodeId(1),
                NodeId(2),
                NodeId(3),
                NodeId(4),
                NodeId(5),
                NodeId(6),
            ])
        );
        let brick = SolidIncidence::hexahedron([
            NodeId(1),
            NodeId(2),
            NodeId(3),
            NodeId(4),
            NodeId(5),
            NodeId(6),
            NodeId(7),
            NodeId(8),
        ]);
        assert_eq!(g.add_solid(brick)?, SolidId(302));
        Ok(())
    }

    #[test]
    fn handles_batch_creation_coords_and_unique_ids() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "AddNode",
            Ok(InvokeResult {
                return_value: ComValue::I32(101),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "AddNode",
            Ok(InvokeResult {
                return_value: ComValue::I32(102),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "CreateBeam",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "SetNodeCoordinate",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "ClearPlateSelection",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "SetPlateUniqueID",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetPlateUniqueID",
            Ok(InvokeResult {
                return_value: ComValue::String("plate-uid".to_string()),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(
            g.add_multiple_nodes(&[Point3::new(0.0, 0.0, 0.0), Point3::new(5.0, 0.0, 0.0)])?,
            vec![NodeId(101), NodeId(102)]
        );
        g.create_multiple_beams(&[(
            BeamId(201),
            BeamIncidence {
                start: NodeId(101),
                end: NodeId(102),
            },
        )])?;
        g.set_node_coordinate(101, Point3::new(2.0, 4.0, 6.0))?;
        g.clear_plate_selection()?;
        g.set_plate_unique_id(10, "plate-uid")?;
        assert_eq!(g.plate_unique_id(10)?, "plate-uid");
        Ok(())
    }

    #[test]
    fn handles_topology_splits_intersections_and_breaks() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "SplitBeam",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "IsBeam",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetIntersectBeamsCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "IntersectBeams",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![11, 12])],
            }),
        )?;
        geom.push_response(
            "GetCountOfBreakableBeamsAtSpecificNodes",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "BreakBeamsAtSpecificNodes",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![5]), ComValue::I32Array(vec![15])],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert!(g.split_beam(1, &[]).is_err());
        g.split_beam(1, &[1.5, 3.0])?;
        assert!(g.is_beam(1, 5.0)?);
        assert_eq!(
            g.intersect_beams(IntersectMethod::Intersect, &[BeamId(1)], 0.001)?,
            vec![BeamId(11), BeamId(12)]
        );
        assert_eq!(
            g.break_beams_at_specific_nodes(&[NodeId(3)])?,
            BrokenBeams {
                broken: vec![BeamId(5)],
                created: vec![BeamId(15)],
            }
        );
        Ok(())
    }

    #[test]
    fn handles_repeat_panels_groups_and_flags() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.set_handler("DoTranslationalRepeat", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::F64Array(sp)),
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::Empty),
                    InvokeArg::In(ComValue::I32(1)),
                ] if *sp == [3.0, 4.0]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        geom.push_response(
            "GetNoOfGeneratedQuadPanels",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetGeneratedQuadPanelIncidences",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![
                    ComValue::I32Array(vec![1]),
                    ComValue::I32Array(vec![2]),
                    ComValue::I32Array(vec![3]),
                    ComValue::I32Array(vec![4]),
                ],
            }),
        )?;
        geom.push_response(
            "CreateGroupEx",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetPID",
            Ok(InvokeResult {
                return_value: ComValue::I32(5),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetFlagForHiddenEntities",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert!(g.do_translational_repeat(&TranslationalRepeatOptions {
            link_bays: true,
            open_base: false,
            axis: crate::types::GlobalAxis::Y,
            spacings: vec![3.0, 4.0],
            bay_start_members: None,
            geometry_only: true,
        })?);
        assert_eq!(
            g.generated_quad_panel_incidences()?,
            vec![PlateIncidence::quad(1, 2, 3, 4)]
        );
        g.create_group_ex(GroupType::Members, "_COLS", &[1, 2])?;
        assert_eq!(g.pid(1, EntityKind::Beam)?, PropertyId(5));
        assert_eq!(g.hidden_entity_filter()?, HiddenEntityFilter::IgnoreHidden);
        Ok(())
    }

    #[test]
    fn handles_cis2_incidences() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetNodeIncidence_CIS2",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::String("node-cis".to_string()),
                    ComValue::F64(1.0),
                    ComValue::F64(2.0),
                    ComValue::F64(3.0),
                ],
            }),
        )?;
        geom.push_response(
            "GetMemberIncidence_CIS2",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::String("beam-cis".to_string()),
                    ComValue::I32(10),
                    ComValue::I32(20),
                ],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(
            g.node_incidence_cis2(1)?,
            Cis2NodeIncidence {
                unique_id: "node-cis".to_string(),
                coordinates: Point3::new(1.0, 2.0, 3.0),
            }
        );
        assert_eq!(
            g.beam_incidence_cis2(5)?,
            Cis2MemberIncidence {
                unique_id: "beam-cis".to_string(),
                incidence: BeamIncidence {
                    start: NodeId(10),
                    end: NodeId(20),
                },
            }
        );
        Ok(())
    }

    #[test]
    fn handles_physical_members() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "CreatePhysicalMember",
            Ok(InvokeResult {
                return_value: ComValue::I32(11),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetAnalyticalMemberCountForPhysicalMember",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetAnalyticalMembersForPhysicalMember",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![1, 2])],
            }),
        )?;
        geom.push_response(
            "GetLastPhysicalMemberNo",
            Ok(InvokeResult {
                return_value: ComValue::I32(11),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetPhysicalMemberCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetPhysicalMemberList",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::I32Array(vec![11])],
            }),
        )?;
        geom.push_response(
            "GetPhysicalMemberUniqueID",
            Ok(InvokeResult {
                return_value: ComValue::String("pm-uid".to_string()),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(
            g.create_physical_member(&[BeamId(1), BeamId(2)])?,
            PhysicalMemberId(11)
        );
        assert_eq!(
            g.physical_member_analytical_beams(11)?,
            vec![BeamId(1), BeamId(2)]
        );
        assert_eq!(g.last_physical_member_no()?, Some(PhysicalMemberId(11)));
        assert_eq!(g.physical_member_ids()?, vec![PhysicalMemberId(11)]);
        assert_eq!(g.physical_member_unique_id(11)?, "pm-uid");
        Ok(())
    }

    #[test]
    fn handles_floor_levels_and_boundaries() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetFloorLevels",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![ComValue::F64Array(vec![0.0, 3.5])],
            }),
        )?;
        geom.push_response(
            "GetFloorNodesAtLevel",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::Empty],
            }),
        )?;
        geom.push_response(
            "IdentifyFloorBoundariesFromNodes",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "GetFloorBoundaryNodesByIndex",
            Ok(InvokeResult {
                return_value: ComValue::I32(4),
                out_values: vec![ComValue::I32Array(vec![1, 2, 3, 4])],
            }),
        )?;
        geom.push_response(
            "GetFloorBoundaryAreaByIndex",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::F64(24.5)],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        assert_eq!(g.floor_levels()?, vec![0.0, 3.5]);
        assert_eq!(g.floor_nodes_at_level(3.5)?, Vec::<NodeId>::new());
        assert_eq!(
            g.identify_floor_boundaries_from_nodes(&[NodeId(1), NodeId(2), NodeId(3), NodeId(4)])?,
            1
        );
        assert_eq!(
            g.floor_boundary_nodes_by_index(0)?,
            vec![NodeId(1), NodeId(2), NodeId(3), NodeId(4)]
        );
        assert!((g.floor_boundary_area_by_index(0)? - 24.5).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn handles_parametric_surface_creation_and_regions() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "DefineParametricSurface",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "AddDensityLineToSurface",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        geom.push_response(
            "AddCircularRegionToSurface",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        let sid = g.define_parametric_surface(&ParametricSurfaceSpec {
            name: "SLAB1".to_string(),
            surface_type: ParametricSurfaceType::Slab,
            origin_node: NodeId(1),
            x_vertex_node: NodeId(2),
            y_vertex_node: NodeId(4),
            vertices: vec![NodeId(1), NodeId(2), NodeId(3), NodeId(4)],
            auto_generate: true,
        })?;
        assert_eq!(sid, ParametricSurfaceId(1));
        assert_eq!(
            g.add_density_line_to_surface(
                sid,
                SurfaceDensityLine {
                    start: Point3::new(0.0, 0.0, 0.0),
                    start_density: 4,
                    end: Point3::new(4.0, 0.0, 0.0),
                    end_density: 4,
                    divisions: 4,
                },
            )?,
            0
        );
        assert_eq!(
            g.add_circular_region_to_surface(
                sid,
                CircularSurfaceRegion {
                    center: Point3::new(2.0, 0.0, 2.0),
                    radius: 0.5,
                    divisions: 8,
                    density: 4,
                    is_opening: true,
                },
            )?,
            0
        );
        Ok(())
    }

    #[test]
    fn handles_parametric_surface_queries_and_mesh() -> Result<()> {
        let geom = MockObject::new("OSGeometry");
        geom.push_response(
            "GetParametricSurfaceInfoEx",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::String("SLAB1".to_string()),
                    ComValue::I32(2),
                    ComValue::String("FLOOR".to_string()),
                    ComValue::I32(4),
                    ComValue::F64(0.5),
                    ComValue::I32(8),
                    ComValue::I32(1),
                    ComValue::I32(1),
                    ComValue::I32(1),
                    ComValue::I32(2),
                    ComValue::I32(4),
                    ComValue::I32(1),
                    ComValue::I32(0),
                    ComValue::I32(0),
                    ComValue::I32(0),
                    ComValue::I32(0),
                    ComValue::I32(1),
                ],
            }),
        )?;
        geom.push_response(
            "GetParametricSurfaceMeshInfo",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32(2), ComValue::I32(1)],
            }),
        )?;
        geom.push_response(
            "GetParametricSurfaceMeshData",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![10, 11]),
                    ComValue::I32Array(vec![50]),
                ],
            }),
        )?;

        let staad = setup_staad_with_geometry(&geom)?;
        let g = staad.geometry()?;

        let info = g.parametric_surface_info_ex(0)?;
        assert_eq!(info.surface_type, ParametricSurfaceType::Slab);
        assert_eq!(info.meshing_method, MeshingMethod::Advanced);
        assert!(info.is_quad);
        assert_eq!(info.circular_openings, 1);

        assert!(matches!(
            g.parametric_surface_info_ex(-1),
            Err(Error::InvalidArgument {
                parameter: "surface",
                ..
            })
        ));

        let mesh = g.parametric_surface_mesh_data(0)?;
        assert_eq!(mesh.nodes, vec![NodeId(10), NodeId(11)]);
        assert_eq!(mesh.elements, vec![PlateId(50)]);

        let calls = geom.calls()?;
        assert_eq!(calls[0].name, "GetParametricSurfaceInfoEx");
        assert!(matches!(
            calls[0].args.as_deref().and_then(|args| args.first()),
            Some(InvokeArg::In(ComValue::I32(1)))
        ));
        Ok(())
    }
}

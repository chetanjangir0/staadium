//! Read-only `OpenSTAAD` `Geometry` automation wrapper.

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{check_optional_status, query_count, query_presized_i32_list};
use crate::transport::{ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{BeamId, BeamIncidence, NodeId, PlateId, PlateIncidence, Point3};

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
        let node_id = node.into();
        let res = self.inner.invoke(
            "GetNodeCoordinates",
            &[
                InvokeArg::In(ComValue::I32(node_id.get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetNodeCoordinates", 3)?;
        Ok(Point3::new(
            outs[0].as_f64("GetNodeCoordinates")?,
            outs[1].as_f64("GetNodeCoordinates")?,
            outs[2].as_f64("GetNodeCoordinates")?,
        ))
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
}

//! Read-only `OpenSTAAD` `Geometry` automation wrapper.

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{BeamId, BeamIncidence, NodeId, Point3};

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

    fn check_optional_status(value: &ComValue) -> Result<()> {
        if let ComValue::I32(code) = value {
            Error::check_status(*code)?;
        }
        Ok(())
    }

    fn query_count(&self, method: &'static str) -> Result<usize> {
        let res = self.inner.invoke(method, &[])?;
        let count = res.return_value.as_i32(method)?;
        let non_negative = Error::check_status(count)?;
        usize::try_from(non_negative).map_err(|_| Error::TypeMismatch {
            operation: method,
            expected: "non-negative count",
            actual: non_negative.to_string(),
        })
    }

    fn query_id_list(
        &self,
        count_method: &'static str,
        list_method: &'static str,
    ) -> Result<Vec<i32>> {
        let count = self.query_count(count_method)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            list_method,
            &[InvokeArg::OutArray {
                kind: ArrayOutKind::I32,
                len: count,
            }],
        )?;
        Self::check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(list_method, 1)?;
        outs.remove(0).into_i32_array(list_method)
    }

    /// Returns the total number of nodes in the active STAAD model.
    #[doc(alias = "GetNodeCount")]
    pub fn node_count(&self) -> Result<usize> {
        self.query_count("GetNodeCount")
    }

    /// Returns all node identifiers in the active STAAD model.
    #[doc(alias = "GetNodeList")]
    pub fn node_ids(&self) -> Result<Vec<NodeId>> {
        self.query_id_list("GetNodeCount", "GetNodeList")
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
        Self::check_optional_status(&res.return_value)?;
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
        self.query_count("GetMemberCount")
    }

    /// Returns all beam/member identifiers in the active STAAD model.
    #[doc(alias = "GetBeamList")]
    pub fn beam_ids(&self) -> Result<Vec<BeamId>> {
        self.query_id_list("GetMemberCount", "GetBeamList")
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
        Self::check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetMemberIncidence", 2)?;
        Ok(BeamIncidence {
            start: NodeId(outs[0].as_i32("GetMemberIncidence")?),
            end: NodeId(outs[1].as_i32("GetMemberIncidence")?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::error::OpenStaadErrorKind;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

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
}

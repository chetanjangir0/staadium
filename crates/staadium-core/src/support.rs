//! Read-only `OpenSTAAD` `Support` automation wrapper.

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{query_count, query_presized_i32_list, vec_into_fixed};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg};
use crate::types::{NodeId, SupportInfo, SupportType};

/// Wrapper around `OpenSTAAD`'s `Support` COM sub-object (`staad.Support`).
#[derive(Debug, Clone)]
pub struct Support {
    inner: Rc<dyn ComObject>,
}

impl Support {
    /// Creates a [`Support`] wrapper from an acquired `Support` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Returns the total number of supported nodes in the active STAAD model.
    #[doc(alias = "GetSupportCount")]
    pub fn support_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetSupportCount")
    }

    /// Returns all supported node identifiers in the active STAAD model.
    #[doc(alias = "GetSupportNodes")]
    pub fn support_nodes(&self) -> Result<Vec<NodeId>> {
        query_presized_i32_list(&*self.inner, "GetSupportCount", "GetSupportNodes")
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Returns the support classification assigned to `node`.
    #[doc(alias = "GetSupportType")]
    pub fn support_type(&self, node: impl Into<NodeId>) -> Result<SupportType> {
        let res = self.inner.invoke(
            "GetSupportType",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )?;
        let code = Error::check_status(res.return_value.as_i32("GetSupportType")?)?;
        Ok(SupportType::from_code(code))
    }

    /// Returns detailed release flags and spring stiffnesses for `node`,
    /// or `None` if `node` has no support (`stype == 0`).
    #[doc(alias = "GetSupportInformation")]
    pub fn support_information(&self, node: impl Into<NodeId>) -> Result<Option<SupportInfo>> {
        let res = self.inner.invoke(
            "GetSupportInformation",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 6,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        let raw_type = Error::check_status(res.return_value.as_i32("GetSupportInformation")?)?;
        if raw_type == 0 {
            return Ok(None);
        }
        let (_, mut outs) = res.into_out_values("GetSupportInformation", 2)?;
        let releases = vec_into_fixed::<i32, 6>(
            outs.remove(0).into_i32_array("GetSupportInformation")?,
            "GetSupportInformation",
        )?;
        let springs = vec_into_fixed::<f64, 6>(
            outs.remove(0).into_f64_array("GetSupportInformation")?,
            "GetSupportInformation",
        )?;
        Ok(Some(SupportInfo {
            kind: SupportType::from_code(raw_type),
            releases,
            springs,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

    fn setup_staad_with_support(sup_mock: &Rc<MockObject>) -> Result<Staadium> {
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Support",
            Ok(ComValue::Object(Rc::clone(sup_mock) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        Staadium::connect_with(&transport)
    }

    #[test]
    fn queries_support_nodes_and_details() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.push_response(
            "GetSupportCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        sup_mock.set_handler("GetSupportNodes", |args| {
            assert!(matches!(
                args,
                [InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 2
                }]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![1, 2])],
            })
        })?;
        sup_mock.push_response(
            "GetSupportType",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportInformation",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![
                    ComValue::I32Array(vec![0, 0, 0, 0, 0, 0]),
                    ComValue::F64Array(vec![0.0; 6]),
                ],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportInformation",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::I32Array(vec![0; 6]),
                    ComValue::F64Array(vec![0.0; 6]),
                ],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        assert_eq!(sup.support_nodes()?, vec![NodeId(1), NodeId(2)]);
        assert_eq!(sup.support_type(1)?, SupportType::Fixed);
        let info = sup.support_information(1)?;
        assert_eq!(
            info,
            Some(SupportInfo {
                kind: SupportType::Fixed,
                releases: [0; 6],
                springs: [0.0; 6],
            })
        );
        assert_eq!(sup.support_information(99)?, None);
        Ok(())
    }
}

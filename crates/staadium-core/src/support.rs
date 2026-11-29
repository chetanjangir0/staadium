//! Read-only `OpenSTAAD` `Support` automation wrapper.

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, query_count, query_presized_i32_list,
    vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg};
use crate::types::{NodeId, SupportId, SupportInfo, SupportType};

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

    /// Creates a fully fixed support definition and returns its [`SupportId`].
    #[doc(alias = "CreateSupportFixed")]
    pub fn create_support_fixed(&self) -> Result<SupportId> {
        let res = self.inner.invoke("CreateSupportFixed", &[])?;
        let id = Error::check_status(res.return_value.as_i32("CreateSupportFixed")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(SupportId(id))
    }

    /// Creates a pinned support definition and returns its [`SupportId`].
    #[doc(alias = "CreateSupportPinned")]
    pub fn create_support_pinned(&self) -> Result<SupportId> {
        let res = self.inner.invoke("CreateSupportPinned", &[])?;
        let id = Error::check_status(res.return_value.as_i32("CreateSupportPinned")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(SupportId(id))
    }

    /// Creates a fixed-but support with `[FX, FY, FZ, MX, MY, MZ]` release flags
    /// and spring stiffnesses, returning its [`SupportId`].
    #[doc(alias = "CreateSupportFixedBut")]
    pub fn create_support_fixed_but(
        &self,
        releases: [f64; 6],
        springs: [f64; 6],
    ) -> Result<SupportId> {
        let res = self.inner.invoke(
            "CreateSupportFixedBut",
            &[
                InvokeArg::In(ComValue::F64Array(releases.to_vec())),
                InvokeArg::In(ComValue::F64Array(springs.to_vec())),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateSupportFixedBut")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(SupportId(id))
    }

    /// Assigns `support` to one or more `nodes`.
    ///
    /// Note: in `STAAD.Pro 25`, `AssignSupportToNode` with a multi-element `SAFEARRAY`
    /// may only assign the first node; prefer [`Support::assign_support_to_entity_list`]
    /// for batch node assignment.
    #[doc(alias = "AssignSupportToNode")]
    pub fn assign_support_to_nodes(
        &self,
        nodes: &[NodeId],
        support: impl Into<SupportId>,
    ) -> Result<()> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "AssignSupportToNode",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_nodes)),
                InvokeArg::In(ComValue::I32(support.into().get())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Assigns `support` to a list of node/plate entity IDs (`AssignSupportToEntityList`).
    #[doc(alias = "AssignSupportToEntityList")]
    pub fn assign_support_to_entity_list(
        &self,
        support: impl Into<SupportId>,
        entities: &[i32],
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AssignSupportToEntityList",
            &[
                InvokeArg::In(ComValue::I32(support.into().get())),
                InvokeArg::InByRef(ComValue::I32Array(entities.to_vec())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Removes support assignments from `nodes`.
    #[doc(alias = "RemoveSupportFromNode")]
    pub fn remove_support_from_nodes(&self, nodes: &[NodeId]) -> Result<()> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "RemoveSupportFromNode",
            &[InvokeArg::In(ComValue::I32Array(raw_nodes))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Deletes support definition `support` from the model.
    #[doc(alias = "DeleteSupport")]
    pub fn delete_support(&self, support: impl Into<SupportId>) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteSupport",
            &[InvokeArg::In(ComValue::I32(support.into().get()))],
        )?;
        check_truthy_status(&res.return_value)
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

    #[test]
    fn creates_and_assigns_supports() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.push_response(
            "CreateSupportFixed",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "CreateSupportFixedBut",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        sup_mock.set_handler("AssignSupportToNode", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::InByRef(ComValue::I32Array(nodes)),
                    InvokeArg::In(ComValue::I32(1)),
                ] if *nodes == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        sup_mock.push_response(
            "DeleteSupport",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        let fixed = sup.create_support_fixed()?;
        assert_eq!(fixed, SupportId(1));
        let spring = sup.create_support_fixed_but(
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            [100.0, 100.0, 100.0, 0.0, 0.0, 0.0],
        )?;
        assert_eq!(spring, SupportId(2));
        sup.assign_support_to_nodes(&[NodeId(1), NodeId(2)], fixed)?;
        sup_mock.set_handler("AssignSupportToEntityList", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::InByRef(ComValue::I32Array(entities)),
                ] if *entities == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        sup.assign_support_to_entity_list(fixed, &[1, 2])?;
        sup.delete_support(spring)?;
        Ok(())
    }
}

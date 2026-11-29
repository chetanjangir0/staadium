//! Load envelopes, load item classification, and active-case load info queries.

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, checked_i32_len, query_count_with_args,
    vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    ElementLoadInfo, EnvelopeId, Force6, LoadCaseId, LoadItemKind, MemberLoadDirection,
    MemberLoadInfo,
};

use super::Load;

impl Load {
    /// Deletes the load envelope identified by `envelope`.
    #[doc(alias = "DeleteLoadEnvelop")]
    pub fn delete_load_envelope(&self, envelope: impl Into<EnvelopeId>) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteLoadEnvelop",
            &[InvokeArg::In(ComValue::I32(envelope.into().get()))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds `load_cases` to existing load `envelope`.
    #[doc(alias = "AddLoadCasesToEnvelop")]
    pub fn add_load_cases_to_envelope(
        &self,
        envelope: impl Into<EnvelopeId>,
        load_cases: &[LoadCaseId],
    ) -> Result<()> {
        let raw_cases = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "AddLoadCasesToEnvelop",
            &[
                InvokeArg::In(ComValue::I32(envelope.into().get())),
                InvokeArg::In(ComValue::I32Array(raw_cases)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Removes `load_cases` from existing load `envelope`.
    #[doc(alias = "RemoveLoadCasesFromEnvelop")]
    pub fn remove_load_cases_from_envelope(
        &self,
        envelope: impl Into<EnvelopeId>,
        load_cases: &[LoadCaseId],
    ) -> Result<()> {
        let raw_cases = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "RemoveLoadCasesFromEnvelop",
            &[
                InvokeArg::In(ComValue::I32(envelope.into().get())),
                InvokeArg::In(ComValue::I32Array(raw_cases)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Returns the number of load items in `load_case`.
    #[doc(alias = "GetLoadItemsCount")]
    pub fn load_items_count(&self, load_case: impl Into<LoadCaseId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetLoadItemsCount",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )
    }

    /// Returns the classification of the load item at 0-based `item_index` in `load_case`,
    /// or `None` if `OpenSTAAD` returns `0` (not found).
    #[doc(alias = "GetLoadItemType")]
    pub fn load_item_type(
        &self,
        load_case: impl Into<LoadCaseId>,
        item_index: usize,
    ) -> Result<Option<LoadItemKind>> {
        let idx = checked_i32_len(item_index, "item_index")?;
        let res = self.inner.invoke(
            "GetLoadItemType",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(idx)),
            ],
        )?;
        let code = Error::check_status(res.return_value.as_i32("GetLoadItemType")?)?;
        if code == 0 {
            Ok(None)
        } else {
            Ok(Some(LoadItemKind::from_code(code)))
        }
    }

    /// Returns the number of load items of `kind` in the currently active load case.
    #[doc(alias = "GetLoadTypeCount")]
    pub fn load_item_type_count(&self, kind: LoadItemKind) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetLoadTypeCount",
            &[InvokeArg::In(ComValue::I32(kind.as_code()))],
        )
    }

    /// Returns the number of entities assigned to the 0-based `load_index` item of `kind`
    /// in the active load case.
    #[doc(alias = "GetListSizeForLoadType")]
    pub fn load_item_assignment_count(
        &self,
        kind: LoadItemKind,
        load_index: usize,
    ) -> Result<usize> {
        let idx = checked_i32_len(load_index, "load_index")?;
        query_count_with_args(
            &*self.inner,
            "GetListSizeForLoadType",
            &[
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::I32(idx)),
            ],
        )
    }

    /// Returns the entity IDs assigned to the 0-based `load_index` item of `kind`
    /// in the active load case.
    #[doc(alias = "GetAssignmentListForLoadType")]
    pub fn load_item_assignments(&self, kind: LoadItemKind, load_index: usize) -> Result<Vec<i32>> {
        let count = self.load_item_assignment_count(kind, load_index)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let idx = checked_i32_len(load_index, "load_index")?;
        let res = self.inner.invoke(
            "GetAssignmentListForLoadType",
            &[
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        if let ComValue::I32(0) | ComValue::Bool(false) = res.return_value {
            return Ok(Vec::new());
        }
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetAssignmentListForLoadType", 1)?;
        outs.remove(0)
            .into_i32_array("GetAssignmentListForLoadType")
    }

    /// Returns the 6-component nodal force/moment vector for the load item at `load_index`
    /// in the active load case.
    #[doc(alias = "GetNodalLoadInfo")]
    pub fn nodal_load_info(&self, load_index: usize) -> Result<Force6> {
        let idx = checked_i32_len(load_index, "load_index")?;
        let res = self.inner.invoke(
            "GetNodalLoadInfo",
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetNodalLoadInfo", 1)?;
        let vals = vec_into_fixed::<f64, 6>(
            outs.remove(0).into_f64_array("GetNodalLoadInfo")?,
            "GetNodalLoadInfo",
        )?;
        Ok(Force6 {
            fx: vals[0],
            fy: vals[1],
            fz: vals[2],
            mx: vals[3],
            my: vals[4],
            mz: vals[5],
        })
    }

    /// Returns member load parameters for the 0-based `load_index` item in the active load case,
    /// or `None` if `OpenSTAAD` reports `false` / `0`.
    #[doc(alias = "GetMemberLoadInfo")]
    pub fn member_load_info(&self, load_index: usize) -> Result<Option<MemberLoadInfo>> {
        let idx = checked_i32_len(load_index, "load_index")?;
        let res = self.inner.invoke(
            "GetMemberLoadInfo",
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        if matches!(res.return_value, ComValue::Bool(false) | ComValue::I32(0)) {
            return Ok(None);
        }
        let (_, mut outs) = res.into_out_values("GetMemberLoadInfo", 3)?;
        let dir_code = outs.remove(0).as_i32("GetMemberLoadInfo")?;
        let forces = vec_into_fixed::<f64, 3>(
            outs.remove(0).into_f64_array("GetMemberLoadInfo")?,
            "GetMemberLoadInfo",
        )?;
        let distances = vec_into_fixed::<f64, 3>(
            outs.remove(0).into_f64_array("GetMemberLoadInfo")?,
            "GetMemberLoadInfo",
        )?;
        Ok(Some(MemberLoadInfo {
            direction: MemberLoadDirection::try_from_code(dir_code, "GetMemberLoadInfo")?,
            forces,
            distances,
        }))
    }

    /// Returns element pressure load parameters for the 0-based `load_index` item
    /// in the active load case, or `None` if `OpenSTAAD` reports `false` / `0`.
    ///
    /// Note: `OpenSTAAD`'s `GetElementLoadInfo` returns 0-based direction codes (`0..=8`).
    #[doc(alias = "GetElementLoadInfo")]
    pub fn element_load_info(&self, load_index: usize) -> Result<Option<ElementLoadInfo>> {
        let idx = checked_i32_len(load_index, "load_index")?;
        let res = self.inner.invoke(
            "GetElementLoadInfo",
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 4,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 4,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        if matches!(res.return_value, ComValue::Bool(false) | ComValue::I32(0)) {
            return Ok(None);
        }
        let (_, mut outs) = res.into_out_values("GetElementLoadInfo", 3)?;
        let dir_code = outs.remove(0).as_i32("GetElementLoadInfo")?;
        let pressures = vec_into_fixed::<f64, 4>(
            outs.remove(0).into_f64_array("GetElementLoadInfo")?,
            "GetElementLoadInfo",
        )?;
        let coordinates = vec_into_fixed::<f64, 4>(
            outs.remove(0).into_f64_array("GetElementLoadInfo")?,
            "GetElementLoadInfo",
        )?;
        Ok(Some(ElementLoadInfo {
            direction: MemberLoadDirection::try_from_zero_based_code(
                dir_code,
                "GetElementLoadInfo",
            )?,
            pressures,
            coordinates,
        }))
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
    fn manages_envelopes_and_load_item_types() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "AddLoadCasesToEnvelop",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "RemoveLoadCasesFromEnvelop",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "DeleteLoadEnvelop",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetLoadItemsCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetLoadItemType",
            Ok(InvokeResult {
                return_value: ComValue::I32(3210),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetLoadItemType",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.add_load_cases_to_envelope(1, &[LoadCaseId(1), LoadCaseId(2)])?;
        load.remove_load_cases_from_envelope(1, &[LoadCaseId(2)])?;
        load.delete_load_envelope(1)?;
        assert_eq!(load.load_items_count(1)?, 2);
        assert_eq!(load.load_item_type(1, 0)?, Some(LoadItemKind::UniformForce));
        assert_eq!(load.load_item_type(1, 99)?, None);
        Ok(())
    }

    #[test]
    fn queries_load_item_assignments_and_info() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "GetListSizeForLoadType",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetAssignmentListForLoadType",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![10, 11])],
            }),
        )?;
        load_mock.push_response(
            "GetNodalLoadInfo",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::F64Array(vec![1.0, -5.0, 0.0, 0.0, 0.0, 2.0])],
            }),
        )?;
        load_mock.push_response(
            "GetMemberLoadInfo",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::I32(5),
                    ComValue::F64Array(vec![-10.0, 0.0, 0.0]),
                    ComValue::F64Array(vec![0.0, 4.0, 0.0]),
                ],
            }),
        )?;
        load_mock.push_response(
            "GetElementLoadInfo",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32(2),
                    ComValue::F64Array(vec![-4.5, 0.0, 0.0, 0.0]),
                    ComValue::F64Array(vec![0.0, 0.0, 1.0, 1.0]),
                ],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        assert_eq!(
            load.load_item_assignments(LoadItemKind::UniformForce, 0)?,
            vec![10, 11]
        );
        assert_eq!(
            load.nodal_load_info(0)?,
            Force6 {
                fx: 1.0,
                fy: -5.0,
                fz: 0.0,
                mx: 0.0,
                my: 0.0,
                mz: 2.0,
            }
        );
        assert_eq!(
            load.member_load_info(0)?,
            Some(MemberLoadInfo {
                direction: MemberLoadDirection::GlobalY,
                forces: [-10.0, 0.0, 0.0],
                distances: [0.0, 4.0, 0.0],
            })
        );
        assert_eq!(
            load.element_load_info(0)?,
            Some(ElementLoadInfo {
                direction: MemberLoadDirection::LocalZ,
                pressures: [-4.5, 0.0, 0.0, 0.0],
                coordinates: [0.0, 0.0, 1.0, 1.0],
            })
        );
        Ok(())
    }
}

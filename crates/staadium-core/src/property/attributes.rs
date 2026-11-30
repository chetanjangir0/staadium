//! Member/plate custom attribute creation, assignment, removal, and queries.

use crate::error::Result;
use crate::helpers::{checked_i32_len, query_count, query_count_with_args};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{BeamId, MemberAttribute};

use super::Property;

impl Property {
    /// Creates a member attribute with `name` and string `value`.
    #[doc(alias = "CreateMemberAttribute")]
    pub fn create_member_attribute(&self, name: &str, value: &str) -> Result<()> {
        self.invoke_zero_or_truthy(
            "CreateMemberAttribute",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::String(value.to_string())),
            ],
        )
    }

    /// Assigns member attribute `(name, value)` to one or more `beams`.
    #[doc(alias = "AssignMemberAttribute")]
    pub fn assign_member_attribute(&self, name: &str, value: &str, beams: &[BeamId]) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_zero_or_truthy(
            "AssignMemberAttribute",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::String(value.to_string())),
                InvokeArg::InByRef(ComValue::I32Array(raw_beams)),
            ],
        )
    }

    /// Deletes the member attribute `(name, value)` from the model.
    #[doc(alias = "DeleteMemberAttribute")]
    pub fn delete_member_attribute(&self, name: &str, value: &str) -> Result<()> {
        self.invoke_zero_or_truthy(
            "DeleteMemberAttribute",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::String(value.to_string())),
            ],
        )
    }

    /// Removes the attribute `(name, value)` from `beams`.
    #[doc(alias = "RemoveAttribute")]
    pub fn remove_attribute(&self, name: &str, value: &str, beams: &[BeamId]) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_zero_or_truthy(
            "RemoveAttribute",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::String(value.to_string())),
                InvokeArg::InByRef(ComValue::I32Array(raw_beams)),
            ],
        )
    }

    /// Returns the number of members matching attribute `(name, value)`.
    #[doc(alias = "GetMemberCountByAttribute")]
    pub fn member_count_by_attribute(&self, name: &str, value: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetMemberCountByAttribute",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::String(value.to_string())),
            ],
        )
    }

    /// Returns the IDs of all members matching attribute `(name, value)`.
    #[doc(alias = "GetMemberListByAttribute")]
    pub fn member_ids_by_attribute(&self, name: &str, value: &str) -> Result<Vec<BeamId>> {
        self.query_count_backed_beam_list(
            "GetMemberCountByAttribute",
            "GetMemberListByAttribute",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::String(value.to_string())),
            ],
            false,
        )
    }

    /// Returns the number of attributes assigned to beam or plate `entity_id`.
    #[doc(alias = "GetAssignedAttributeCount")]
    pub fn assigned_attribute_count(&self, entity_id: i32) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetAssignedAttributeCount",
            &[InvokeArg::In(ComValue::I32(entity_id))],
        )
    }

    /// Returns the assigned attribute `(name, value)` at `attribute_index`.
    #[doc(alias = "GetAssignedAttributeByIndex")]
    pub fn assigned_attribute_by_index(&self, attribute_index: usize) -> Result<MemberAttribute> {
        let index = checked_i32_len(attribute_index, "attribute_index")?;
        let res = self.inner.invoke(
            "GetAssignedAttributeByIndex",
            &[
                InvokeArg::In(ComValue::I32(index)),
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::OutScalar(ScalarOutKind::String),
            ],
        )?;
        Self::check_zero_or_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetAssignedAttributeByIndex", 2)?;
        let value = outs.remove(1).into_string("GetAssignedAttributeByIndex")?;
        let name = outs.remove(0).into_string("GetAssignedAttributeByIndex")?;
        Ok(MemberAttribute { name, value })
    }

    /// Returns the total number of member attributes defined in the model.
    #[doc(alias = "GetMemberAttributeCount")]
    pub fn member_attribute_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetMemberAttributeCount")
    }

    /// Returns all member attributes defined in the model as `(name, value)` pairs.
    #[doc(alias = "GetMemberAttributeList")]
    pub fn member_attributes(&self) -> Result<Vec<MemberAttribute>> {
        let count = query_count(&*self.inner, "GetMemberAttributeCount")?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetMemberAttributeList",
            &[
                InvokeArg::OutArray {
                    kind: ArrayOutKind::String,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::String,
                    len: count,
                },
            ],
        )?;
        Self::check_zero_or_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetMemberAttributeList", 2)?;
        let values = outs.remove(1).into_string_array("GetMemberAttributeList")?;
        let names = outs.remove(0).into_string_array("GetMemberAttributeList")?;
        Ok(names
            .into_iter()
            .zip(values)
            .map(|(name, value)| MemberAttribute { name, value })
            .collect())
    }

    /// Returns the count of members matching the attribute at `index`.
    #[doc(alias = "GetMemberCountByAttributeIndex")]
    pub fn member_count_by_attribute_index(&self, index: usize) -> Result<usize> {
        let idx = checked_i32_len(index, "index")?;
        query_count_with_args(
            &*self.inner,
            "GetMemberCountByAttributeIndex",
            &[InvokeArg::In(ComValue::I32(idx))],
        )
    }

    /// Returns the IDs of all members matching the attribute at `index`.
    #[doc(alias = "GetMemberListByAttributeIndex")]
    pub fn member_ids_by_attribute_index(&self, index: usize) -> Result<Vec<BeamId>> {
        let idx = checked_i32_len(index, "index")?;
        self.query_count_backed_beam_list(
            "GetMemberCountByAttributeIndex",
            "GetMemberListByAttributeIndex",
            &[InvokeArg::In(ComValue::I32(idx))],
            false,
        )
    }
}

//! `OpenSTAAD` `Design` automation wrapper (`staad.Design`).

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::check_optional_status;
use crate::transport::{ComObject, ComValue, InvokeArg};
use crate::types::{
    BeamId, DesignBriefId, DesignCommand, DesignParameterValue, MemberDesignParameter,
};

/// Wrapper around `OpenSTAAD`'s `Design` COM sub-object (`staad.Design`).
#[derive(Debug, Clone)]
pub struct Design {
    inner: Rc<dyn ComObject>,
}

impl Design {
    /// Creates a [`Design`] wrapper from an acquired `Design` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Creates a new design brief with `design_code` and returns its [`DesignBriefId`].
    #[doc(alias = "CreateDesignBrief")]
    pub fn create_design_brief(&self, design_code: i32) -> Result<DesignBriefId> {
        let res = self.inner.invoke(
            "CreateDesignBrief",
            &[InvokeArg::In(ComValue::I32(design_code))],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateDesignBrief")?)?;
        Ok(DesignBriefId(id))
    }

    /// Returns the design code index associated with `brief`.
    #[doc(alias = "GetDesignBriefCode")]
    pub fn design_brief_code(&self, brief: impl Into<DesignBriefId>) -> Result<i32> {
        let res = self.inner.invoke(
            "GetDesignBriefCode",
            &[InvokeArg::In(ComValue::I32(brief.into().get()))],
        )?;
        Error::check_status(res.return_value.as_i32("GetDesignBriefCode")?)
    }

    /// Assigns a design parameter `(param, value)` under `brief` to `members`.
    #[doc(alias = "AssignDesignParameter")]
    pub fn assign_design_parameter(
        &self,
        brief: impl Into<DesignBriefId>,
        param: &str,
        value: &str,
        members: &[BeamId],
    ) -> Result<()> {
        let raw_members: Vec<i32> = members.iter().map(|m| m.get()).collect();
        let res = self.inner.invoke(
            "AssignDesignParameter",
            &[
                InvokeArg::In(ComValue::I32(brief.into().get())),
                InvokeArg::In(ComValue::String(param.to_string())),
                InvokeArg::In(ComValue::String(value.to_string())),
                InvokeArg::InByRef(ComValue::I32Array(raw_members)),
            ],
        )?;
        check_design_assignment_status(&res.return_value, "AssignDesignParameter")
    }

    /// Assigns a design command instruction under `brief` to `members` (empty slice targets all/global).
    #[doc(alias = "AssignDesignCommand")]
    pub fn assign_design_command(
        &self,
        brief: impl Into<DesignBriefId>,
        command: DesignCommand<'_>,
        members: &[BeamId],
    ) -> Result<()> {
        let (cmd_name, cmd_value) = command.as_parts();
        let raw_members: Vec<i32> = members.iter().map(|m| m.get()).collect();
        let members_arg = if raw_members.is_empty() {
            InvokeArg::In(ComValue::I32Array(Vec::new()))
        } else {
            InvokeArg::InByRef(ComValue::I32Array(raw_members))
        };
        let res = self.inner.invoke(
            "AssignDesignCommand",
            &[
                InvokeArg::In(ComValue::I32(brief.into().get())),
                InvokeArg::In(ComValue::String(cmd_name.to_string())),
                InvokeArg::In(ComValue::String(cmd_value.to_string())),
                members_arg,
            ],
        )?;
        check_design_assignment_status(&res.return_value, "AssignDesignCommand")
    }

    /// Assigns physical/analytical `members` to a named design group under `brief`.
    #[doc(alias = "AssignDesignGroup")]
    pub fn assign_design_group(
        &self,
        brief: impl Into<DesignBriefId>,
        group_name: &str,
        group_value: &str,
        same_as_member: impl Into<BeamId>,
        members: &[BeamId],
    ) -> Result<()> {
        let raw_members: Vec<i32> = members.iter().map(|m| m.get()).collect();
        let res = self.inner.invoke(
            "AssignDesignGroup",
            &[
                InvokeArg::In(ComValue::I32(brief.into().get())),
                InvokeArg::In(ComValue::String(group_name.to_string())),
                InvokeArg::In(ComValue::String(group_value.to_string())),
                InvokeArg::In(ComValue::I32(same_as_member.into().get())),
                InvokeArg::InByRef(ComValue::I32Array(raw_members)),
            ],
        )?;
        check_design_assignment_status(&res.return_value, "AssignDesignGroup")
    }

    /// Queries the steel/member design parameters populated into `StaadPro.MembSteelDgnParams`.
    #[doc(alias = "GetMemberDesignParameters")]
    pub fn member_design_parameters(
        &self,
        brief: impl Into<DesignBriefId>,
        member: impl Into<BeamId>,
    ) -> Result<Vec<MemberDesignParameter>> {
        let params_obj = self.inner.create_object("StaadPro.MembSteelDgnParams")?;
        let res = self.inner.invoke(
            "GetMemberDesignParameters",
            &[
                InvokeArg::In(ComValue::I32(brief.into().get())),
                InvokeArg::In(ComValue::I32(member.into().get())),
                InvokeArg::In(ComValue::Object(Rc::clone(&params_obj))),
            ],
        )?;
        check_optional_status(&res.return_value)?;

        let raw_count = params_obj.get_property("Count")?;
        let count_i32 = Error::check_status(raw_count.as_i32("MembSteelDgnParams::Count")?)?;
        let count = usize::try_from(count_i32).unwrap_or(0);
        if count == 0 {
            return Ok(Vec::new());
        }

        let names = read_param_column(&*params_obj, "Name", count);
        let values = read_param_column(&*params_obj, "Value", count);
        let units = read_param_column(&*params_obj, "Unit", count);
        let descriptions = read_param_column(&*params_obj, "Description", count);
        let defaults = read_param_column(&*params_obj, "Default", count);

        let mut out = Vec::new();
        for (idx, maybe_name) in names.into_iter().enumerate() {
            let Some(name_val) = maybe_name else {
                continue;
            };
            let Some(name) = com_value_to_opt_string(name_val) else {
                continue;
            };
            if name.trim().is_empty() {
                continue;
            }
            out.push(MemberDesignParameter {
                name,
                value: values
                    .get(idx)
                    .cloned()
                    .flatten()
                    .and_then(com_value_to_param_value),
                unit: units
                    .get(idx)
                    .cloned()
                    .flatten()
                    .and_then(com_value_to_opt_string),
                description: descriptions
                    .get(idx)
                    .cloned()
                    .flatten()
                    .and_then(com_value_to_opt_string),
                default: defaults
                    .get(idx)
                    .cloned()
                    .flatten()
                    .and_then(com_value_to_param_value),
            });
        }
        Ok(out)
    }
}

fn check_design_assignment_status(value: &ComValue, operation: &'static str) -> Result<()> {
    match value {
        ComValue::I32(code) if *code < 0 => Err(Error::from_openstaad_code(*code)),
        ComValue::Bool(false) => Err(Error::from_openstaad_code(-1)),
        ComValue::I32(_) | ComValue::Bool(true) | ComValue::Empty => Ok(()),
        other => Err(Error::TypeMismatch {
            operation,
            expected: "status I32 or Bool",
            actual: other.kind_name().to_string(),
        }),
    }
}

fn read_param_column(
    obj: &dyn ComObject,
    prop: &'static str,
    count: usize,
) -> Vec<Option<ComValue>> {
    if let Ok(val) = obj.get_property(prop) {
        match val {
            ComValue::VariantArray(items) => return items.into_iter().map(Some).collect(),
            ComValue::StringArray(items) => {
                return items
                    .into_iter()
                    .map(|s| Some(ComValue::String(s)))
                    .collect();
            }
            ComValue::I32Array(items) => {
                return items.into_iter().map(|n| Some(ComValue::I32(n))).collect();
            }
            ComValue::F64Array(items) => {
                return items.into_iter().map(|f| Some(ComValue::F64(f))).collect();
            }
            ComValue::Bool(_) | ComValue::I32(_) | ComValue::F64(_) | ComValue::String(_)
                if count == 1 =>
            {
                return vec![Some(val)];
            }
            _ => {}
        }
    }

    let mut cols = Vec::with_capacity(count);
    for idx in 0..count {
        let idx_i32 = i32::try_from(idx).unwrap_or(i32::MAX);
        match obj.get_property_with_args(prop, &[InvokeArg::In(ComValue::I32(idx_i32))]) {
            Ok(val) => cols.push(Some(val)),
            Err(_) => cols.push(None),
        }
    }
    cols
}

fn com_value_to_opt_string(val: ComValue) -> Option<String> {
    match val {
        ComValue::String(s) if !s.is_empty() => Some(s),
        ComValue::I32(n) => Some(n.to_string()),
        ComValue::I64(n) => Some(n.to_string()),
        ComValue::F64(f) => Some(f.to_string()),
        ComValue::Bool(b) => Some(b.to_string()),
        ComValue::Empty
        | ComValue::String(_)
        | ComValue::I32Array(_)
        | ComValue::F64Array(_)
        | ComValue::F64Array2D { .. }
        | ComValue::StringArray(_)
        | ComValue::VariantArray(_)
        | ComValue::Object(_) => None,
    }
}

fn com_value_to_param_value(val: ComValue) -> Option<DesignParameterValue> {
    match val {
        ComValue::String(s) => Some(DesignParameterValue::Text(s)),
        ComValue::I32(n) => Some(DesignParameterValue::Integer(n)),
        ComValue::I64(n) => i32::try_from(n).ok().map(DesignParameterValue::Integer),
        ComValue::F64(f) => Some(DesignParameterValue::Float(f)),
        ComValue::Bool(b) => Some(DesignParameterValue::Bool(b)),
        ComValue::Empty
        | ComValue::I32Array(_)
        | ComValue::F64Array(_)
        | ComValue::F64Array2D { .. }
        | ComValue::StringArray(_)
        | ComValue::VariantArray(_)
        | ComValue::Object(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;
    use crate::types::GroupOptimizeBy;

    fn connect_design_mock() -> Result<(Rc<MockObject>, Design)> {
        let design_mock = MockObject::new("OSDesign");
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Design",
            Ok(ComValue::Object(
                Rc::clone(&design_mock) as Rc<dyn ComObject>
            )),
        )?;
        let transport = MockTransport::with_root(root);
        let staad = Staadium::connect_with(&transport)?;
        Ok((design_mock, staad.design()?))
    }

    #[test]
    fn creates_briefs_and_assigns_design_commands_and_groups() -> Result<()> {
        let (design_mock, design) = connect_design_mock()?;
        design_mock.push_response(
            "CreateDesignBrief",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        design_mock.push_response(
            "GetDesignBriefCode",
            Ok(InvokeResult {
                return_value: ComValue::I32(1011),
                out_values: vec![],
            }),
        )?;
        design_mock.set_handler("AssignDesignParameter", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::String(p)),
                    InvokeArg::In(ComValue::String(v)),
                    InvokeArg::InByRef(ComValue::I32Array(members)),
                ] if p == "BEAM" && v == "1" && *members == [1, 3]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            })
        })?;
        design_mock.push_response(
            "AssignDesignCommand",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        design_mock.push_response(
            "AssignDesignCommand",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        design_mock.set_handler("AssignDesignGroup", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::String(name)),
                    InvokeArg::In(ComValue::String(val)),
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::InByRef(ComValue::I32Array(members)),
                ] if name == "scSteelGroup" && val == "Ax" && *members == [1, 3]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            })
        })?;

        let brief = design.create_design_brief(1011)?;
        assert_eq!(brief, DesignBriefId(1));
        assert_eq!(design.design_brief_code(brief)?, 1011);

        design.assign_design_parameter(brief, "BEAM", "1", &[BeamId(1), BeamId(3)])?;
        design.assign_design_command(
            brief,
            DesignCommand::Group(GroupOptimizeBy::Ax),
            &[BeamId(1), BeamId(3)],
        )?;
        design.assign_design_command(brief, DesignCommand::TakeOff, &[])?;
        design.assign_design_group(
            brief,
            "scSteelGroup",
            "Ax",
            BeamId(2),
            &[BeamId(1), BeamId(3)],
        )?;
        Ok(())
    }

    #[test]
    fn reads_member_design_parameters_from_array_columns() -> Result<()> {
        let (design_mock, design) = connect_design_mock()?;
        let params_obj = MockObject::new("MembSteelDgnParams");
        params_obj.set_property("Count", Ok(ComValue::I32(2)))?;
        params_obj.set_property(
            "Name",
            Ok(ComValue::StringArray(vec![
                "FYLD".to_string(),
                "BEAM".to_string(),
            ])),
        )?;
        params_obj.set_property(
            "Value",
            Ok(ComValue::VariantArray(vec![
                ComValue::F64(250.0),
                ComValue::I32(1),
            ])),
        )?;
        params_obj.set_property(
            "Unit",
            Ok(ComValue::StringArray(vec![
                "MPa".to_string(),
                String::new(),
            ])),
        )?;
        params_obj.set_property(
            "Description",
            Ok(ComValue::StringArray(vec![
                "Yield strength".to_string(),
                "Beam design option".to_string(),
            ])),
        )?;
        params_obj.set_property(
            "Default",
            Ok(ComValue::VariantArray(vec![
                ComValue::F64(250.0),
                ComValue::I32(0),
            ])),
        )?;
        design_mock.set_creatable_object("StaadPro.MembSteelDgnParams", Ok(params_obj))?;
        design_mock.set_handler("GetMemberDesignParameters", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(5)),
                    InvokeArg::In(ComValue::Object(_)),
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            })
        })?;

        let params = design.member_design_parameters(1, 5)?;
        assert_eq!(params.len(), 2);
        assert_eq!(params[0].name, "FYLD");
        assert_eq!(params[0].value, Some(DesignParameterValue::Float(250.0)));
        assert_eq!(params[0].unit.as_deref(), Some("MPa"));
        assert_eq!(params[1].name, "BEAM");
        assert_eq!(params[1].value, Some(DesignParameterValue::Integer(1)));
        assert_eq!(params[1].unit, None);
        assert_eq!(params[1].default, Some(DesignParameterValue::Integer(0)));
        Ok(())
    }

    #[test]
    fn reads_member_design_parameters_via_indexed_properties() -> Result<()> {
        let (design_mock, design) = connect_design_mock()?;
        let params_obj = MockObject::new("MembSteelDgnParamsIndexed");
        params_obj.set_property("Count", Ok(ComValue::I32(1)))?;
        params_obj.set_indexed_property("Name", |args| {
            assert!(matches!(args, [InvokeArg::In(ComValue::I32(0))]));
            Ok(ComValue::String("TRACK".to_string()))
        })?;
        params_obj.set_indexed_property("Value", |_| Ok(ComValue::I32(2)))?;
        params_obj.set_indexed_property("Unit", |_| Ok(ComValue::Empty))?;
        params_obj.set_indexed_property("Description", |_| {
            Ok(ComValue::String("Output print detail".to_string()))
        })?;
        params_obj.set_indexed_property("Default", |_| Ok(ComValue::I32(0)))?;

        design_mock.set_creatable_object("StaadPro.MembSteelDgnParams", Ok(params_obj))?;
        design_mock.push_response(
            "GetMemberDesignParameters",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let params = design.member_design_parameters(1, 2)?;
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].name, "TRACK");
        assert_eq!(params[0].value, Some(DesignParameterValue::Integer(2)));
        assert_eq!(params[0].default, Some(DesignParameterValue::Integer(0)));
        Ok(())
    }
}

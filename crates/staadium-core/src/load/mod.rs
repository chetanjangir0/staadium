//! `OpenSTAAD` `Load` automation wrapper.
//!
//! Fixes upstream `openstaadpy` bugs documented in `UPSTREAM_BUGS.md`.

mod cases;
mod element_floor;
mod envelopes_queries;
mod nodal_member;
mod response_spectrum;
mod wind_seismic;

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, query_count, query_presized_i32_list,
};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, EnvelopeDetails, EnvelopeId, EnvelopeType, Force6, GlobalAxis, LoadCaseId, LoadType,
    MemberLoadDirection, NodeId, PlateId,
};

/// Wrapper around `OpenSTAAD`'s `Load` COM sub-object (`staad.Load`).
#[derive(Debug, Clone)]
pub struct Load {
    inner: Rc<dyn ComObject>,
}

impl Load {
    /// Creates a [`Load`] wrapper from an acquired `Load` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Returns the total number of primary load cases in the model.
    #[doc(alias = "GetPrimaryLoadCaseCount")]
    pub fn primary_load_case_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetPrimaryLoadCaseCount")
    }

    /// Returns all primary load case numbers in the model.
    #[doc(alias = "GetPrimaryLoadCaseNumbers")]
    pub fn primary_load_case_numbers(&self) -> Result<Vec<LoadCaseId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetPrimaryLoadCaseCount",
            "GetPrimaryLoadCaseNumbers",
        )
        .map(|ids| ids.into_iter().map(LoadCaseId).collect())
    }

    /// Returns the total number of load combination cases in the model.
    #[doc(alias = "GetLoadCombinationCaseCount")]
    pub fn load_combination_case_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetLoadCombinationCaseCount")
    }

    /// Returns all load combination case numbers in the model.
    #[doc(alias = "GetLoadCombinationCaseNumbers")]
    pub fn load_combination_case_numbers(&self) -> Result<Vec<LoadCaseId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetLoadCombinationCaseCount",
            "GetLoadCombinationCaseNumbers",
        )
        .map(|ids| ids.into_iter().map(LoadCaseId).collect())
    }

    /// Returns the title of `load_case` (pass `LoadCaseId(0)` for the active load case),
    /// or `None` if `OpenSTAAD` reports `"NONE"` or an empty title.
    #[doc(alias = "GetLoadCaseTitle")]
    pub fn load_case_title(&self, load_case: impl Into<LoadCaseId>) -> Result<Option<String>> {
        let id = load_case.into();
        let res = self.inner.invoke(
            "GetLoadCaseTitle",
            &[InvokeArg::In(ComValue::I32(id.get()))],
        )?;
        let title = res.return_value.into_string("GetLoadCaseTitle")?;
        if title.is_empty() || title == "NONE" {
            Ok(None)
        } else {
            Ok(Some(title))
        }
    }

    /// Returns the primary load case category for `load_case`
    /// (pass `LoadCaseId(0)` for the active load case).
    #[doc(alias = "GetLoadType")]
    pub fn load_type(&self, load_case: impl Into<LoadCaseId>) -> Result<LoadType> {
        let id = load_case.into();
        let res = self
            .inner
            .invoke("GetLoadType", &[InvokeArg::In(ComValue::I32(id.get()))])?;
        let code = Error::check_status(res.return_value.as_i32("GetLoadType")?)?;
        Ok(LoadType::from_code(code))
    }

    /// Returns the total number of load envelopes defined in the model.
    #[doc(alias = "GetEnvelopeCount")]
    pub fn envelope_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetEnvelopeCount")
    }

    /// Returns all load envelope IDs defined in the model.
    ///
    /// Unlike `openstaadpy` (which erroneously returned the COM status integer),
    /// this returns the filled envelope ID array from `OpenSTAAD`.
    #[doc(alias = "GetEnvelopeIDs")]
    pub fn envelope_ids(&self) -> Result<Vec<EnvelopeId>> {
        query_presized_i32_list(&*self.inner, "GetEnvelopeCount", "GetEnvelopeIDs")
            .map(|ids| ids.into_iter().map(EnvelopeId).collect())
    }

    /// Returns the envelope type and member load-case count for `envelope`.
    #[doc(alias = "GetLoadEnvelopeDetails")]
    pub fn load_envelope_details(
        &self,
        envelope: impl Into<EnvelopeId>,
    ) -> Result<EnvelopeDetails> {
        let env_id = envelope.into();
        let res = self.inner.invoke(
            "GetLoadEnvelopeDetails",
            &[
                InvokeArg::In(ComValue::I32(env_id.get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetLoadEnvelopeDetails", 2)?;
        let raw_type = outs[0].as_i32("GetLoadEnvelopeDetails")?;
        let raw_count = outs[1].as_i32("GetLoadEnvelopeDetails")?;
        let count =
            usize::try_from(Error::check_status(raw_count)?).map_err(|_| Error::TypeMismatch {
                operation: "GetLoadEnvelopeDetails",
                expected: "non-negative envelope load count",
                actual: raw_count.to_string(),
            })?;
        Ok(EnvelopeDetails {
            kind: EnvelopeType::from_code(raw_type),
            case_count: count,
        })
    }

    /// Returns all load case IDs referenced by `envelope`.
    ///
    /// Unlike `openstaadpy` (which erroneously passed `retval` to `list(...)`),
    /// this reads the filled `SAFEARRAY` populated by `GetLoadListfromLoadEnvelope`.
    #[doc(alias = "GetLoadListfromLoadEnvelope")]
    pub fn envelope_load_cases(&self, envelope: impl Into<EnvelopeId>) -> Result<Vec<LoadCaseId>> {
        let env_id = envelope.into();
        let details = self.load_envelope_details(env_id)?;
        if details.case_count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetLoadListfromLoadEnvelope",
            &[
                InvokeArg::In(ComValue::I32(env_id.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: details.case_count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetLoadListfromLoadEnvelope", 1)?;
        let raw_ids = outs
            .remove(0)
            .into_i32_array("GetLoadListfromLoadEnvelope")?;
        Ok(raw_ids.into_iter().map(LoadCaseId).collect())
    }

    /// Creates a new primary load case with `title` and returns its [`LoadCaseId`].
    #[doc(alias = "CreateNewPrimaryLoad")]
    pub fn create_primary_load(&self, title: &str) -> Result<LoadCaseId> {
        let res = self.inner.invoke(
            "CreateNewPrimaryLoad",
            &[InvokeArg::In(ComValue::String(title.to_string()))],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateNewPrimaryLoad")?)?;
        Ok(LoadCaseId(id))
    }

    /// Creates a new load combination case with `title` and explicit `combo_id`.
    #[doc(alias = "CreateNewLoadCombination")]
    pub fn create_load_combination(
        &self,
        title: &str,
        combo_id: impl Into<LoadCaseId>,
    ) -> Result<LoadCaseId> {
        let res = self.inner.invoke(
            "CreateNewLoadCombination",
            &[
                InvokeArg::In(ComValue::String(title.to_string())),
                InvokeArg::In(ComValue::I32(combo_id.into().get())),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateNewLoadCombination")?)?;
        Ok(LoadCaseId(id))
    }

    /// Activates `load_case` so subsequent `add_*` calls target it.
    #[doc(alias = "SetLoadActive")]
    pub fn set_load_active(&self, load_case: impl Into<LoadCaseId>) -> Result<()> {
        let res = self.inner.invoke(
            "SetLoadActive",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds self-weight along `direction` with multiplier `factor` to the active load case.
    #[doc(alias = "AddSelfWeightInXYZ")]
    pub fn add_self_weight(&self, direction: GlobalAxis, factor: f64) -> Result<()> {
        let res = self.inner.invoke(
            "AddSelfWeightInXYZ",
            &[
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(factor)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a joint/nodal load `(fx, fy, fz, mx, my, mz)` to `nodes` in the active load case.
    #[doc(alias = "AddNodalLoad")]
    pub fn add_nodal_load(&self, nodes: &[NodeId], load: Force6) -> Result<()> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "AddNodalLoad",
            &[
                InvokeArg::In(ComValue::I32Array(raw_nodes)),
                InvokeArg::In(ComValue::F64(load.fx)),
                InvokeArg::In(ComValue::F64(load.fy)),
                InvokeArg::In(ComValue::F64(load.fz)),
                InvokeArg::In(ComValue::F64(load.mx)),
                InvokeArg::In(ComValue::F64(load.my)),
                InvokeArg::In(ComValue::F64(load.mz)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a uniformly distributed force to `beams` in the active load case.
    #[doc(alias = "AddMemberUniformForce")]
    pub fn add_member_uniform_force(
        &self,
        beams: &[BeamId],
        direction: MemberLoadDirection,
        force: f64,
        d1: f64,
        d2: f64,
        d3: f64,
    ) -> Result<()> {
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "AddMemberUniformForce",
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(force)),
                InvokeArg::In(ComValue::F64(d1)),
                InvokeArg::In(ComValue::F64(d2)),
                InvokeArg::In(ComValue::F64(d3)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds `load_case` with `factor` to combination `combo`.
    #[doc(alias = "AddLoadAndFactorToCombination")]
    pub fn add_load_and_factor_to_combination(
        &self,
        combo: impl Into<LoadCaseId>,
        load_case: impl Into<LoadCaseId>,
        factor: f64,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AddLoadAndFactorToCombination",
            &[
                InvokeArg::In(ComValue::I32(combo.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::F64(factor)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Creates a load envelope with `envelope` ID, `kind`, and member `load_cases`.
    #[doc(alias = "CreateLoadEnvelop")]
    pub fn create_load_envelope(
        &self,
        envelope: impl Into<EnvelopeId>,
        kind: EnvelopeType,
        load_cases: &[LoadCaseId],
    ) -> Result<()> {
        let raw_cases = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "CreateLoadEnvelop",
            &[
                InvokeArg::In(ComValue::I32(envelope.into().get())),
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::I32Array(raw_cases)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    pub(super) fn raw_node_ids(nodes: &[NodeId]) -> Vec<i32> {
        nodes.iter().map(|n| n.get()).collect()
    }

    pub(super) fn raw_beam_ids(beams: &[BeamId]) -> Vec<i32> {
        beams.iter().map(|b| b.get()).collect()
    }

    pub(super) fn raw_plate_ids(plates: &[PlateId]) -> Vec<i32> {
        plates.iter().map(|p| p.get()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::error::OpenStaadErrorKind;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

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
    fn reads_primary_and_combination_load_cases() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "GetPrimaryLoadCaseCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetPrimaryLoadCaseNumbers", |args| {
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
        load_mock.push_response(
            "GetLoadCombinationCaseCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetLoadCombinationCaseNumbers", |args| {
            assert!(matches!(
                args,
                [InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 1
                }]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![101])],
            })
        })?;
        load_mock.push_response(
            "GetLoadCaseTitle",
            Ok(InvokeResult {
                return_value: ComValue::String("DEAD LOAD".to_string()),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetLoadCaseTitle",
            Ok(InvokeResult {
                return_value: ComValue::String("NONE".to_string()),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetLoadType",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        assert_eq!(
            load.primary_load_case_numbers()?,
            vec![LoadCaseId(1), LoadCaseId(2)]
        );
        assert_eq!(load.load_combination_case_numbers()?, vec![LoadCaseId(101)]);
        assert_eq!(load.load_case_title(1)?, Some("DEAD LOAD".to_string()));
        assert_eq!(load.load_case_title(999)?, None);
        assert_eq!(load.load_type(1)?, LoadType::Dead);
        Ok(())
    }

    #[test]
    fn envelope_ids_and_load_cases_return_filled_arrays_not_status_code() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "GetEnvelopeCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetEnvelopeIDs", |args| {
            assert!(matches!(
                args,
                [InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 2
                }]
            ));
            // Upstream COM returns status code `1` while filling the SAFEARRAY out-arg.
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![1, 2])],
            })
        })?;
        load_mock.push_response(
            "GetLoadEnvelopeDetails",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32(5), ComValue::I32(3)],
            }),
        )?;
        load_mock.set_handler("GetLoadListfromLoadEnvelope", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 3
                    }
                ]
            ));
            // Upstream COM returns status code `1` while filling the SAFEARRAY out-arg.
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![1001, 1002, 1003])],
            })
        })?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        assert_eq!(load.envelope_ids()?, vec![EnvelopeId(1), EnvelopeId(2)]);
        assert_eq!(
            load.envelope_load_cases(1)?,
            vec![LoadCaseId(1001), LoadCaseId(1002), LoadCaseId(1003)]
        );
        Ok(())
    }

    #[test]
    fn empty_envelope_returns_empty_vec_and_negative_code_errors() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "GetEnvelopeCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetLoadEnvelopeDetails",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32(2), ComValue::I32(0)],
            }),
        )?;
        load_mock.push_response(
            "GetLoadEnvelopeDetails",
            Ok(InvokeResult {
                return_value: ComValue::I32(-8002),
                out_values: vec![ComValue::I32(0), ComValue::I32(0)],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        assert_eq!(load.envelope_ids()?, Vec::<EnvelopeId>::new());
        assert_eq!(load.envelope_load_cases(2)?, Vec::<LoadCaseId>::new());
        let err = load.load_envelope_details(999);
        assert!(matches!(
            err,
            Err(Error::OpenStaad {
                code: -8002,
                kind: OpenStaadErrorKind::LoadCaseNotFound,
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn creates_and_assigns_loads_and_combinations() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "CreateNewPrimaryLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "SetLoadActive",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "AddSelfWeightInXYZ",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("AddNodalLoad", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32Array(nodes)),
                    InvokeArg::In(ComValue::F64(_)),
                    InvokeArg::In(ComValue::F64(_)),
                    InvokeArg::In(ComValue::F64(_)),
                    InvokeArg::In(ComValue::F64(_)),
                    InvokeArg::In(ComValue::F64(_)),
                    InvokeArg::In(ComValue::F64(_)),
                ] if *nodes == [2, 3]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        load_mock.push_response(
            "AddMemberUniformForce",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "CreateNewLoadCombination",
            Ok(InvokeResult {
                return_value: ComValue::I32(101),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "AddLoadAndFactorToCombination",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "CreateLoadEnvelop",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        let dl = load.create_primary_load("DEAD")?;
        assert_eq!(dl, LoadCaseId(1));
        load.set_load_active(dl)?;
        load.add_self_weight(GlobalAxis::Y, -1.0)?;
        load.add_nodal_load(
            &[NodeId(2), NodeId(3)],
            Force6 {
                fx: 0.0,
                fy: -25.0,
                fz: 0.0,
                mx: 0.0,
                my: 0.0,
                mz: 0.0,
            },
        )?;
        load.add_member_uniform_force(
            &[BeamId(1)],
            MemberLoadDirection::GlobalY,
            -12.5,
            0.0,
            0.0,
            0.0,
        )?;
        let combo = load.create_load_combination("1.5DL", 101)?;
        load.add_load_and_factor_to_combination(combo, dl, 1.5)?;
        load.create_load_envelope(1, EnvelopeType::Strength, &[combo])?;
        Ok(())
    }
}

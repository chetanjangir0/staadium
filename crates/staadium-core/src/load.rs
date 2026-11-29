//! Read-only `OpenSTAAD` `Load` automation wrapper.
//!
//! Fixes upstream `openstaadpy` bugs in `GetEnvelopeIDs` and
//! `GetLoadListfromLoadEnvelope` (see `UPSTREAM_BUGS.md`).

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{check_optional_status, query_count, query_presized_i32_list};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{EnvelopeDetails, EnvelopeId, EnvelopeType, LoadCaseId, LoadType};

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
}

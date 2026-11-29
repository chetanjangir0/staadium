//! Response spectrum load creation, inspection, updating, and deletion.

use crate::error::Result;
use crate::helpers::{check_optional_status, check_truthy_status, query_count_with_args};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg};
use crate::types::{LoadCaseId, ResponseSpectrumLoadData, ResponseSpectrumSpec};

use super::Load;

impl Load {
    /// Adds a response spectrum load item to the active load case via `AddResponseSpectrumLoadEx`.
    #[doc(alias = "AddResponseSpectrumLoad")]
    #[doc(alias = "AddResponseSpectrumLoadEx")]
    pub fn add_response_spectrum_load(&self, spec: &ResponseSpectrumSpec) -> Result<()> {
        let (set1_names, set1_vals) = Self::split_named_params(&spec.set1_params);
        let (set2_names, set2_vals) = Self::split_named_params(&spec.set2_params);
        let data_pairs = Self::flatten_pairs(&spec.spectral_pairs);
        let res = self.inner.invoke(
            "AddResponseSpectrumLoadEx",
            &[
                InvokeArg::In(ComValue::I32(spec.code.as_code())),
                InvokeArg::In(ComValue::I32(spec.combination.as_code())),
                InvokeArg::In(ComValue::StringArray(set1_names)),
                InvokeArg::In(ComValue::F64Array(set1_vals)),
                InvokeArg::In(ComValue::StringArray(set2_names)),
                InvokeArg::In(ComValue::F64Array(set2_vals)),
                InvokeArg::In(ComValue::F64Array(data_pairs)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes response spectrum load `load_id` (1-based) from `load_case`.
    #[doc(alias = "DeleteResponseSpectrumLoad")]
    pub fn delete_response_spectrum_load(
        &self,
        load_case: impl Into<LoadCaseId>,
        load_id: i32,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteResponseSpectrumLoad",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(load_id)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the number of response spectrum load items in `load_case`.
    #[doc(alias = "GetResponseSpectrumLoadCount")]
    pub fn response_spectrum_load_count(&self, load_case: impl Into<LoadCaseId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetResponseSpectrumLoadCount",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )
    }

    /// Returns all response spectrum load IDs in `load_case`.
    #[doc(alias = "GetResponseSpectrumLoadList")]
    pub fn response_spectrum_load_ids(&self, load_case: impl Into<LoadCaseId>) -> Result<Vec<i32>> {
        let case_id = load_case.into();
        let count = self.response_spectrum_load_count(case_id)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetResponseSpectrumLoadList",
            &[
                InvokeArg::In(ComValue::I32(case_id.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetResponseSpectrumLoadList", 1)?;
        outs.remove(0).into_i32_array("GetResponseSpectrumLoadList")
    }

    /// Returns the default parameter count for response spectrum load `load_id` in `load_case`.
    #[doc(alias = "GetResponseSpectrumLoadParamCount")]
    pub fn response_spectrum_load_param_count(
        &self,
        load_case: impl Into<LoadCaseId>,
        load_id: i32,
    ) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetResponseSpectrumLoadParamCount",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(load_id)),
            ],
        )
    }

    /// Returns the flat spectral data array size (2 values per `(period, acceleration)` pair)
    /// for response spectrum load `load_id` in `load_case`.
    #[doc(alias = "GetResponseSpectrumDataArraySize")]
    pub fn response_spectrum_data_array_size(
        &self,
        load_case: impl Into<LoadCaseId>,
        load_id: i32,
    ) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetResponseSpectrumDataArraySize",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(load_id)),
            ],
        )
    }

    /// Returns parameter values and `(period, acceleration)` spectral pairs for response spectrum
    /// load `load_id` in `load_case`.
    ///
    /// Pass `parameter_names` as `&[]` to retrieve all parameters for the load's code.
    /// Unlike `openstaadpy` (which skipped `GetResponseSpectrumDataArraySize` when
    /// `parameter_names` was non-empty), this always retrieves the spectral data pairs if present.
    #[doc(alias = "GetResponseSpectrumLoad")]
    pub fn response_spectrum_load(
        &self,
        load_case: impl Into<LoadCaseId>,
        load_id: i32,
        parameter_names: &[&str],
    ) -> Result<ResponseSpectrumLoadData> {
        let case_id = load_case.into();
        let param_count = if parameter_names.is_empty() {
            self.response_spectrum_load_param_count(case_id, load_id)?
        } else {
            parameter_names.len()
        };
        let spectral_size = self.response_spectrum_data_array_size(case_id, load_id)?;
        let raw_names: Vec<String> = parameter_names.iter().map(|s| (*s).to_string()).collect();

        let res = self.inner.invoke(
            "GetResponseSpectrumLoad",
            &[
                InvokeArg::In(ComValue::I32(case_id.get())),
                InvokeArg::In(ComValue::I32(load_id)),
                InvokeArg::In(ComValue::StringArray(raw_names)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: param_count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: spectral_size,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetResponseSpectrumLoad", 2)?;
        let parameter_values = outs.remove(0).into_f64_array("GetResponseSpectrumLoad")?;
        let flat_spectral = outs.remove(0).into_f64_array("GetResponseSpectrumLoad")?;
        let spectral_pairs = flat_spectral
            .chunks_exact(2)
            .map(|pair| (pair[0], pair[1]))
            .collect();

        Ok(ResponseSpectrumLoadData {
            parameter_values,
            spectral_pairs,
        })
    }

    /// Updates parameter values and/or `(period, acceleration)` spectral pairs on response
    /// spectrum load `load_id` in `load_case`.
    #[doc(alias = "UpdateResponseSpectrumLoad")]
    pub fn update_response_spectrum_load(
        &self,
        load_case: impl Into<LoadCaseId>,
        load_id: i32,
        parameters: &[(&str, f64)],
        spectral_pairs: &[(f64, f64)],
    ) -> Result<()> {
        let names: Vec<String> = parameters.iter().map(|(k, _)| (*k).to_string()).collect();
        let values: Vec<f64> = parameters.iter().map(|(_, v)| *v).collect();
        let flat_spectral = Self::flatten_pairs(spectral_pairs);
        let spectral_arg = if flat_spectral.is_empty() {
            InvokeArg::In(ComValue::F64Array(Vec::new()))
        } else {
            InvokeArg::InByRef(ComValue::F64Array(flat_spectral))
        };

        let res = self.inner.invoke(
            "UpdateResponseSpectrumLoad",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(load_id)),
                InvokeArg::In(ComValue::StringArray(names)),
                InvokeArg::InByRef(ComValue::F64Array(values)),
                spectral_arg,
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    fn split_named_params(params: &[(String, f64)]) -> (Vec<String>, Vec<f64>) {
        let names = params.iter().map(|(k, _)| k.clone()).collect();
        let vals = params.iter().map(|(_, v)| *v).collect();
        (names, vals)
    }

    fn flatten_pairs(pairs: &[(f64, f64)]) -> Vec<f64> {
        let mut flat = Vec::with_capacity(pairs.len() * 2);
        for &(a, b) in pairs {
            flat.push(a);
            flat.push(b);
        }
        flat
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::{ComObject, InvokeResult};
    use crate::types::{ModalCombinationRule, ResponseSpectrumCode};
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
    fn manages_response_spectrum_loads() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "AddResponseSpectrumLoadEx",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetResponseSpectrumLoadCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetResponseSpectrumLoadList",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![1])],
            }),
        )?;
        load_mock.push_response(
            "GetResponseSpectrumDataArraySize",
            Ok(InvokeResult {
                return_value: ComValue::I32(4),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetResponseSpectrumLoad", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(4)),
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::StringArray(names)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 2
                    },
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 4
                    },
                ] if *names == ["CODE", "COMB"]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64Array(vec![0.0, 2.0]),
                    ComValue::F64Array(vec![0.1, 1.0, 0.2, 2.5]),
                ],
            })
        })?;
        load_mock.push_response(
            "UpdateResponseSpectrumLoad",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "DeleteResponseSpectrumLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.add_response_spectrum_load(&ResponseSpectrumSpec {
            code: ResponseSpectrumCode::Custom,
            combination: ModalCombinationRule::Cqc,
            set1_params: vec![("X".to_string(), 1.0)],
            set2_params: vec![],
            spectral_pairs: vec![(0.1, 1.0), (0.2, 2.5)],
        })?;
        assert_eq!(load.response_spectrum_load_ids(4)?, vec![1]);
        assert_eq!(
            load.response_spectrum_load(4, 1, &["CODE", "COMB"])?,
            ResponseSpectrumLoadData {
                parameter_values: vec![0.0, 2.0],
                spectral_pairs: vec![(0.1, 1.0), (0.2, 2.5)],
            }
        );
        load.update_response_spectrum_load(4, 1, &[("SCA", 9.81)], &[])?;
        load.delete_response_spectrum_load(4, 1)?;
        Ok(())
    }
}

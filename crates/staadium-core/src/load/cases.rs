//! Load case lifecycle, reference loads, combinations, repeat loads, and load lists.

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, checked_i32_len, query_count,
    query_count_with_args, query_presized_i32_list,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg};
use crate::types::{
    AsdStrengthType, AutoCombinationRepeatSpec, BeamId, CombinationLoadFactors, LoadCaseId,
    LoadFactorPair, LoadListType, LoadType,
};

use super::Load;

impl Load {
    /// Creates a new primary load case with `title` and category `load_type`, returning its [`LoadCaseId`].
    #[doc(alias = "CreateNewPrimaryLoadEx")]
    pub fn create_primary_load_ex(&self, title: &str, load_type: LoadType) -> Result<LoadCaseId> {
        let res = self.inner.invoke(
            "CreateNewPrimaryLoadEx",
            &[
                InvokeArg::In(ComValue::String(title.to_string())),
                InvokeArg::In(ComValue::I32(load_type.as_code())),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateNewPrimaryLoadEx")?)?;
        Ok(LoadCaseId(id))
    }

    /// Creates a new primary load case with explicit `load_case` ID, `title`, and `load_type`.
    #[doc(alias = "CreateNewPrimaryLoadEx2")]
    pub fn create_primary_load_ex2(
        &self,
        title: &str,
        load_type: LoadType,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<LoadCaseId> {
        let res = self.inner.invoke(
            "CreateNewPrimaryLoadEx2",
            &[
                InvokeArg::In(ComValue::String(title.to_string())),
                InvokeArg::In(ComValue::I32(load_type.as_code())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateNewPrimaryLoadEx2")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(LoadCaseId(id))
    }

    /// Creates a new reference load case with `ref_load_id`, `title`, and `load_type`.
    #[doc(alias = "CreateNewReferenceLoad")]
    pub fn create_reference_load(
        &self,
        ref_load_id: impl Into<LoadCaseId>,
        title: &str,
        load_type: LoadType,
    ) -> Result<LoadCaseId> {
        let res = self.inner.invoke(
            "CreateNewReferenceLoad",
            &[
                InvokeArg::In(ComValue::I32(ref_load_id.into().get())),
                InvokeArg::In(ComValue::String(title.to_string())),
                InvokeArg::In(ComValue::I32(load_type.as_code())),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateNewReferenceLoad")?)?;
        Ok(LoadCaseId(id))
    }

    /// Activates reference `load_case` for subsequent load item additions and returns its ID.
    #[doc(alias = "SetReferenceLoadActive")]
    pub fn set_reference_load_active(
        &self,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<LoadCaseId> {
        let res = self.inner.invoke(
            "SetReferenceLoadActive",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        let id = Error::check_status(res.return_value.as_i32("SetReferenceLoadActive")?)?;
        Ok(LoadCaseId(id))
    }

    /// Returns the currently active load case ID.
    #[doc(alias = "GetActiveLoad")]
    pub fn active_load(&self) -> Result<LoadCaseId> {
        let res = self.inner.invoke("GetActiveLoad", &[])?;
        let id = Error::check_status(res.return_value.as_i32("GetActiveLoad")?)?;
        Ok(LoadCaseId(id))
    }

    /// Assigns `load_type` to `load_case`.
    #[doc(alias = "SetLoadType")]
    pub fn set_load_type(
        &self,
        load_case: impl Into<LoadCaseId>,
        load_type: LoadType,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetLoadType",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(load_type.as_code())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Sets the Allowable Stress Design (ASD) load attribute on `load_case`.
    #[doc(alias = "SetASDLoadAttribute")]
    pub fn set_asd_load_attribute(
        &self,
        load_case: impl Into<LoadCaseId>,
        strength_type: AsdStrengthType,
        allow_stress_increase: bool,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetASDLoadAttribute",
            &[
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::In(ComValue::I32(strength_type.as_code())),
                InvokeArg::In(ComValue::Bool(allow_stress_increase)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the Limit State Design (LSD) load attribute on `load_case`.
    #[doc(alias = "SetLSDLoadAttribute")]
    pub fn set_lsd_load_attribute(&self, load_case: impl Into<LoadCaseId>) -> Result<()> {
        let res = self.inner.invoke(
            "SetLSDLoadAttribute",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the raw load attribute integer for `load_case`.
    ///
    /// Unlike `openstaadpy` (which discards the COM return code and returns `True`),
    /// this returns the attribute value reported by `GetAttribute`.
    #[doc(alias = "GetAttribute")]
    pub fn load_attribute(&self, load_case: impl Into<LoadCaseId>) -> Result<i32> {
        let res = self.inner.invoke(
            "GetAttribute",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        Error::check_status(res.return_value.as_i32("GetAttribute")?)
    }

    /// Removes the load attribute assigned to `load_case`.
    #[doc(alias = "RemoveAttribute")]
    pub fn remove_attribute(&self, load_case: impl Into<LoadCaseId>) -> Result<()> {
        let res = self.inner.invoke(
            "RemoveAttribute",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns `true` if `load_case` contains a dynamic load item.
    #[doc(alias = "IsDynamicLoadIncluded")]
    pub fn is_dynamic_load_included(&self, load_case: impl Into<LoadCaseId>) -> Result<bool> {
        let res = self.inner.invoke(
            "IsDynamicLoadIncluded",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        res.return_value.as_bool("IsDynamicLoadIncluded")
    }

    /// Returns `true` if `load_case` is a load combination case.
    #[doc(alias = "IsCombinationCase")]
    pub fn is_combination_case(&self, load_case: impl Into<LoadCaseId>) -> Result<bool> {
        let res = self.inner.invoke(
            "IsCombinationCase",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        res.return_value.as_bool("IsCombinationCase")
    }

    /// Clears all load items from the specified primary (or reference) `load_cases`.
    #[doc(alias = "ClearPrimaryLoadCase")]
    pub fn clear_primary_load_cases(
        &self,
        load_cases: &[LoadCaseId],
        is_reference_load: bool,
    ) -> Result<()> {
        let raw_ids = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "ClearPrimaryLoadCase",
            &[
                InvokeArg::In(ComValue::I32Array(raw_ids)),
                InvokeArg::In(ComValue::Bool(is_reference_load)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Clears all load items from the specified reference `load_cases`.
    #[doc(alias = "ClearReferenceLoadCase")]
    pub fn clear_reference_load_cases(&self, load_cases: &[LoadCaseId]) -> Result<()> {
        let raw_ids = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "ClearReferenceLoadCase",
            &[InvokeArg::In(ComValue::I32Array(raw_ids))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes the specified primary (or reference) `load_cases`.
    #[doc(alias = "DeletePrimaryLoadCases")]
    pub fn delete_primary_load_cases(
        &self,
        load_cases: &[LoadCaseId],
        is_reference_load: bool,
    ) -> Result<()> {
        let raw_ids = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "DeletePrimaryLoadCases",
            &[
                InvokeArg::In(ComValue::I32Array(raw_ids)),
                InvokeArg::In(ComValue::Bool(is_reference_load)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes the specified reference `load_cases`.
    #[doc(alias = "DeleteReferenceLoadCases")]
    pub fn delete_reference_load_cases(&self, load_cases: &[LoadCaseId]) -> Result<()> {
        let raw_ids = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "DeleteReferenceLoadCases",
            &[InvokeArg::In(ComValue::I32Array(raw_ids))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Creates a load list (or load envelope list) containing `load_cases`.
    #[doc(alias = "CreateLoadList")]
    pub fn create_load_list(
        &self,
        list_type: LoadListType,
        load_cases: &[LoadCaseId],
    ) -> Result<()> {
        let raw_ids = Self::raw_load_case_ids(load_cases);
        let res = self.inner.invoke(
            "CreateLoadList",
            &[
                InvokeArg::In(ComValue::I32(list_type.as_code())),
                InvokeArg::In(ComValue::I32Array(raw_ids)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes the load list at 1-based `list_index`.
    #[doc(alias = "DeleteLoadList")]
    pub fn delete_load_list(&self, list_index: usize) -> Result<()> {
        let idx = checked_i32_len(list_index, "list_index")?;
        let res = self
            .inner
            .invoke("DeleteLoadList", &[InvokeArg::In(ComValue::I32(idx))])?;
        check_truthy_status(&res.return_value)
    }

    /// Returns the number of defined load lists in the model.
    #[doc(alias = "GetLoadListCount")]
    pub fn load_list_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetLoadListCount")
    }

    /// Returns the number of load cases in the load list at 1-based `list_index`.
    #[doc(alias = "GetLoadCountInLoadList")]
    pub fn load_count_in_load_list(&self, list_index: usize) -> Result<usize> {
        let idx = checked_i32_len(list_index, "list_index")?;
        query_count_with_args(
            &*self.inner,
            "GetLoadCountInLoadList",
            &[InvokeArg::In(ComValue::I32(idx))],
        )
    }

    /// Returns the load case IDs in the load list at 1-based `list_index`.
    #[doc(alias = "GetLoadsInLoadList")]
    pub fn loads_in_load_list(&self, list_index: usize) -> Result<Vec<LoadCaseId>> {
        let idx = checked_i32_len(list_index, "list_index")?;
        let count = self.load_count_in_load_list(list_index)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetLoadsInLoadList",
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetLoadsInLoadList", 1)?;
        let raw_ids = outs.remove(0).into_i32_array("GetLoadsInLoadList")?;
        Ok(raw_ids.into_iter().map(LoadCaseId).collect())
    }

    /// Returns the number of reference load items in the currently active load case.
    #[doc(alias = "GetReferenceLoadCount")]
    pub fn reference_load_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetReferenceLoadCount")
    }

    /// Returns the total number of reference load cases defined in the model.
    #[doc(alias = "GetReferenceLoadCaseCount")]
    pub fn reference_load_case_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetReferenceLoadCaseCount")
    }

    /// Returns all reference load case numbers defined in the model.
    #[doc(alias = "GetReferenceLoadCaseNumbers")]
    pub fn reference_load_case_numbers(&self) -> Result<Vec<LoadCaseId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetReferenceLoadCaseCount",
            "GetReferenceLoadCaseNumbers",
        )
        .map(|ids| ids.into_iter().map(LoadCaseId).collect())
    }

    /// Returns the number of `(load_case, factor)` pairs in the reference load item at 1-based `index`.
    #[doc(alias = "GetNoOfSetsInReferenceLoad")]
    pub fn reference_load_set_count(&self, index: usize) -> Result<usize> {
        let idx = checked_i32_len(index, "index")?;
        query_count_with_args(
            &*self.inner,
            "GetNoOfSetsInReferenceLoad",
            &[InvokeArg::In(ComValue::I32(idx))],
        )
    }

    /// Returns the `(load_case, factor)` pairs in the reference load item at 1-based `index`.
    #[doc(alias = "GetReferenceLoadByIndex")]
    pub fn reference_load_by_index(&self, index: usize) -> Result<Vec<LoadFactorPair>> {
        self.query_load_factor_pairs_by_index(
            index,
            "GetNoOfSetsInReferenceLoad",
            "GetReferenceLoadByIndex",
        )
    }

    /// Returns the load category of reference `load_case`.
    #[doc(alias = "GetReferenceLoadType")]
    pub fn reference_load_type(&self, load_case: impl Into<LoadCaseId>) -> Result<LoadType> {
        let res = self.inner.invoke(
            "GetReferenceLoadType",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        let code = Error::check_status(res.return_value.as_i32("GetReferenceLoadType")?)?;
        Ok(LoadType::from_code(code))
    }

    /// Returns the title of reference `load_case`, or `None` if `"NONE"` or empty.
    #[doc(alias = "GetReferenceLoadCaseTitle")]
    pub fn reference_load_case_title(
        &self,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<Option<String>> {
        let res = self.inner.invoke(
            "GetReferenceLoadCaseTitle",
            &[InvokeArg::In(ComValue::I32(load_case.into().get()))],
        )?;
        let title = res.return_value.into_string("GetReferenceLoadCaseTitle")?;
        if title.is_empty() || title == "NONE" {
            Ok(None)
        } else {
            Ok(Some(title))
        }
    }

    /// Adds a reference load item with `(load_case, factor)` entries to the currently active load case.
    #[doc(alias = "AddReferenceLoad")]
    pub fn add_reference_load(&self, items: &[LoadFactorPair]) -> Result<LoadCaseId> {
        let (ids, factors) = Self::split_load_factor_pairs(items);
        let res = self.inner.invoke(
            "AddReferenceLoad",
            &[
                InvokeArg::In(ComValue::I32Array(ids)),
                InvokeArg::In(ComValue::F64Array(factors)),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("AddReferenceLoad")?)?;
        Ok(LoadCaseId(id))
    }

    /// Returns the number of load-and-factor pairs in load combination `combo`.
    #[doc(alias = "GetNoOfLoadAndFactorPairsForCombination")]
    pub fn combination_load_factor_count(&self, combo: impl Into<LoadCaseId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetNoOfLoadAndFactorPairsForCombination",
            &[InvokeArg::In(ComValue::I32(combo.into().get()))],
        )
    }

    /// Returns the load cases, multiplication factors, and optional SRSS factor for `combo`.
    #[doc(alias = "GetLoadAndFactorForCombination")]
    pub fn combination_load_factors(
        &self,
        combo: impl Into<LoadCaseId>,
    ) -> Result<CombinationLoadFactors> {
        let combo_id = combo.into();
        let count = self.combination_load_factor_count(combo_id)?;
        if count == 0 {
            return Ok(CombinationLoadFactors::default());
        }
        let res = self.inner.invoke(
            "GetLoadAndFactorForCombination",
            &[
                InvokeArg::In(ComValue::I32(combo_id.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count + 1,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetLoadAndFactorForCombination", 2)?;
        let ids = outs
            .remove(0)
            .into_i32_array("GetLoadAndFactorForCombination")?;
        let factors = outs
            .remove(0)
            .into_f64_array("GetLoadAndFactorForCombination")?;
        let pairs = ids
            .into_iter()
            .zip(factors.iter().copied())
            .map(|(id, factor)| LoadFactorPair::new(id, factor))
            .collect();
        let srss_factor = factors.get(count).copied().filter(|&f| f != 0.0);
        Ok(CombinationLoadFactors { pairs, srss_factor })
    }

    /// Adds a repeat load command combining `items` to the active load case.
    #[doc(alias = "AddRepeatLoad")]
    pub fn add_repeat_load(&self, items: &[LoadFactorPair]) -> Result<()> {
        let (ids, factors) = Self::split_load_factor_pairs(items);
        let res = self.inner.invoke(
            "AddRepeatLoad",
            &[
                InvokeArg::In(ComValue::I32Array(ids)),
                InvokeArg::In(ComValue::F64Array(factors)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Returns the number of repeat load commands in the currently active load case.
    #[doc(alias = "GetRepeatLoadCount")]
    pub fn repeat_load_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetRepeatLoadCount")
    }

    /// Returns the number of `(load_case, factor)` pairs in the repeat load at 1-based `index`.
    #[doc(alias = "GetNoLoadFactorInRepeatLoad")]
    pub fn repeat_load_factor_count(&self, index: usize) -> Result<usize> {
        let idx = checked_i32_len(index, "index")?;
        query_count_with_args(
            &*self.inner,
            "GetNoLoadFactorInRepeatLoad",
            &[InvokeArg::In(ComValue::I32(idx))],
        )
    }

    /// Returns the `(load_case, factor)` pairs in the repeat load at 1-based `index`.
    ///
    /// Unlike `openstaadpy` (which allocated a `VT_I4` SAFEARRAY for `VT_R8` factors),
    /// this allocates `ArrayOutKind::F64` for the factor array.
    #[doc(alias = "GetRepeatLoadByIndex")]
    pub fn repeat_load_by_index(&self, index: usize) -> Result<Vec<LoadFactorPair>> {
        self.query_load_factor_pairs_by_index(
            index,
            "GetNoLoadFactorInRepeatLoad",
            "GetRepeatLoadByIndex",
        )
    }

    /// Generates automatic load combinations for `code` and `category`, returning the starting [`LoadCaseId`].
    ///
    /// Pass `load_cases` as `&[]` to consider all load cases in the model.
    /// Pass `start_load_case` as `Some(id)` to request a starting ID (STAAD updates it if occupied),
    /// or `None` to let STAAD choose automatically (`0`).
    #[doc(alias = "AddAutoLoadCombinations")]
    pub fn add_auto_load_combinations(
        &self,
        code: &str,
        category: &str,
        load_cases: &[LoadCaseId],
        start_load_case: Option<LoadCaseId>,
    ) -> Result<LoadCaseId> {
        let raw_ids = Self::raw_load_case_ids(load_cases);
        let initial_start = start_load_case.map_or(0, LoadCaseId::get);
        let res = self.inner.invoke(
            "AddAutoLoadCombinations",
            &[
                InvokeArg::In(ComValue::String(code.to_string())),
                InvokeArg::In(ComValue::String(category.to_string())),
                InvokeArg::In(ComValue::I32Array(raw_ids)),
                InvokeArg::InOutScalar(ComValue::I32(initial_start)),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("AddAutoLoadCombinations", 1)?;
        let updated_id = outs[0].as_i32("AddAutoLoadCombinations")?;
        Ok(LoadCaseId(updated_id))
    }

    /// Automatically generates repeat load combinations according to `spec`.
    #[doc(alias = "AddAutoCombinationRepeat")]
    pub fn add_auto_combination_repeat(&self, spec: &AutoCombinationRepeatSpec) -> Result<()> {
        let raw_ids = Self::raw_load_case_ids(&spec.load_cases);
        let (include_notional, notional_factor, gb50017, floor_count, pos_x, neg_x, pos_z, neg_z) =
            match spec.notional {
                Some(n) => {
                    let (px, nx) = n.x.as_flags();
                    let (pz, nz) = n.z.as_flags();
                    (
                        true,
                        n.factor,
                        n.gb50017_floor_count.is_some(),
                        n.gb50017_floor_count.unwrap_or(0),
                        px,
                        nx,
                        pz,
                        nz,
                    )
                }
                None => (false, 0.0, false, 0, false, false, false, false),
            };
        let res = self.inner.invoke(
            "AddAutoCombinationRepeat",
            &[
                InvokeArg::In(ComValue::String(spec.code.clone())),
                InvokeArg::In(ComValue::String(spec.category.clone())),
                InvokeArg::In(ComValue::I32Array(raw_ids)),
                InvokeArg::In(ComValue::I32(spec.start_load_case.get())),
                InvokeArg::In(ComValue::I32(spec.generated_count)),
                InvokeArg::In(ComValue::Bool(spec.include_reference)),
                InvokeArg::In(ComValue::Bool(include_notional)),
                InvokeArg::In(ComValue::F64(notional_factor)),
                InvokeArg::In(ComValue::Bool(gb50017)),
                InvokeArg::In(ComValue::I32(floor_count)),
                InvokeArg::In(ComValue::Bool(pos_x)),
                InvokeArg::In(ComValue::Bool(neg_x)),
                InvokeArg::In(ComValue::Bool(pos_z)),
                InvokeArg::In(ComValue::Bool(neg_z)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Splits member loads from `old_beam` onto `new_beam`.
    #[doc(alias = "SplitLoadsOnBeam")]
    pub fn split_loads_on_beam(
        &self,
        old_beam: impl Into<BeamId>,
        new_beam: impl Into<BeamId>,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SplitLoadsOnBeam",
            &[
                InvokeArg::In(ComValue::I32(old_beam.into().get())),
                InvokeArg::In(ComValue::I32(new_beam.into().get())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Merges member loads from `beam_to_merge` onto `beam_to_keep`.
    #[doc(alias = "MergeLoadsOnBeam")]
    pub fn merge_loads_on_beam(
        &self,
        beam_to_keep: impl Into<BeamId>,
        beam_to_merge: impl Into<BeamId>,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "MergeLoadsOnBeam",
            &[
                InvokeArg::In(ComValue::I32(beam_to_keep.into().get())),
                InvokeArg::In(ComValue::I32(beam_to_merge.into().get())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Begins a batch load-merging transaction.
    #[doc(alias = "BeginLoadMerging")]
    pub fn begin_load_merging(&self) -> Result<()> {
        let res = self.inner.invoke("BeginLoadMerging", &[])?;
        check_optional_status(&res.return_value)
    }

    /// Ends a batch load-merging transaction.
    #[doc(alias = "EndLoadMerging")]
    pub fn end_load_merging(&self) -> Result<()> {
        let res = self.inner.invoke("EndLoadMerging", &[])?;
        check_optional_status(&res.return_value)
    }

    fn query_load_factor_pairs_by_index(
        &self,
        index: usize,
        count_method: &'static str,
        list_method: &'static str,
    ) -> Result<Vec<LoadFactorPair>> {
        let idx = checked_i32_len(index, "index")?;
        let count = query_count_with_args(
            &*self.inner,
            count_method,
            &[InvokeArg::In(ComValue::I32(idx))],
        )?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            list_method,
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(list_method, 2)?;
        let ids = outs.remove(0).into_i32_array(list_method)?;
        let factors = outs.remove(0).into_f64_array(list_method)?;
        Ok(ids
            .into_iter()
            .zip(factors)
            .map(|(id, factor)| LoadFactorPair::new(id, factor))
            .collect())
    }

    fn split_load_factor_pairs(items: &[LoadFactorPair]) -> (Vec<i32>, Vec<f64>) {
        let ids = items.iter().map(|item| item.load_case.get()).collect();
        let factors = items.iter().map(|item| item.factor).collect();
        (ids, factors)
    }

    pub(super) fn raw_load_case_ids(load_cases: &[LoadCaseId]) -> Vec<i32> {
        load_cases.iter().map(|c| c.get()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::{ComObject, InvokeResult};
    use crate::types::{AutoRepeatNotionalOptions, NotionalAxisOption};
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
    fn creates_primary_and_reference_load_cases() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "CreateNewPrimaryLoadEx",
            Ok(InvokeResult {
                return_value: ComValue::I32(3),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "CreateNewPrimaryLoadEx2",
            Ok(InvokeResult {
                return_value: ComValue::I32(10),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "CreateNewReferenceLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "SetReferenceLoadActive",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetActiveLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(10),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        assert_eq!(
            load.create_primary_load_ex("WIND", LoadType::Wind)?,
            LoadCaseId(3)
        );
        assert_eq!(
            load.create_primary_load_ex2("SNOW", LoadType::Snow, 10)?,
            LoadCaseId(10)
        );
        assert_eq!(
            load.create_reference_load(1, "REF DL", LoadType::Dead)?,
            LoadCaseId(1)
        );
        assert_eq!(load.set_reference_load_active(1)?, LoadCaseId(1));
        assert_eq!(load.active_load()?, LoadCaseId(10));
        Ok(())
    }

    #[test]
    fn configures_load_attributes_and_flags() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "SetLoadType",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "SetASDLoadAttribute",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "GetAttribute",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "RemoveAttribute",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "SetLSDLoadAttribute",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "IsDynamicLoadIncluded",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "IsCombinationCase",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "AddAutoCombinationRepeat",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.set_load_type(10, LoadType::Live)?;
        load.set_asd_load_attribute(10, AsdStrengthType::NormalWorkingStressWithPDelta, true)?;
        assert_eq!(load.load_attribute(10)?, 2);
        load.remove_attribute(10)?;
        load.set_lsd_load_attribute(10)?;
        assert!(!load.is_dynamic_load_included(10)?);
        assert!(load.is_combination_case(101)?);
        load.add_auto_combination_repeat(&AutoCombinationRepeatSpec {
            code: "AISC".to_string(),
            category: "LRFD".to_string(),
            load_cases: vec![LoadCaseId(1)],
            start_load_case: LoadCaseId(200),
            generated_count: 4,
            include_reference: false,
            notional: Some(AutoRepeatNotionalOptions {
                factor: 0.002,
                gb50017_floor_count: None,
                x: NotionalAxisOption::Both,
                z: NotionalAxisOption::None,
            }),
        })?;
        Ok(())
    }

    #[test]
    fn queries_reference_repeat_combination_and_auto_combinations() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "GetNoOfLoadAndFactorPairsForCombination",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetLoadAndFactorForCombination", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(101)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 2
                    },
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 3
                    }
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![1, 2]),
                    ComValue::F64Array(vec![1.2, 1.6, 0.5]),
                ],
            })
        })?;
        load_mock.push_response(
            "GetNoLoadFactorInRepeatLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetRepeatLoadByIndex", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 2
                    },
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::F64,
                        len: 2
                    }
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![1, 2]),
                    ComValue::F64Array(vec![1.4, 1.0]),
                ],
            })
        })?;
        load_mock.set_handler("AddAutoLoadCombinations", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::String(code)),
                    InvokeArg::In(ComValue::String(cat)),
                    InvokeArg::In(ComValue::I32Array(cases)),
                    InvokeArg::InOutScalar(ComValue::I32(200)),
                ] if code == "AISC" && cat == "LRFD" && *cases == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32(201)],
            })
        })?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        let combo = load.combination_load_factors(101)?;
        assert_eq!(
            combo,
            CombinationLoadFactors {
                pairs: vec![LoadFactorPair::new(1, 1.2), LoadFactorPair::new(2, 1.6)],
                srss_factor: Some(0.5),
            }
        );
        assert_eq!(
            load.repeat_load_by_index(1)?,
            vec![LoadFactorPair::new(1, 1.4), LoadFactorPair::new(2, 1.0)]
        );
        let start = load.add_auto_load_combinations(
            "AISC",
            "LRFD",
            &[LoadCaseId(1), LoadCaseId(2)],
            Some(LoadCaseId(200)),
        )?;
        assert_eq!(start, LoadCaseId(201));
        Ok(())
    }
}

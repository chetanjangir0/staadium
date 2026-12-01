# Upstream `openstaadpy` Bug Log

Confirmed discrepancies and wrapper bugs discovered in Bentley Systems' [`openstaadpy`](https://github.com/BentleySystems/openstaadpy) while porting to **Staadium**. Staadium implements the true OpenSTAAD COM contract and does **not** reproduce upstream Python wrapper bugs.

---

# [bug] openstaadpy: `GetEnvelopeIDs` / `GetLoadListfromLoadEnvelope` return the status code instead of the load-case array

**Label:** bug

**Posted:** Bentley Communities — <https://bentleysystems.service-now.com/community?id=community_question&sys_id=b0bf0a84879cdb50cbbf0fa6cebb35c1>

## Versions
- openstaadpy **26.0.1.14**
- STAAD.Pro **26.00.01.491** (OpenSTAAD 26)
- Python 3.13, Windows 11

## Summary
Two load-envelope getters in `os_analytical/osload.py` build and pass their
pre-sized `[out] VARIANT` SAFEARRAY correctly, but then **return the integer
status code instead of the filled array**. As a result:
- `Load.GetEnvelopeIDs()` returns a bare scalar instead of the list of envelope IDs.
- `Load.GetLoadListfromLoadEnvelope(envNo)` raises `TypeError: 'int' object is not iterable`.

`Load.GetEnvelopeCount()` and `Load.GetLoadEnvelopeDetails()` (plain `long&`
out-params) work correctly, which confirms STAAD itself is returning the data —
only these two array wrappers discard it.

## Steps to reproduce
Open a model that defines at least one load envelope (e.g. two envelopes, a
Strength envelope with 49 primary/combination cases and a Serviceability
envelope with 25), then:

```python
from openstaadpy import os_analytical
s = os_analytical.connect()

print(s.Load.GetEnvelopeCount())            # 2                 (correct)
print(s.Load.GetLoadEnvelopeDetails(1))     # (5, 49)           (correct: type, n_cases)
print(s.Load.GetEnvelopeIDs())              # 1                 (WRONG: expected [1, 2])
print(s.Load.GetLoadListfromLoadEnvelope(1))# TypeError inside the wrapper
```

## Expected vs actual
| Call | Expected | Actual |
|---|---|---|
| `GetEnvelopeIDs()` | `[1, 2]` | `1` (scalar status code) |
| `GetLoadListfromLoadEnvelope(1)` | `[1001, 1002, …, 1049]` | `TypeError: 'int' object is not iterable` |

## Error message
```
TypeError: 'int' object is not iterable
  at list(retval)  in GetLoadListfromLoadEnvelope
```

## Root cause
In `os_analytical/osload.py`, both methods mirror the working array getters
(`GetPrimaryLoadCaseNumbers`, `GetLoadCombinationCaseNumbers`) in how they
allocate the VARIANT array, but return the wrong value at the end:

```python
# GetEnvelopeIDs (current)
retVal = self._load.GetEnvelopeIDs(EnvelopeIdList)
if retVal < 0:
    raise_os_error_if_error_code(retVal)
return retVal                       # <-- returns status code, not EnvelopeIdList[0]
```
```python
# GetLoadListfromLoadEnvelope (current)
retval = self._load.GetLoadListfromLoadEnvelope(EnvNo, LoadCaseList)
if retval < 0:
    raise_os_error_if_error_code(retval)
if retval <= 0:
    return []
return list(retval)                 # <-- list(int) -> TypeError
```

Compare the working `GetPrimaryLoadCaseNumbers`, which returns
`list(primaryLoadCaseIdArray[0])` — the filled array, not `retVal`.

## Proposed fix
```python
# GetEnvelopeIDs
     EnvelopeIDCount = self._load.GetEnvelopeCount()
+    if EnvelopeIDCount <= 0:
+        return []
     EnvelopeId_safe_list = make_safe_array_long(EnvelopeIDCount)
     ...
-    return retVal
+    return list(EnvelopeIdList[0])
```
```python
# GetLoadListfromLoadEnvelope
     LoadEnvelopeDetails = self.GetLoadEnvelopeDetails(EnvNo)
+    if LoadEnvelopeDetails[1] <= 0:
+        return []
     LoadCase_safe_list = make_safe_array_long(LoadEnvelopeDetails[1])
     ...
-    if retval <= 0:
-        return []
-    return list(retval)
+    return list(LoadCaseList[0])
```
(Guarding `<= 0` before `make_safe_array_long(...)` is critical: when `GetEnvelopeCount()` is `0` or an envelope has `0` cases, returning `[]` up front avoids allocating a 0-length `SAFEARRAY` or invoking the array-filling COM call on an empty range.)

Verified: reading `LoadCaseList[0]` / `EnvelopeIdList[0]` after the call returns
the correct arrays — the underlying OpenSTAAD COM call is filling them; only the
Python return statement is wrong.

## Impact
Any code that reads load envelopes through openstaadpy cannot enumerate
envelopes or get their load cases — it either gets a meaningless scalar or
crashes. Envelope-driven post-processing (design checks, result extraction per
envelope) is blocked. Workaround today is to drop to `comtypes` and read the
pre-sized SAFEARRAY by reference, which is what the fix above makes unnecessary.

## Minor, related (optional)
`GetPrimaryLoadCaseNumbers` returns `list(...[0])` while
`GetLoadCombinationCaseNumbers` returns the bare `...[0]` (a COM array, not a
`list`). Not a bug, but wrapping both in `list(...)` would make the return types
consistent.

---

# Live-Verified `STAAD.Pro 25` / `openstaadpy` COM Quirks

Observed during live testing against `STAAD.Pro 25.00.00.539`:

1. **`openstaadpy` `connect(filepath)` (`CoGetObject` on `.std`):**
   `openstaadroot.py` calls `comtypes.client.CoGetObject(filePath, dynamic=True)` when a path is passed. Windows fails with `HRESULT 0x800401e6` (`Bad extension for file`) for `.std` files. Staadium's `open_file(path)` connects/launches `StaadPro.OpenSTAAD` and calls `OpenSTAADFile(path)` instead.
2. **`AssignSupportToNode` with multi-node arrays vs `AssignSupportToEntityList`:**
   In `STAAD.Pro 25.00.00.539`, `AssignSupportToNode([1, 2], support_id)` (both `VT_ARRAY | VT_I4` and `VT_BYREF | VT_ARRAY | VT_I4`) only assigned the support to Node `1`, whereas `AssignSupportToEntityList(support_id, [1, 2])` assigned both Node `1` and Node `2`.
3. **`GetParametricSurfaceInfoEx` status check & 1-based index bug (`osgeometry.py`):**
   - `GetParametricSurfaceInfoEx` returns `0` (`VT_I4`) on success and `-1` on failure. `osgeometry.py` checks `if retval <= 0: raise_os_error_if_error_code(-1)`, causing it to always raise `General OpenSTAAD error (-1)` even when the call succeeds. Staadium uses `Error::check_status` (accepting `0`, rejecting `< 0`).
   - Unlike the other 0-based parametric surface methods (`DefineParametricSurface`, `AddParametricSurfaceToModel`, `CommitParametricSurfaceMesh`, `GetParametricSurfaceInfo`, `GetParametricSurfaceMeshInfo`, `GetParametricSurfaceMeshData`), OpenSTAAD's `GetParametricSurfaceInfoEx` expects a 1-based surface index (`1` for the first surface `ParametricSurfaceId(0)`). Staadium keeps `ParametricSurfaceId` uniformly 0-based by translating `surface + 1` in `parametric_surface_info_ex`.
4. **`AddCircularRegionToSurface` returns a 0-based index, not a `bool` (`osgeometry.py`):**
   `AddCircularRegionToSurface` returns the 0-based integer region/opening index (`0` for the first added region, `1` for the second, `< 0` on error), matching `AddDensityLineToSurface`. `osgeometry.py` returns `bool(retval)`, turning the first added circular region (`0`) into `False`. Staadium's `add_circular_region_to_surface` returns `Result<usize>`.

---

# Additional `openstaadpy` Quirks Observed While Porting (`26.0.1.14`)

1. **Empty-selection `SAFEARRAY` allocations (`osgeometry.py`):**
   `GetSelectedPlates` and `GetSelectedSolids` allocate `make_safe_array_long(size)` without guarding `size == 0` upfront (unlike `GetSelectedNodes` / `GetGeneratedQuadPanelIncidences`). Staadium short-circuits `count == 0` -> `Ok(Vec::new())`.
2. **Inconsistent `GetLastPlateNo` vs `GetLastNodeNo` / `GetLastSolidNo`:**
   `GetLastPlateNo` raises an error on `<= 0` whereas `GetLastSolidNo` / `GetLastPhysicalMemberNo` only error on `< 0`. Staadium returns `Result<Option<PlateId>>` consistently across all `last_*_no()` methods (`None` when `<= 0`).
3. **Silent `None` return & caller mutation in batch creators (`osgeometry.py`):**
   `AddMultipleNodes`, `AddMultipleBeams`, `AddMultiplePlates`, `AddMultipleSolids`, `CreateMultipleNodes`, `CreateMultipleBeams`, and `CreateMultiplePlates` silently `return` `None` on malformed nested lists, and the plate/solid helpers mutate caller inner lists (`append(0)`/`extend([0, 0])`). Staadium enforces typed slices at compile time.
4. **Docstring / example errors in `osgeometry.py`:**
   - `DoTranslationalRepeat` documents `axis_dir` as `0 = GX, 1 = GY, 2 = GZ`, while its example passes `3` (invalid).
   - `CreatePhysicalMember` documents an unused `physicalMemberName` argument absent from its signature/COM call.
    - `GetParametricSurfaceInfoEx` example calls `GetParametricSurfaceInfo(1)`, `GetParametricSurfaceSubType` docstring documents `surfaceNo: int` instead of `surfaceName: str`, and `GetPID` / `UpdateGroup` / `IntersectBeams` / `GetIntersectBeamsCount` examples omit required parameters.

---

# Additional `osload.py` Bugs & Quirks Observed While Porting (`26.0.1.14`)

1. **Wrong first COM argument passed (count instead of entity ID) in `GetElementPressureLoads`, `GetElementConcLoads`, and `GetLinearVaryingLoads`:**
   - `GetElementPressureLoads(varPlateNo)` passes `PressureLoadCount` instead of `varPlateNo`.
   - `GetElementConcLoads(varPlateNo)` passes `ConcentratedLoadCount` instead of `varPlateNo`.
   - `GetLinearVaryingLoads(nBeamNo)` passes `LinearVaryingLoadCount` instead of `nBeamNo`.
   - Staadium passes the plate/beam ID cleanly.
2. **Mismatched `SAFEARRAY` element types (`GetRepeatLoadByIndex`, `GetNotionalLoadByIndex`, `AddWindDefinitionASCE7Parameters`):**
   - `GetRepeatLoadByIndex` allocates `make_safe_array_long` (`VT_I4`) for `varLoadFactor` and tags it `VT_ARRAY | VT_R8`. Staadium allocates `ArrayOutKind::F64`.
   - `GetNotionalLoadByIndex` allocates `make_safe_array_double` (`VT_R8`) for `LoadCase` and tags it `VT_ARRAY | VT_I4`. Staadium allocates `ArrayOutKind::I32`.
   - `AddWindDefinitionASCE7Parameters` wraps `varUnitsData` and `varFactorsUserInput` (documented as integer lists, matching `ComputeWallWindPressureProfile` / `ComputeWallWindPressureProfileASCE72016`) with `make_safe_array_double_input`. Staadium passes `I32Array`.
3. **Missing `[in, out]` `nStartLoadCaseNo` parameter & broken `VARIANT` ref in `AddAutoLoadCombinations`:**
   `osload.py` omits `nStartLoadCaseNo`, hardcodes `0`, and wraps a `VARIANT` inside `make_variant_vt_ref(..., VT_I4)`. Staadium uses `InvokeArg::InOutScalar(ComValue::I32(...))` and accepts `Option<LoadCaseId>`.
4. **Dropped spectral pairs in `GetResponseSpectrumLoad`:**
   When `parameterList` is non-empty, `osload.py` skips `GetResponseSpectrumDataArraySize` (leaving the spectral array size `0`) and reads `rs_spectral_data_safe_list[0]` instead of `rsSpectralDataList[0]`. Staadium always queries `GetResponseSpectrumDataArraySize` and reads the returned `OutArray`.
5. **Discarded attribute value in `GetAttribute` & silent `None` / unguarded empty arrays:**
   - `GetAttribute` discards `retVal` and returns `True`; Staadium returns `Result<i32>`.
   - `GetReferenceLoadByIndex` returns `None` when `count <= 0`; Staadium returns `Ok(Vec::new())`.
   - Count-backed array getters (`GetNodalLoads`, `GetUNIMoments`, `GetTrapLoads`, `GetConcForces`, `GetConcMoments`, `GetLinearVaryingLoads`, `GetElementPressureLoads`, `GetElementConcLoads`, `GetLoadAndFactorForCombination`, `GetRepeatLoadByIndex`, `GetNotionalLoadByIndex`, `GetReferenceLoadCaseNumbers`, `GetResponseSpectrumLoadList`, `GetInfluenceArea`) do not short-circuit `count == 0` before allocating `SAFEARRAY`s; Staadium short-circuits `count == 0` to `Ok(Vec::new())`.
   - `GetMemberLoadInfo`, `GetElementLoadInfo`, and `GetLoadEnvelopeDetails` wrap `make_safe_array_long` in `make_variant_vt_ref(..., VT_I4)`; Staadium uses `InvokeArg::OutScalar(ScalarOutKind::I32)`.
6. **Docstring / type-hint mismatches (`osload.py`):**
   - `GetUDLLoads` returns a 5-tuple of parallel lists while all other member/element load getters return a list of tuples; Staadium returns `Vec<Struct>` uniformly.
   - `AddMemberFloorLoadEx` / `AddSeismicDefFloorWeight` annotate `grpOrOneWay: int` while docstrings document string inputs (`""`, `"0"`, or floor group name); Staadium models this via `FloorLoadTarget`.
   - `AddMemberFixedEnd` annotates `loadStart: float, loadEnd: float` for 6-element float lists; Staadium takes `Force6`.
   - `GetElementLoadInfo` docstring lists direction codes `0..=8` instead of `1..=9`; `AddAutoCombinationRepeat` annotates `varCode: bool, varCategory: bool` for strings; `AddWindDefinitionASCE7Parameters` documents length-7 for length-8 arrays; `AddResponseSpectrumLoad` calls `AddResponseSpectrumLoadEx` and duplicates `GetLoadType`/`AddElementPressure` in `self._functions`.
7. **Live-verified `STAAD.Pro 25` `OSLoad` COM quirks:**
   - Both `GetElementLoadInfo` and `GetElementConcLoads` return **0-based** direction codes (`0 = LocalX .. 8 = ProjectedZ`) even though `AddElementPressure` and `GetElementPressureLoads` use **1-based** codes (`1..=9`), and `GetElementLoadInfo` returns `0` / `false` when `load_index` is not an element pressure load. Staadium decodes `0..=8` via `MemberLoadDirection::try_from_zero_based_code` and returns `Option<ElementLoadInfo>` (`None` on `0`/`false`).
   - `AddWindDefinitionASCE7Parameters` requires the wind definition (`AddWindDefinition(type_no, name)`) to exist beforehand, and accepts `I32Array` for `varUnitsData` and `varFactorsUserInput`.
   - `DefineEnclosedZone` / `GetEnclosedZone*` and `GetResponseSpectrumLoadCount` / `GetResponseSpectrumLoadList` / `GetResponseSpectrumLoad` / `UpdateResponseSpectrumLoad` are `STAAD.Pro 26` APIs (not present on `STAAD.Pro 25.00.00.539`, where `GetIDsOfNames` returns `DISP_E_UNKNOWNNAME`).

---

# Additional `osoutput.py` Bugs & Quirks Observed While Porting (`26.0.1.14`)

1. **Wrong array sizing (`GetSupportCount()` instead of `len(nodelist)`) in `GetMatInfluenceAreas`:**
   `GetMatInfluenceAreas(nodelist)` takes `nodelist` as input and documents the returned `yz`/`zx`/`xy` lists as *"ordered per node number in node list"* (even passing `GetNodeList()` in its own example), yet allocates the three `SAFEARRAY`s with `self._support.GetSupportCount()` instead of `len(nodelist)`. Staadium sizes all three `OutArray`s to `nodes.len()` and short-circuits empty input to `Ok(Vec::new())`.
2. **Unguarded empty arrays in `GetBasePressures` and `GetTimeHistoryResponse`:**
   - `GetBasePressures` allocates 0-length `SAFEARRAY`s when `nodelist` is empty (and passes `VT_EMPTY` via `make_safe_array_long_input([])`).
   - `GetTimeHistoryResponse` allocates `make_safe_array_double(nsteps)` without guarding `nsteps <= 0`.
   - Staadium short-circuits empty `nodes` / `step_count == 0` to `Ok(Vec::new())`.
3. **Strict `result != 1` status check in `GetMultipleMemberSteelDesignResults` and `GetMultipleMemberSteelDesignMaxRatio`:**
   Both check `if result != 1:` instead of truthy/non-negative status, which rejects `VARIANT_TRUE` (`-1` as `VT_I4`) or other non-`1` truthy COM returns. Staadium uses `check_truthy_status`.
4. **Type-hint, buffer-size, and docstring mismatches (`osoutput.py`):**
   - `GetIntermediateMemberTransDisplacements`, `GetIntermediateDeflectionAtDistance`, and `GetPMemberIntermediateForcesAtDistance` annotate `distance: int` while their docstrings and examples pass floats (`1.5`, `35.4`); `GetResultantForceAlongLineForParametricSurface` annotates `loadIdList: int` while its docstring and example pass `list[int]`. Staadium takes `f64` for `distance` and `&[LoadCaseId]` for `load_cases`.
   - `GetIntermediateMemberTransDisplacements` and `GetIntermediateMemberAbsTransDisplacements` document 3 local components (`X, Y, Z`), while the implementation allocates `make_safe_array_double(6)` and returns 6 floats. Staadium preserves the 6-element COM buffer (`NodeDisplacements`) for buffer safety.
   - `GetAllSolidVonMisesStresses` documents `list of float`, while the implementation passes a scalar `VT_R8 | VT_BYREF` and returns `float`; `GetStaticCheckResult` documents `(FX, FY, FZ, MZ, MY, MZ)` instead of `MX, MY, MZ`; `GetBucklingModeDisplacementAtNode` example swaps arguments `(node_list[0], 1)` instead of `(buckling_mode_no, node_no)`.
   - `GetMemberDesignSectionName` raises an error on `""`; Staadium returns `Result<Option<String>>` (`None` on empty) consistently with `Property::beam_section_name`.

---

# Additional `osproperty.py` Bugs & Quirks Observed While Porting (`26.0.1.14`)

1. **Off-by-one `plate_node_index + 1` in `GetElementOffSetSpec`:**
   `GetElementOffSetSpec(plate_id, plate_node_index)` documents `plate_node_index` as 1-based `(1/2/3/4)` and passes `1` in its own example (matching `GetElementLocalOffset`, `GetElementGlobalOffSet`, and `CreateElementOffsetSpec`), yet calls COM with `plate_node_index + 1` (turning corner `1` into `2` and corner `4` into `5`). Staadium passes `plate_node_index` directly.
2. **Wrong boundary-point count used for `is_inner == true` in `GetUptGeneralProfileBoundaryPoints`:**
   After calling `GetUptGeneralProfilePointsCount`, `osproperty.py` always sizes both `SAFEARRAY`s with `vt_CountOfOuter[0]` even when `is_inner` is `True`, and does not guard `count == 0`. Staadium selects `counts.inner` when `is_inner` is `true` and short-circuits `0` to `Ok(Vec::new())`.
3. **Unguarded empty `SAFEARRAY` allocations (16 methods):**
   `GetSectionPropertyList`, `GetSectionPropertyAssignedBeamList`, `GetIsotropicMaterialAssignedBeamList`, `GetIsotropicMaterialAssignedPlateList`, `GetIsotropicMaterialAssignedSolidList`, `GetUserProvidedTableList`, `GetUserProvidedTableSectionList`, `GetThicknessPropertyList`, `GetThicknessPropertyAssignedPlateList`, `GetMemberListByAttribute`, `GetMemberListByAttributeIndex`, `GetInactiveMemberList`, `GetMemberAttributeList`, `GetFireProofedBeamList`, `GetFireProofingSpecAssignedBeamList`, and `GetUptGeneralProfileBoundaryPoints` allocate `SAFEARRAY`s with `count == 0`. Staadium short-circuits `count == 0` to `Ok(Vec::new())`.
4. **Inconsistent string, parameter, and docstring mismatches (`osproperty.py`):**
   - `GetPropertyUniqueID(property_unique_id)` misnames its integer `PropertyId` parameter as `property_unique_id` and documents return type `int` for a string; `CreateParametricSurfaceThicknessProperty` is omitted from `self._functions` (while `CreatePlateThicknessProperty` is listed twice).
   - `GetMaterialPropertyEx` example unpacks 11 values (including `shear_modulus`) while the COM method and docstring return 10 values (omitting `shear_modulus`); `CreateWideFlangePropertyFromTable` annotates `spec_type: str` while passing integer `9` in its example.
   - `GetMemberReleaseSpec` and `GetMemberReleaseSpecEx` docstrings mislabel the `(releases, spring_constants)` and `(releases, spring_constants, mp_factor, mp_factor_list)` outputs; `GetBeamConstants` docstring says *"Retrieve beta angle"*; `GetOrthotropic3DMaterialProperties` returns bare COM arrays instead of `list(...)` like `GetOrthotropic2DMaterialProperties`.
   - String getters (`GetBeamSectionDisplayName`, `GetBeamSectionName`, `GetSolidMaterialName`, `GetPropertyUniqueID`, `GetSectionPropertyName`, `GetStandardSection*`) mix raising `OsErrorBase(-1)` on `""` with returning `""`; Staadium returns `Result<Option<String>>` (`None` on empty) uniformly.
5. **Live-verified `STAAD.Pro 25` `OSProperty` COM quirks:**
   - `DeleteAllControlDependentRelations` returns `VT_I4(-1)` (`VARIANT_TRUE`) on success; `osproperty.py` raises `OsErrorBase(-1)` on any `< 0` return. Staadium validates it via `check_com_bool_return`.
   - `CreateIsotropicMaterialConcrete` raises an uncaught COM server exception (`0x80010105` `RPC_E_SERVERFAULT`) if `bPhysical` is passed as `VT_I4` instead of `VT_BOOL`; Staadium passes `ComValue::Bool(spec.is_physical)` for `Steel`, `Concrete`, `Aluminum`, and `Timber`.
   - `CreateTaperedIProperty` requires all 7 floats even though `osproperty.py` documents `F6` and `F7` as optional; `TaperedISpec::to_vec` fills omitted `bottom_flange_width`/`bottom_flange_thickness` with `top_flange_width`/`top_flange_thickness`.
   - `GetIsotropicMaterialProperties` uses a 1-based material index (returning `""` at `0` and `"STEEL"` at `1`), whereas `GetIsotropicMaterialPropertiesEx` and `GetIsotropicMaterialPropertiesAssigned` are 0-based (contradicting the `osproperty.py` docstring).
   - `GetMaterialPropertyCount` and `GetMemberCountByAttributeIndex` / `GetMemberListByAttributeIndex` are `STAAD.Pro 26` APIs (`DISP_E_UNKNOWNNAME` `0x80020006` on `STAAD.Pro 25`), and `GetElementOffSetSpec` crashes `Bentley.Staad.exe` (`0x800706be`) in `STAAD.Pro 25` when querying a populated plate corner offset (`GetElementLocalOffset` / `GetElementGlobalOffSet` succeed cleanly).

---

# Additional `ossupport.py` Bugs & Quirks Observed While Porting (`26.0.1.14`)

1. **Inconsistent `printFlag` decoding in `GetPlateMatDetail` vs `GetElasticMatDetail`:**
   `GetPlateMatDetail` documents its 5th field as `bool` (*"true for checked and false for unchecked"*) matching `GetElasticMatDetail`, yet returns the raw `int` (`printFlag_ref[0]`) instead of `bool(...)`. Staadium decodes `print_influence: bool` consistently in both `ElasticMatDetail` and `PlateMatDetail`.
2. **Silent empty lists & bare COM arrays in `GetPlateMatAssignmentList` / `GetElasticFootingAssignmentList`:**
   When `count > 0` and the COM getter returns `0` / `False`, both wrappers silently return `[]` instead of reporting an error (unlike `GetElasticMatAssignmentList`), and return bare `comtypes` arrays instead of `list(...)`. Staadium short-circuits `count == 0` to `Ok(Vec::new())` and checks COM return status on non-empty queries.
3. **Unchecked `<= 0` / `< 0` returns on `SupportId` constructors & scalar out-param wrapping:**
   - `CreateElasticMat` only checks `result == 0` (ignoring `< 0`) and raises `"Failed to create inclined support"`; `CreateCompressionOnlySpring`, `CreateTensionOnlySpring`, `CreateSupportPinned`, and `GetPlateMatSupportId` omit `== 0` guards. Staadium rejects `<= 0` uniformly across all `SupportId` constructors.
   - `GetPlateMatDetail` and `GetElasticFootingDetail` allocate 1-element `SAFEARRAY`s (`make_safe_array_int(1)` / `make_safe_array_double(1)`) inside `make_variant_vt_ref` for scalar `[out]` parameters; Staadium uses `InvokeArg::OutScalar`.
4. **Signature, string-return, and docstring quirks (`ossupport.py`):**
   - `GetCountOfPlateMat` annotates `self: int` in its Python method signature; `GetPlateMatDetail` and `GetElasticFootingDetail` examples execute `print(details)` with an undefined variable.
   - `GetSupportName` and `GetSupportUniqueID` raise `OsErrorBase(-1)` on `""`, while `GetSupportInformationEx` raises `-1` on `bool(retval) == False` (which also occurs on unsupported nodes). Staadium returns `Result<Option<String>>` (`None` on empty) and `Result<Option<SupportInfoEx>>` (`None` on `false`/`0` or `SupportType::None`), consistent with `Support::support_information`.
5. **Live-verified `STAAD.Pro 25` `OSSupport` COM notes:**
   - `CreateCompressionOnlySpring`, `CreateTensionOnlySpring`, and `SetSupportSpringBehavior` are `STAAD.Pro 26` APIs (not present on `STAAD.Pro 25.00.00.539`, where `IDispatch::GetIDsOfNames` returns `DISP_E_UNKNOWNNAME` `0x80020006`).
   - All remaining 35 `OSSupport` methods were verified live against `STAAD.Pro 25.00.00.539`.

---

# Additional `osview.py` Bugs & Quirks Observed While Porting (`26.0.1.14`)

1. **`GetBeamsInView` passes an `[in]` list and discards the filled array:**
   `GetBeamsInView(nBeamList)` requires the caller to pass a list (`[1, 2, 4]`), passes it via `VT_BYREF | VT_ARRAY | VT_I4`, and returns `self._view.GetBeamsInView(nBeamList_vt)` (the integer count/status) instead of returning the filled array. Live verification against `STAAD.Pro 25.00.00.539` confirms COM fills a pre-sized `i32` `SAFEARRAY` of length `GetNoOfBeamsInView()`. Staadium exposes `View::beams_in_view(&self) -> Result<Vec<BeamId>>`, short-circuits `0` to `Ok(Vec::new())`, and returns the populated `Vec<BeamId>`.
2. **`dFlag: bool` type-hint bugs in `SetNodeAnnotationMode` and `SetReactionAnnotationMode`:**
   Both methods annotate `dFlag: bool` even though their COM arguments and docstrings take integer mode codes (`1..=4` for node displacements, `1..=7` for support reactions; `SetReactionAnnotationMode` also copy-pastes *"Sets the node displacement annotation mode"* in its docstring). Staadium models both with typed enums (`NodeAnnotationMode`, `ReactionAnnotationMode`).
3. **`VARIANT_TRUE` (`-1`) rejection in `GetApplicationDesktopSize`, `SetWindowPosition`, and `SetStressType`:**
   All three check `if not retVal: raise -1; elif retVal < 0: raise retVal`, which fails whenever COM returns `VT_I4(-1)` (`VARIANT_TRUE`), and `GetApplicationDesktopSize` / `CopyPicture` / `GetScaleValueByType` wrap 1-element `SAFEARRAY`s (`make_safe_array_int(1)` / `make_safe_array_long(0)` / `make_safe_array_double(0)`) for scalar `[out]` parameters. Staadium uses `InvokeArg::OutScalar` and `check_com_bool_return`.
4. **Conflicting `InterfaceMode` tables and docstring/example mismatches:**
   - `GetInterfaceMode` and `SetModeSectionPage` document `1 = Post-processing, 2 = Interactive design, 4 = Piping, 5 = BEAVA`, whereas `SetInterfaceMode` documents `1 = Physical modeling, 2 = Building planner, 3 = Piping, 5 = Post Processing`.
   - `HideMembers` and `SelectByItemList` examples pass an extra leading count argument absent from the Python signatures (`HideMembers(2, [1, 2])`, `SelectByItemList(1, 2, [1, 2])`); `SetBeamAnnotationMode` annotates `RefreshFlag: bool` while documenting `int`; `SetDesignResults` documents parameter `ld` instead of `utilization`.
5. **Hidden compound UI side effects (`RefreshView` / `ZoomExtentsMainView` / `ShowMembers`):**
   36 `osview.py` methods implicitly append `RefreshView()` (and 33 append `ZoomExtentsMainView()`), and `ShowMembers` issues 7 COM calls (`ShowAllMembers`, `HideAllMembers`, `Geometry.ClearMemberSelection`, `ShowMembers`, `ShowIsometric`, `ZoomExtentsMainView`, `RefreshView`). Staadium maps each `View` method 1-to-1 to its underlying `OpenSTAAD` COM call so camera/zoom state is never mutated unexpectedly.
6. **Live-verified `STAAD.Pro 25` `OSView` COM notes:**
   - `SetStressType` is a `STAAD.Pro 26` API (not present on `STAAD.Pro 25.00.00.539`, where `IDispatch::GetIDsOfNames` returns `DISP_E_UNKNOWNNAME` `0x80020006`).
   - All remaining 67 `OSView` methods were verified live against `STAAD.Pro 25.00.00.539`.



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


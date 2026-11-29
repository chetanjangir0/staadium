# Upstream `openstaadpy` Baseline & Port Parity

This file tracks the exact upstream snapshot of Bentley Systems' [`openstaadpy`](https://github.com/BentleySystems/openstaadpy) that **Staadium** is ported against, along with per-module coverage and method mappings so future upstream releases can be diffed and ported incrementally without guesswork.

## Pinned Upstream Baseline

| Field | Value |
|---|---|
| Repository | `https://github.com/BentleySystems/openstaadpy` |
| Branch / Tag | `main` / `26.0.1.14` |
| Baseline Commit SHA | `233a74351e4903c0e0fc01bd1ef6ad11b584b87a` |
| Commit Date (UTC) | `2026-09-29T12:23:08Z` |
| Upstream Commit Message | `Sync changes from main [skip ci] (#7)` |
| Bug Tracker | [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md) |

### Verified `openstaadpy/os_analytical/` Blob SHAs at Baseline

| File | Git Blob SHA |
|---|---|
| `openstaadhelper.py` | `17c12f5b866a46ba147aa9693b91533b0d8bf6df` |
| `openstaadroot.py` | `e14cd433d98637ca30cd02c582d45f4706efd52d` |
| `oscommand.py` | `cbdfedd6d74ebe5205455caad8fe9b7815013b49` |
| `osdesign.py` | `e02f9fa3a2f57086ed8f4f1c7caae77d085fe132` |
| `oserrors.py` | `d7161d99471d9f4b2c24792c37827fd5f551c2c7` |
| `osgeometry.py` | `652cf0896ce0fd2c37e96973334f1a4848bfe9bb` |
| `osload.py` | `fa54f59c98e555838c09d1221eb2a057b78dee36` |
| `osoutput.py` | `b27b5a2e5039a7ec5cccd21750b8082a5bbea079` |
| `osproperty.py` | `0f1c5a12be96fae3ad47dec61ca3d835fb308d2e` |
| `ossupport.py` | `8368347a038b717d2fcad048c3bbf27e21c5f1bd` |
| `ostable.py` | `b31d9eeb05456fa698651976bacb23616fb1c722` |
| `osview.py` | `8742a0076a73409c5e5b2e8785a00fb09a52e7b3` |
| `staadversionhelper.py` | `a047280514cb3c35cfc4490db52c17a3fd2c67ee` |

## How to Sync Future `openstaadpy` Updates

1. Fetch or update a local clone of `BentleySystems/openstaadpy` and inspect what changed since the pinned baseline:
   ```bash
   git log --oneline 233a74351e4903c0e0fc01bd1ef6ad11b584b87a..HEAD -- openstaadpy/os_analytical/
   git diff 233a74351e4903c0e0fc01bd1ef6ad11b584b87a..HEAD -- openstaadpy/os_analytical/
   ```
2. For each modified or added Python method:
   - Check the module sections below (and `#[doc(alias = "...")]` in `crates/staadium-core/src/`) to see whether Staadium already implements it.
   - If ported: apply any valid COM signature, unit, flag, or bug fixes to the Rust wrapper and add unit/mock or Win32 tests.
   - If not yet ported: either keep it queued under pending work or port it in a focused seam commit.
   - If an upstream fix resolves a bug logged in [UPSTREAM_BUGS.md](UPSTREAM_BUGS.md), note the upstream fix commit there while preserving Staadium's safe behavior.
3. Update the baseline table, blob SHAs, and module mapping tables in this file in the same commit that completes the sync.

## Module Coverage Summary (`os_analytical`)

| Upstream Module & Class | Staadium File | Status | Ported / Total | Notes |
|---|---|---|---|---|
| `openstaadroot.py` (`OSRoot`) | [client.rs](crates/staadium-core/src/client.rs) | Methods Complete | 33 / 33 | Plus 7 / 9 sub-object accessors (`Geometry`, `Load`, `Design`, `Output`, `Property`, `Support`, `Command`) and `connect*` / `open_file*` / `launch_new*` |
| `oscommand.py` (`OSCommand`) | [command.rs](crates/staadium-core/src/command.rs) | Complete | 17 / 17 | Analysis, steel design, diaphragm, soft story, irregularities, delete commands |
| `osdesign.py` (`OSDesign`) | [design.rs](crates/staadium-core/src/design.rs) | Complete | 6 / 6 | Design briefs, commands, groups, `StaadPro.MembSteelDgnParams` |
| `osgeometry.py` (`OSGeometry`) | [geometry.rs](crates/staadium-core/src/geometry.rs) | Complete | 145 / 145 | Nodes, beams, plates, solids, batch creation, selection, topology edits, repeat, panels, groups CRUD, PID/flags, CIS2, physical members, floors, parametric surfaces, unique IDs |
| `osload.py` (`OSLoad`) | [load.rs](crates/staadium-core/src/load.rs) | Partial | 18 / 154 | Load cases, combinations, envelopes (Bug #1 fixed), self-weight, nodal, uniform loads |
| `osoutput.py` (`OSOutput`) | [output.rs](crates/staadium-core/src/output.rs) | Partial | 14 / 72 | Output units, node displacements, reactions, member forces/min-max, steel ratio |
| `osproperty.py` (`OSProperty`) | [property.rs](crates/staadium-core/src/property.rs) | Partial | 12 / 202 | Section/material queries, table beam properties, plate thickness, assignments |
| `ossupport.py` (`OSSupport`) | [support.rs](crates/staadium-core/src/support.rs) | Partial | 11 / 38 | Support queries, fixed/pinned/fixed-but creation, node & entity-list assignment |
| `ostable.py` (`OSTable`) | — | Not Started | 0 / 24 | Report/table creation, cell editing, formatting |
| `osview.py` (`OSView`) | — | Not Started | 0 / 68 | Viewport camera, visibility, view selection, image export |
| **Total** | | | **256 / 759** | Public COM wrapper methods across the 10 `os_analytical` classes |

## Ported Method Mapping by Module

All ported Rust methods carry `#[doc(alias = "<OpenSTAADName>")]` so Rustdoc and code searches resolve directly to the upstream COM method.

### `OSRoot` (`openstaadroot.py` -> `crates/staadium-core/src/client.rs`, 33 / 33 methods + 7 / 9 sub-objects)

- **Sub-objects wired:** `Geometry` -> `geometry`, `Load` -> `load`, `Design` -> `design`, `Output` -> `output`, `Property` -> `property`, `Support` -> `support`, `Command` -> `command` (`Table` and `View` pending).
- **Ported methods (33 / 33):** `Quit` -> `quit`, `OpenSTAADFile` -> `open_staad_file`, `NewSTAADFile` -> `new_staad_file`, `CloseSTAADFile` -> `close_staad_file`, `GetAnalysisStatus` -> `analysis_status`, `GetApplicationVersion` -> `application_version`, `GetBaseUnit` -> `base_unit`, `GetInputUnitForForce` -> `input_unit_for_force`, `GetInputUnitForLength` -> `input_unit_for_length`, `GetSTAADFile` -> `staad_file`, `GetSTAADFileFolder` -> `staad_file_folder`, `SetInputUnitForForce` -> `set_input_unit_for_force`, `SetInputUnitForLength` -> `set_input_unit_for_length`, `SetInputUnits` -> `set_input_units`, `ShowApplication` -> `show_application`, `GetProcessHandle` -> `process_handle`, `GetProcessId` -> `process_id`, `Analyze` -> `analyze`, `SaveModel` -> `save_model`, `IsAnalyzing` -> `is_analyzing`, `UpdateStructure` -> `update_structure`, `GetMainWindowHandle` -> `main_window_handle`, `GetShortJobInfo` -> `short_job_info`, `SetShortJobInfo` -> `set_short_job_info`, `AnalyzeModel` -> `analyze_model`, `SetSilentMode` -> `set_silent_mode`, `GetErrorMessage` -> `error_message`, `AnalyzeEx` -> `analyze_ex`, `IsPhysicalModel` -> `is_physical_model`, `GetFullJobInfo` -> `full_job_info`, `SetFullJobInfo` -> `set_full_job_info`, `GetAnalysisErrorMessages` -> `analysis_error_messages`, `GetAnalysisWarningMessages` -> `analysis_warning_messages`.

### `OSCommand` (`oscommand.py` -> `crates/staadium-core/src/command.rs`, 17 / 17 — Complete)

- `PerformAnalysis` -> `perform_analysis`
- `PerformPDeltaAnalysisNoConverge` -> `perform_p_delta_analysis_no_converge`
- `PerformPDeltaAnalysisEx` -> `perform_p_delta_analysis_ex`
- `PerformCableAnalysis` -> `perform_cable_analysis`
- `PerformCableAnalysisEx` -> `perform_cable_analysis_ex`
- `PerformBucklingAnalysis` -> `perform_buckling_analysis`
- `PerformBucklingAnalysisEx` -> `perform_buckling_analysis_ex`
- `PerformDirectAnalysis` -> `perform_direct_analysis`
- `PerformNonlinearAnalysisEx` -> `perform_nonlinear_analysis_ex`
- `CreateSteelDesignCommand` -> `create_steel_design_command`
- `SetFloorDiaphragmBaseCommand` -> `set_floor_diaphragm_base_command`
- `DeleteFloorDiaphragmBaseCommand` -> `delete_floor_diaphragm_base_command`
- `SetCheckSoftStoryCommand` -> `set_check_soft_story_command`
- `DeleteCheckSoftStoryCommand` -> `delete_check_soft_story_command`
- `SetCheckIrregularitiesCommand` -> `set_check_irregularities_command`
- `DeleteCheckIrregularitiesCommand` -> `delete_check_irregularities_command`
- `DeleteAllAnalysisCommands` -> `delete_all_analysis_commands`

### `OSDesign` (`osdesign.py` -> `crates/staadium-core/src/design.rs`, 6 / 6 — Complete)

- `CreateDesignBrief` -> `create_design_brief`
- `GetDesignBriefCode` -> `design_brief_code`
- `AssignDesignParameter` -> `assign_design_parameter`
- `AssignDesignCommand` -> `assign_design_command`
- `AssignDesignGroup` -> `assign_design_group`
- `GetMemberDesignParameters` -> `member_design_parameters`

### `OSGeometry` (`osgeometry.py` -> `crates/staadium-core/src/geometry.rs`, 145 / 145 — Complete)

- **Ported (145 / 145):** `GetNodeCount` -> `node_count`, `GetNodeList` -> `node_ids`, `GetNodeCoordinates` -> `node_coordinates`, `GetNodeIncidence` -> `node_incidence`, `SetNodeCoordinate` -> `set_node_coordinate`, `IsOrphanNode` -> `is_orphan_node`, `MergeNodes` -> `merge_nodes`, `GetMemberCount` -> `beam_count`, `GetBeamList` -> `beam_ids`, `GetMemberIncidence` -> `beam_nodes`, `SplitBeamInEqlParts` -> `split_beam_in_equal_parts`, `SplitBeam` -> `split_beam`, `IsBeam` -> `is_beam`, `IsColumn` -> `is_column`, `RenumberBeam` -> `renumber_beam`, `GetIntersectBeamsCount` -> `intersect_beams_count`, `IntersectBeams` -> `intersect_beams`, `MergeBeams` -> `merge_beams`, `GetCountOfBreakableBeamsAtSpecificNodes` -> `breakable_beams_at_nodes_count`, `BreakBeamsAtSpecificNodes` -> `break_beams_at_specific_nodes`, `GetPlateCount` -> `plate_count`, `GetPlateList` -> `plate_ids`, `GetPlateIncidence` -> `plate_nodes`, `GetSolidCount` -> `solid_count`, `GetSolidList` -> `solid_ids`, `GetSolidIncidence` -> `solid_nodes`, `GetNoOfSelectedNodes` -> `selected_node_count`, `GetSelectedNodes` -> `selected_nodes`, `GetNoOfSelectedBeams` -> `selected_beam_count`, `GetSelectedBeams` -> `selected_beams`, `GetNoOfSelectedPlates` -> `selected_plate_count`, `GetSelectedPlates` -> `selected_plates`, `GetNoOfSelectedSolids` -> `selected_solid_count`, `GetSelectedSolids` -> `selected_solids`, `SelectNode` -> `select_node`, `SelectMultipleNodes` -> `select_multiple_nodes`, `ClearNodeSelection` -> `clear_node_selection`, `SelectBeam` -> `select_beam`, `SelectMultipleBeams` -> `select_multiple_beams`, `ClearMemberSelection` -> `clear_beam_selection`, `SelectPlate` -> `select_plate`, `SelectMultiplePlates` -> `select_multiple_plates`, `ClearPlateSelection` -> `clear_plate_selection`, `SelectSolid` -> `select_solid`, `SelectMultipleSolids` -> `select_multiple_solids`, `ClearSolidSelection` -> `clear_solid_selection`, `CreateNode` -> `create_node`, `AddNode` -> `add_node`, `DeleteNode` -> `delete_node`, `AddMultipleNodes` -> `add_multiple_nodes`, `CreateMultipleNodes` -> `create_multiple_nodes`, `CreateBeam` -> `create_beam`, `AddBeam` -> `add_beam`, `DeleteBeam` -> `delete_beam`, `AddMultipleBeams` -> `add_multiple_beams`, `CreateMultipleBeams` -> `create_multiple_beams`, `CreatePlate` -> `create_plate`, `AddPlate` -> `add_plate`, `DeletePlate` -> `delete_plate`, `AddMultiplePlates` -> `add_multiple_plates`, `CreateMultiplePlates` -> `create_multiple_plates`, `CreateSolid` -> `create_solid`, `AddSolid` -> `add_solid`, `DeleteSolid` -> `delete_solid`, `AddMultipleSolids` -> `add_multiple_solids`, `GetLastNodeNo` -> `last_node_no`, `GetLastBeamNo` -> `last_beam_no`, `GetLastPlateNo` -> `last_plate_no`, `GetLastSolidNo` -> `last_solid_no`, `GetBeamLength` -> `beam_length`, `GetNodeDistance` -> `node_distance`, `GetNodeNumber` -> `node_number`, `GetNoOfBeamsConnectedAtNode` -> `connected_beam_count`, `GetBeamsConnectedAtNode` -> `connected_beams`, `GetPlateNodeCount` -> `plate_node_count`, `GetAreaOfPlates` -> `area_of_plates`, `DoTranslationalRepeat` -> `do_translational_repeat`, `GetNoOfGeneratedQuadPanels` -> `generated_quad_panel_count`, `GetGeneratedQuadPanelIncidences` -> `generated_quad_panel_incidences`, `IsZUp` -> `is_z_up`, `CreateGroup` -> `create_group`, `CreateGroupEx` -> `create_group_ex`, `DeleteGroup` -> `delete_group`, `UpdateGroup` -> `update_group`, `GetGroupCountAll` -> `total_group_count`, `GetGroupCount` -> `group_count`, `GetGroupNames` -> `group_names`, `GetGroupEntityCount` -> `group_entity_count`, `GetGroupEntities` -> `group_entities`, `SetNodeUniqueID` -> `set_node_unique_id`, `GetNodeUniqueID` -> `node_unique_id`, `SetMemberUniqueID` -> `set_beam_unique_id`, `GetMemberUniqueID` -> `beam_unique_id`, `SetPlateUniqueID` -> `set_plate_unique_id`, `GetPlateUniqueID` -> `plate_unique_id`, `SetSolidUniqueID` -> `set_solid_unique_id`, `GetSolidUniqueID` -> `solid_unique_id`, `SetPID` -> `set_pid`, `GetPID` -> `pid`, `SetCheckForIdenticalEntity` -> `set_check_for_identical_entity`, `GetFlagForHiddenEntities` -> `hidden_entity_filter`, `SetFlagForHiddenEntities` -> `set_hidden_entity_filter`, `GetMemberIncidence_CIS2` -> `beam_incidence_cis2`, `GetNodeIncidence_CIS2` -> `node_incidence_cis2`, `GetPlateIncidence_CIS2` -> `plate_incidence_cis2`, `GetSolidIncidence_CIS2` -> `solid_incidence_cis2`, `ClearPhysicalMemberSelection` -> `clear_physical_member_selection`, `CreatePhysicalMember` -> `create_physical_member`, `DeletePhysicalMember` -> `delete_physical_member`, `GetAnalyticalMemberCountForPhysicalMember` -> `physical_member_analytical_count`, `GetAnalyticalMembersForPhysicalMember` -> `physical_member_analytical_beams`, `GetLastPhysicalMemberNo` -> `last_physical_member_no`, `GetNoOfSelectedPhysicalMembers` -> `selected_physical_member_count`, `GetSelectedPhysicalMembers` -> `selected_physical_members`, `GetPhysicalMemberCount` -> `physical_member_count`, `GetPhysicalMemberList` -> `physical_member_ids`, `GetPhysicalMemberUniqueID` -> `physical_member_unique_id`, `GetPMemberCount` -> `pmember_count`, `SelectMultiplePhysicalMembers` -> `select_multiple_physical_members`, `SelectPhysicalMember` -> `select_physical_member`, `SetPhysicalMemberUniqueID` -> `set_physical_member_unique_id`, `GetFloorLevels` -> `floor_levels`, `GetFloorNodesAtLevel` -> `floor_nodes_at_level`, `GetFloorBeamsAtLevel` -> `floor_beams_at_level`, `IdentifyFloorBoundariesFromNodes` -> `identify_floor_boundaries_from_nodes`, `GetFloorBoundaryNodesByIndex` -> `floor_boundary_nodes_by_index`, `GetFloorBoundaryBeamsByIndex` -> `floor_boundary_beams_by_index`, `GetFloorBoundaryAreaByIndex` -> `floor_boundary_area_by_index`, `DefineParametricSurface` -> `define_parametric_surface`, `AddParametricSurfaceToModel` -> `add_parametric_surface_to_model`, `CommitParametricSurfaceMesh` -> `commit_parametric_surface_mesh`, `RemoveParametricSurfaceMesh` -> `remove_parametric_surface_mesh`, `AddDensityPointToSurface` -> `add_density_point_to_surface`, `AddDensityLineToSurface` -> `add_density_line_to_surface`, `AddCircularRegionToSurface` -> `add_circular_region_to_surface`, `AddPolygonalRegionToSurface` -> `add_polygonal_region_to_surface`, `GetParametricSurfaceCount` -> `parametric_surface_count`, `GetParametricSurfaceInfo` -> `parametric_surface_info`, `GetParametricSurfaceInfoEx` -> `parametric_surface_info_ex`, `GetParametricSurfaceMeshInfo` -> `parametric_surface_mesh_info`, `GetParametricSurfaceMeshData` -> `parametric_surface_mesh_data`, `SetParametricSurfaceUniqueID` -> `set_parametric_surface_unique_id`, `GetParametricSurfaceUniqueID` -> `parametric_surface_unique_id`, `SetParametricSurfaceSubType` -> `set_parametric_surface_sub_type`, `GetParametricSurfaceSubType` -> `parametric_surface_sub_type`.

### `OSLoad` (`osload.py` -> `crates/staadium-core/src/load.rs`, 18 / 154)

- **Ported:** `GetPrimaryLoadCaseCount` -> `primary_load_case_count`, `GetPrimaryLoadCaseNumbers` -> `primary_load_case_numbers`, `GetLoadCombinationCaseCount` -> `load_combination_case_count`, `GetLoadCombinationCaseNumbers` -> `load_combination_case_numbers`, `GetLoadCaseTitle` -> `load_case_title`, `GetLoadType` -> `load_type`, `GetEnvelopeCount` -> `envelope_count`, `GetEnvelopeIDs` -> `envelope_ids` (fixes upstream Bug #1), `GetLoadEnvelopeDetails` -> `load_envelope_details`, `GetLoadListfromLoadEnvelope` -> `envelope_load_cases` (fixes upstream Bug #1), `CreateNewPrimaryLoad` -> `create_primary_load`, `CreateNewLoadCombination` -> `create_load_combination`, `SetLoadActive` -> `set_load_active`, `AddSelfWeightInXYZ` -> `add_self_weight`, `AddNodalLoad` -> `add_nodal_load`, `AddMemberUniformForce` -> `add_member_uniform_force`, `AddLoadAndFactorToCombination` -> `add_load_and_factor_to_combination`, `CreateLoadEnvelop` -> `create_load_envelope`.
- **Remaining:** 136 methods (member concentrated/linear/trapezoidal/temperature/prestress loads, plate/floor/area/wind/seismic/moving/reference loads, repeat loads, load deletion/queries).

### `OSOutput` (`osoutput.py` -> `crates/staadium-core/src/output.rs`, 14 / 72)

- **Ported:** `GetOutputUnitForDisplacement` -> `output_unit_for_displacement`, `GetOutputUnitForRotation` -> `output_unit_for_rotation`, `GetOutputUnitForForce` -> `output_unit_for_force`, `GetOutputUnitForMoment` -> `output_unit_for_moment`, `GetOutputUnitForStress` -> `output_unit_for_stress`, `AreResultsAvailable` -> `are_results_available`, `GetNodeDisplacements` -> `node_displacements`, `GetSupportReactions` -> `support_reactions`, `GetMemberEndDisplacements` -> `member_end_displacements`, `GetMemberEndForces` -> `member_end_forces`, `GetMinMaxBendingMoment` -> `min_max_bending_moment`, `GetMinMaxShearForce` -> `min_max_shear_force`, `GetMinMaxAxialForce` -> `min_max_axial_force`, `GetMemberSteelDesignRatio` -> `member_steel_design_ratio`.
- **Remaining:** 58 methods (intermediate member forces/stresses/displacements, plate/solid stresses & moments, mode shapes/frequencies, buckling factors, steel/concrete design detail queries, base shear).

### `OSProperty` (`osproperty.py` -> `crates/staadium-core/src/property.rs`, 12 / 202)

- **Ported:** `GetBeamSectionName` -> `beam_section_name`, `GetBeamSectionDisplayName` -> `beam_section_display_name`, `GetBeamMaterialName` -> `beam_material_name`, `GetBetaAngle` -> `beta_angle`, `GetBeamSectionPropertyTypeNo` -> `beam_section_property_type_no`, `GetBeamProperty` -> `beam_property`, `GetBeamPropertyAll` -> `beam_property_all`, `CreateBeamPropertyFromTable` -> `create_beam_property_from_table`, `CreatePlateThicknessProperty` -> `create_plate_thickness_property`, `AssignBeamProperty` -> `assign_beam_property`, `AssignPlateThickness` -> `assign_plate_thickness`, `AssignMaterialToMember` -> `assign_material_to_members`.
- **Remaining:** 190 methods (prismatic/tapered/user-table/built-up sections, member releases, offsets, constants, beta angle assignment, tension/compression/truss/cable specs, material CRUD, plate/solid/surface property queries).

### `OSSupport` (`ossupport.py` -> `crates/staadium-core/src/support.rs`, 11 / 38)

- **Ported:** `GetSupportCount` -> `support_count`, `GetSupportNodes` -> `support_nodes`, `GetSupportType` -> `support_type`, `GetSupportInformation` -> `support_information`, `CreateSupportFixed` -> `create_support_fixed`, `CreateSupportPinned` -> `create_support_pinned`, `CreateSupportFixedBut` -> `create_support_fixed_but`, `AssignSupportToNode` -> `assign_support_to_nodes`, `AssignSupportToEntityList` -> `assign_support_to_entity_list`, `RemoveSupportFromNode` -> `remove_support_from_nodes`, `DeleteSupport` -> `delete_support`.
- **Remaining:** 27 methods (enforced/enforced-but, elastic foundation/mat/plate supports, inclined supports, multilinear/compression/tension-only springs, `GetSupportInformationEx`).

### `OSTable` (`ostable.py`) & `OSView` (`osview.py`)

- `OSTable` (0 / 24): Not yet ported.
- `OSView` (0 / 68): Not yet ported.

//! Wind, seismic, notional, and direct analysis load definitions and assignments.

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, checked_i32_len, out_usize, query_count,
    query_count_with_args,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg};
use crate::types::{
    Asce7Code, Asce7WallWindProfileSpec, Asce7WindDefinitionSpec, BeamId, DirectAnalysisParamType,
    FloorLoadDirection, FloorLoadSpec, GlobalAxis, LoadCaseId, NodeId, NotionalLoadEntry,
    NotionalLoadItem, NotionalSourceLoad, PlateId, SeismicCode, SeismicMemberWeightSpec,
    WallAreaDirection, WindIntensityPoint, WindLoadSpec,
};

use super::Load;

impl Load {
    /// Adds a wind load definition with `type_no` and `name`.
    #[doc(alias = "AddWindDefinition")]
    pub fn add_wind_definition(&self, type_no: i32, name: &str) -> Result<()> {
        let res = self.inner.invoke(
            "AddWindDefinition",
            &[
                InvokeArg::In(ComValue::I32(type_no)),
                InvokeArg::In(ComValue::String(name.to_string())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds wind intensity vs. height points to wind definition `type_no`.
    #[doc(alias = "AddWindIntensity")]
    pub fn add_wind_intensity(&self, type_no: i32, points: &[WindIntensityPoint]) -> Result<()> {
        let intensities: Vec<f64> = points.iter().map(|p| p.intensity).collect();
        let heights: Vec<f64> = points.iter().map(|p| p.height).collect();
        let res = self.inner.invoke(
            "AddWindIntensity",
            &[
                InvokeArg::In(ComValue::I32(type_no)),
                InvokeArg::InByRef(ComValue::F64Array(intensities)),
                InvokeArg::InByRef(ComValue::F64Array(heights)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Assigns `exposure_factor` for wind definition `type_no` to `nodes`.
    #[doc(alias = "AddWindExposure")]
    pub fn add_wind_exposure(
        &self,
        type_no: i32,
        exposure_factor: f64,
        nodes: &[NodeId],
    ) -> Result<()> {
        let raw_nodes = Self::raw_node_ids(nodes);
        let res = self.inner.invoke(
            "AddWindExposure",
            &[
                InvokeArg::In(ComValue::I32(type_no)),
                InvokeArg::In(ComValue::F64(exposure_factor)),
                InvokeArg::InByRef(ComValue::I32Array(raw_nodes)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a wind load to the active load case according to `spec`.
    #[doc(alias = "AddWindLoad")]
    pub fn add_wind_load(&self, spec: &WindLoadSpec) -> Result<()> {
        let res = self.inner.invoke(
            "AddWindLoad",
            &[
                InvokeArg::In(ComValue::I32(spec.type_no)),
                InvokeArg::In(ComValue::I32(spec.direction.as_code())),
                InvokeArg::In(ComValue::F64(spec.factor)),
                InvokeArg::In(ComValue::I32(i32::from(spec.open_structure))),
                InvokeArg::In(ComValue::F64(spec.bounds.y_min)),
                InvokeArg::In(ComValue::F64(spec.bounds.y_max)),
                InvokeArg::In(ComValue::F64(spec.bounds.z_min)),
                InvokeArg::In(ComValue::F64(spec.bounds.z_max)),
                InvokeArg::In(ComValue::F64(spec.bounds.x_min)),
                InvokeArg::In(ComValue::F64(spec.bounds.x_max)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes wind definition `type_no` (pass `0` to delete all wind definitions).
    #[doc(alias = "DeleteWindDefinition")]
    pub fn delete_wind_definition(&self, type_no: i32) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteWindDefinition",
            &[InvokeArg::In(ComValue::I32(type_no))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Generates ASCE 7 wind definition parameters from `spec`.
    ///
    /// Note: unlike `openstaadpy` (which passed `units_data` and `factors_user_input` as
    /// double arrays despite documenting integer arrays), this passes both as `I32Array`.
    #[doc(alias = "AddWindDefinitionASCE7Parameters")]
    pub fn add_wind_definition_asce7(&self, spec: &Asce7WindDefinitionSpec) -> Result<()> {
        let p = &spec.profile;
        let res = self.inner.invoke(
            "AddWindDefinitionASCE7Parameters",
            &[
                InvokeArg::In(ComValue::I32(spec.type_no)),
                InvokeArg::In(ComValue::I32(spec.code.as_code())),
                InvokeArg::In(ComValue::F64(p.wind_speed)),
                InvokeArg::In(ComValue::F64(spec.height_above_sea_level)),
                InvokeArg::In(ComValue::I32(p.building_class.as_code())),
                InvokeArg::In(ComValue::I32(p.structure_type.as_code())),
                InvokeArg::In(ComValue::I32(p.exposure.as_code())),
                InvokeArg::In(ComValue::Bool(p.escarpment)),
                InvokeArg::In(ComValue::I32(p.wall_type.as_code())),
                InvokeArg::In(ComValue::Bool(spec.is_flexible)),
                InvokeArg::In(ComValue::F64Array(p.escarpment_data.to_vec())),
                InvokeArg::In(ComValue::F64Array(p.building_data.to_vec())),
                InvokeArg::In(ComValue::I32Array(p.units_data.to_vec())),
                InvokeArg::In(ComValue::I32Array(spec.factors_user_input.to_vec())),
                InvokeArg::In(ComValue::F64Array(spec.factors.to_vec())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Computes a wall wind pressure profile under ASCE 7 (1995/2002/2010),
    /// returning the number of generated height-intensity points.
    #[doc(alias = "ComputeWallWindPressureProfile")]
    pub fn compute_wall_wind_pressure_profile(
        &self,
        code: Asce7Code,
        spec: &Asce7WallWindProfileSpec,
    ) -> Result<usize> {
        let res = self.inner.invoke(
            "ComputeWallWindPressureProfile",
            &[
                InvokeArg::In(ComValue::I32(code.as_code())),
                InvokeArg::In(ComValue::F64(spec.wind_speed)),
                InvokeArg::In(ComValue::I32(spec.building_class.as_code())),
                InvokeArg::In(ComValue::I32(spec.structure_type.as_code())),
                InvokeArg::In(ComValue::I32(spec.exposure.as_code())),
                InvokeArg::In(ComValue::I32(i32::from(spec.escarpment))),
                InvokeArg::In(ComValue::I32Array(spec.units_data.to_vec())),
                InvokeArg::In(ComValue::F64Array(spec.escarpment_data.to_vec())),
                InvokeArg::In(ComValue::F64Array(spec.building_data.to_vec())),
                InvokeArg::In(ComValue::I32(spec.wall_type.as_code())),
            ],
        )?;
        out_usize(&res.return_value, "ComputeWallWindPressureProfile")
    }

    /// Computes a wall wind pressure profile under ASCE 7-2016,
    /// returning the number of generated height-intensity points.
    #[doc(alias = "ComputeWallWindPressureProfileASCE72016")]
    pub fn compute_wall_wind_pressure_profile_asce7_2016(
        &self,
        height_above_sea_level: f64,
        spec: &Asce7WallWindProfileSpec,
    ) -> Result<usize> {
        let res = self.inner.invoke(
            "ComputeWallWindPressureProfileASCE72016",
            &[
                InvokeArg::In(ComValue::F64(spec.wind_speed)),
                InvokeArg::In(ComValue::F64(height_above_sea_level)),
                InvokeArg::In(ComValue::I32(spec.building_class.as_code())),
                InvokeArg::In(ComValue::I32(spec.structure_type.as_code())),
                InvokeArg::In(ComValue::I32(spec.exposure.as_code())),
                InvokeArg::In(ComValue::I32(i32::from(spec.escarpment))),
                InvokeArg::In(ComValue::I32Array(spec.units_data.to_vec())),
                InvokeArg::In(ComValue::F64Array(spec.escarpment_data.to_vec())),
                InvokeArg::In(ComValue::F64Array(spec.building_data.to_vec())),
                InvokeArg::In(ComValue::I32(spec.wall_type.as_code())),
            ],
        )?;
        out_usize(&res.return_value, "ComputeWallWindPressureProfileASCE72016")
    }

    /// Adds a seismic definition for `code` with default parameters.
    #[doc(alias = "AddSeismicDefinition")]
    pub fn add_seismic_definition(
        &self,
        code: SeismicCode,
        accidental_torsion: bool,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AddSeismicDefinition",
            &[
                InvokeArg::In(ComValue::I32(code.as_code())),
                InvokeArg::In(ComValue::I32(i32::from(accidental_torsion))),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds self-weight with `weight_factor` to the active seismic definition.
    #[doc(alias = "AddSeismicDefSelfWeight")]
    pub fn add_seismic_def_self_weight(&self, weight_factor: f64) -> Result<()> {
        let res = self.inner.invoke(
            "AddSeismicDefSelfWeight",
            &[InvokeArg::In(ComValue::F64(weight_factor))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds uniform or concentrated member weight to the seismic definition.
    #[doc(alias = "AddSeismicDefMemberWeight")]
    pub fn add_seismic_def_member_weight(&self, spec: &SeismicMemberWeightSpec) -> Result<()> {
        let raw_beams = Self::raw_beam_ids(&spec.members);
        let res = self.inner.invoke(
            "AddSeismicDefMemberWeight",
            &[
                InvokeArg::In(ComValue::I32(spec.seismic_code.as_code())),
                InvokeArg::In(ComValue::I32(spec.kind.as_code())),
                InvokeArg::In(ComValue::F64(spec.weight)),
                InvokeArg::In(ComValue::F64(spec.start_dist)),
                InvokeArg::In(ComValue::F64(spec.end_dist)),
                InvokeArg::In(ComValue::I32Array(raw_beams)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds joint weight to the seismic definition for `nodes`.
    #[doc(alias = "AddSeismicDefJointWeight")]
    pub fn add_seismic_def_joint_weight(&self, weight: f64, nodes: &[NodeId]) -> Result<()> {
        let raw_nodes = Self::raw_node_ids(nodes);
        let res = self.inner.invoke(
            "AddSeismicDefJointWeight",
            &[
                InvokeArg::In(ComValue::F64(weight)),
                InvokeArg::In(ComValue::I32Array(raw_nodes)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds plate element pressure weight to the seismic definition for `plates`.
    #[doc(alias = "AddSeismicDefElementWeight")]
    pub fn add_seismic_def_element_weight(&self, pressure: f64, plates: &[PlateId]) -> Result<()> {
        let raw_plates = Self::raw_plate_ids(plates);
        let res = self.inner.invoke(
            "AddSeismicDefElementWeight",
            &[
                InvokeArg::In(ComValue::F64(pressure)),
                InvokeArg::In(ComValue::I32Array(raw_plates)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds floor weight to the seismic definition according to `spec`.
    #[doc(alias = "AddSeismicDefFloorWeight")]
    pub fn add_seismic_def_floor_weight(&self, spec: &FloorLoadSpec) -> Result<()> {
        let res = self.inner.invoke(
            "AddSeismicDefFloorWeight",
            &Self::floor_load_spec_args(spec),
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Adds a seismic load along `direction` with `factor` to the active load case.
    #[doc(alias = "AddSeismicLoad")]
    pub fn add_seismic_load(&self, direction: FloorLoadDirection, factor: f64) -> Result<()> {
        let res = self.inner.invoke(
            "AddSeismicLoad",
            &[
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(factor)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds IS 1893-2016 wall area `(length, width)` pairs to the seismic definition.
    #[doc(alias = "AddSeismicDefWallArea")]
    pub fn add_seismic_def_wall_area(
        &self,
        seismic_type: i32,
        direction: WallAreaDirection,
        length_width_pairs: &[(f64, f64)],
    ) -> Result<()> {
        let mut flat = Vec::with_capacity(length_width_pairs.len() * 2);
        for &(length, width) in length_width_pairs {
            flat.push(length);
            flat.push(width);
        }
        let res = self.inner.invoke(
            "AddSeismicDefWallArea",
            &[
                InvokeArg::In(ComValue::I32(seismic_type)),
                InvokeArg::In(ComValue::String(direction.as_str().to_string())),
                InvokeArg::InByRef(ComValue::F64Array(flat)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Modifies or adds seismic definition parameter `name` with `value`.
    #[doc(alias = "ModifySeismicDefinitionParams")]
    pub fn modify_seismic_definition_param(&self, name: &str, value: f64) -> Result<()> {
        let res = self.inner.invoke(
            "ModifySeismicDefinitionParams",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::F64(value)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a notional load combining `primary_entries` and `reference_entries`
    /// to the active load case.
    #[doc(alias = "AddNotionalLoad")]
    pub fn add_notional_load(
        &self,
        primary_entries: &[NotionalLoadEntry],
        reference_entries: &[NotionalLoadEntry],
    ) -> Result<()> {
        let (p_cases, p_factors, p_dirs) = Self::split_notional_entries(primary_entries);
        let (r_cases, r_factors, r_dirs) = Self::split_notional_entries(reference_entries);
        let res = self.inner.invoke(
            "AddNotionalLoad",
            &[
                InvokeArg::InByRef(ComValue::I32Array(p_cases)),
                InvokeArg::InByRef(ComValue::F64Array(p_factors)),
                InvokeArg::InByRef(ComValue::I32Array(p_dirs)),
                InvokeArg::InByRef(ComValue::I32Array(r_cases)),
                InvokeArg::InByRef(ComValue::F64Array(r_factors)),
                InvokeArg::InByRef(ComValue::I32Array(r_dirs)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the number of notional load items in the active load case.
    #[doc(alias = "GetNotionalLoadCount")]
    pub fn notional_load_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNotionalLoadCount")
    }

    /// Returns the number of entries in the notional load at 1-based `index`.
    #[doc(alias = "GetNoLoadFactorDirectionInNotionalLoad")]
    pub fn notional_load_entry_count(&self, index: usize) -> Result<usize> {
        let idx = checked_i32_len(index, "index")?;
        query_count_with_args(
            &*self.inner,
            "GetNoLoadFactorDirectionInNotionalLoad",
            &[InvokeArg::In(ComValue::I32(idx))],
        )
    }

    /// Returns the entries for the notional load at 1-based `index`.
    ///
    /// Unlike `openstaadpy` (which allocated a `double` SAFEARRAY for `VT_I4` load case IDs),
    /// this allocates `ArrayOutKind::I32` for load cases.
    #[doc(alias = "GetNotionalLoadByIndex")]
    pub fn notional_load_by_index(&self, index: usize) -> Result<Vec<NotionalLoadItem>> {
        let idx = checked_i32_len(index, "index")?;
        let count = self.notional_load_entry_count(index)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetNotionalLoadByIndex",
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
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetNotionalLoadByIndex", 3)?;
        let raw_cases = outs.remove(0).into_i32_array("GetNotionalLoadByIndex")?;
        let factors = outs.remove(0).into_f64_array("GetNotionalLoadByIndex")?;
        let raw_dirs = outs.remove(0).into_i32_array("GetNotionalLoadByIndex")?;

        let mut items = Vec::with_capacity(count);
        for i in 0..raw_cases.len().min(factors.len()).min(raw_dirs.len()) {
            let direction = match raw_dirs[i] {
                1 | 4 => GlobalAxis::X,
                2 | 5 => GlobalAxis::Y,
                3 | 6 => GlobalAxis::Z,
                other => {
                    return Err(Error::TypeMismatch {
                        operation: "GetNotionalLoadByIndex",
                        expected: "notional direction code 1..=6",
                        actual: other.to_string(),
                    });
                }
            };
            let raw_id = raw_cases[i];
            let source = if raw_id < 0 {
                NotionalSourceLoad::Reference(LoadCaseId(raw_id.saturating_abs()))
            } else {
                NotionalSourceLoad::Primary(LoadCaseId(raw_id))
            };
            items.push(NotionalLoadItem {
                direction,
                source,
                factor: factors[i],
            });
        }
        Ok(items)
    }

    /// Adds a Direct Analysis definition parameter (`FLEX` or `AXIAL`) for `beams`.
    #[doc(alias = "AddDirectAnalysisDefinitionParameter")]
    pub fn add_direct_analysis_parameter(
        &self,
        param_type: DirectAnalysisParamType,
        beams: &[BeamId],
        value: f64,
    ) -> Result<()> {
        let raw_beams = Self::raw_beam_ids(beams);
        let res = self.inner.invoke(
            "AddDirectAnalysisDefinitionParameter",
            &[
                InvokeArg::In(ComValue::I32(param_type.as_code())),
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::F64(value)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes Direct Analysis definition parameters of `param_type` (`Flex` or `Axial`).
    #[doc(alias = "DeleteDirectAnalysisDefinitionParameter")]
    pub fn delete_direct_analysis_parameter(
        &self,
        param_type: DirectAnalysisParamType,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteDirectAnalysisDefinitionParameter",
            &[InvokeArg::In(ComValue::I32(param_type.as_code()))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Deletes the entire Direct Analysis definition from the model.
    #[doc(alias = "DeleteDirectAnalysisDefinition")]
    pub fn delete_direct_analysis_definition(&self) -> Result<()> {
        let res = self.inner.invoke("DeleteDirectAnalysisDefinition", &[])?;
        check_truthy_status(&res.return_value)
    }

    fn split_notional_entries(entries: &[NotionalLoadEntry]) -> (Vec<i32>, Vec<f64>, Vec<i32>) {
        let cases = entries.iter().map(|e| e.load_case.get()).collect();
        let factors = entries.iter().map(|e| e.factor).collect();
        let dirs = entries.iter().map(|e| e.direction.as_code()).collect();
        (cases, factors, dirs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::{ComObject, InvokeResult};
    use crate::types::{
        Asce7BuildingClass, Asce7StructureType, AxisBounds3, NotionalLoadDirection,
        SeismicMemberWeightCode, SeismicMemberWeightKind, WindDirection, WindExposureCategory,
        WindWallType,
    };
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
    fn manages_wind_definitions_profiles_and_loads() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        for method in [
            "AddWindDefinition",
            "AddWindIntensity",
            "AddWindExposure",
            "AddWindLoad",
            "AddWindDefinitionASCE7Parameters",
        ] {
            load_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Bool(true),
                    out_values: vec![],
                }),
            )?;
        }
        load_mock.push_response(
            "ComputeWallWindPressureProfile",
            Ok(InvokeResult {
                return_value: ComValue::I32(10),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "ComputeWallWindPressureProfileASCE72016",
            Ok(InvokeResult {
                return_value: ComValue::I32(12),
                out_values: vec![],
            }),
        )?;
        load_mock.push_response(
            "DeleteWindDefinition",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.add_wind_definition(1, "WIND1")?;
        load.add_wind_intensity(
            1,
            &[WindIntensityPoint {
                intensity: 1.5,
                height: 10.0,
            }],
        )?;
        load.add_wind_exposure(1, 1.0, &[NodeId(1), NodeId(2)])?;
        load.add_wind_load(&WindLoadSpec {
            type_no: 1,
            direction: WindDirection::GlobalX,
            factor: 1.0,
            open_structure: false,
            bounds: AxisBounds3 {
                x_min: 0.0,
                x_max: 10.0,
                y_min: 0.0,
                y_max: 10.0,
                z_min: 0.0,
                z_max: 10.0,
            },
        })?;
        let profile = Asce7WallWindProfileSpec {
            wind_speed: 110.0,
            building_class: Asce7BuildingClass::CategoryII,
            structure_type: Asce7StructureType::Building,
            exposure: WindExposureCategory::C,
            escarpment: false,
            units_data: [0; 8],
            escarpment_data: [0.0; 4],
            building_data: [0.0; 7],
            wall_type: WindWallType::Windward,
        };
        load.add_wind_definition_asce7(&Asce7WindDefinitionSpec {
            type_no: 2,
            code: Asce7Code::Asce7_2016,
            height_above_sea_level: 100.0,
            is_flexible: false,
            profile,
            factors_user_input: [0; 8],
            factors: [1.0; 8],
        })?;
        assert_eq!(
            load.compute_wall_wind_pressure_profile(Asce7Code::Asce7_2010, &profile)?,
            10
        );
        assert_eq!(
            load.compute_wall_wind_pressure_profile_asce7_2016(100.0, &profile)?,
            12
        );
        load.delete_wind_definition(1)?;
        Ok(())
    }

    #[test]
    fn manages_seismic_definitions_and_weights() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        for method in [
            "AddSeismicDefinition",
            "AddSeismicDefSelfWeight",
            "AddSeismicDefMemberWeight",
            "AddSeismicDefJointWeight",
            "AddSeismicDefElementWeight",
        ] {
            load_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Bool(true),
                    out_values: vec![],
                }),
            )?;
        }
        for method in [
            "AddSeismicLoad",
            "AddSeismicDefWallArea",
            "ModifySeismicDefinitionParams",
        ] {
            load_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::I32(0),
                    out_values: vec![],
                }),
            )?;
        }

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.add_seismic_definition(SeismicCode::Is1893_2016, true)?;
        load.add_seismic_def_self_weight(1.0)?;
        load.add_seismic_def_member_weight(&SeismicMemberWeightSpec {
            seismic_code: SeismicMemberWeightCode::AutoDetect,
            kind: SeismicMemberWeightKind::Uniform,
            weight: 5.0,
            start_dist: 0.0,
            end_dist: 4.0,
            members: vec![BeamId(1)],
        })?;
        load.add_seismic_def_joint_weight(10.0, &[NodeId(1)])?;
        load.add_seismic_def_element_weight(2.0, &[PlateId(1)])?;
        load.add_seismic_def_wall_area(12, WallAreaDirection::X, &[(4.0, 0.25)])?;
        load.modify_seismic_definition_param("ZONE", 0.24)?;
        load.add_seismic_load(FloorLoadDirection::GlobalX, 1.0)?;
        Ok(())
    }

    #[test]
    fn manages_notional_and_direct_analysis() -> Result<()> {
        let load_mock = MockObject::new("OSLoad");
        load_mock.push_response(
            "AddNotionalLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        for method in [
            "AddDirectAnalysisDefinitionParameter",
            "DeleteDirectAnalysisDefinitionParameter",
            "DeleteDirectAnalysisDefinition",
        ] {
            load_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Bool(true),
                    out_values: vec![],
                }),
            )?;
        }
        load_mock.push_response(
            "GetNoLoadFactorDirectionInNotionalLoad",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        load_mock.set_handler("GetNotionalLoadByIndex", |args| {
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
                    },
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 2
                    },
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32Array(vec![1, -2]),
                    ComValue::F64Array(vec![0.002, 0.003]),
                    ComValue::I32Array(vec![1, 3]),
                ],
            })
        })?;

        let staad = setup_staad_with_load(&load_mock)?;
        let load = staad.load()?;

        load.add_notional_load(
            &[NotionalLoadEntry {
                load_case: LoadCaseId(1),
                factor: 0.002,
                direction: NotionalLoadDirection::X,
            }],
            &[],
        )?;
        assert_eq!(
            load.notional_load_by_index(1)?,
            vec![
                NotionalLoadItem {
                    direction: GlobalAxis::X,
                    source: NotionalSourceLoad::Primary(LoadCaseId(1)),
                    factor: 0.002,
                },
                NotionalLoadItem {
                    direction: GlobalAxis::Z,
                    source: NotionalSourceLoad::Reference(LoadCaseId(2)),
                    factor: 0.003,
                },
            ]
        );
        load.add_direct_analysis_parameter(DirectAnalysisParamType::Flex, &[BeamId(1)], 0.8)?;
        load.delete_direct_analysis_parameter(DirectAnalysisParamType::Flex)?;
        load.delete_direct_analysis_definition()?;
        Ok(())
    }
}

//! Plate and solid finite-element stress, moment, and cut-line resultant queries.

use crate::error::{Error, Result};
use crate::helpers::{check_truthy_status, checked_i32_len, vec_into_fixed};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, InvokeResult, ScalarOutKind};
use crate::types::{
    CutLineSpec, Force6, LoadCaseId, NodeId, PlateCenterForces, PlateCenterMoments,
    PlateCenterStressesAndMoments, PlateId, PlateNormalPrincipalStresses, PlatePointStresses,
    PlatePrincipalStressesAndAngles, PlateVonMisesStresses, Point3, SolidId, SolidNormalStresses,
    SolidPrincipalStresses, SolidShearStresses,
};

use super::Output;

impl Output {
    /// Returns center shear stresses, moments, and membrane stresses for `plate` under `load_case`.
    #[doc(alias = "GetAllPlateCenterStressesAndMoments")]
    pub fn plate_center_stresses_and_moments(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<PlateCenterStressesAndMoments> {
        let [sqx, sqy, mx, my, mxy, sx, sy, sxy] = self.query_f64_fixed::<8>(
            "GetAllPlateCenterStressesAndMoments",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 8,
                },
            ],
        )?;
        Ok(PlateCenterStressesAndMoments {
            sqx,
            sqy,
            mx,
            my,
            mxy,
            sx,
            sy,
            sxy,
        })
    }

    /// Returns top/bottom in-plane normal principal stresses at the center of `plate`
    /// under `load_case`.
    #[doc(alias = "GetPlateCenterNormalPrincipalStresses")]
    pub fn plate_center_normal_principal_stresses(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<PlateNormalPrincipalStresses> {
        let res = self.inner.invoke(
            "GetPlateCenterNormalPrincipalStresses",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetPlateCenterNormalPrincipalStresses", 4)?;
        Ok(PlateNormalPrincipalStresses {
            top_max: outs[0].as_f64("GetPlateCenterNormalPrincipalStresses")?,
            top_min: outs[1].as_f64("GetPlateCenterNormalPrincipalStresses")?,
            bottom_max: outs[2].as_f64("GetPlateCenterNormalPrincipalStresses")?,
            bottom_min: outs[3].as_f64("GetPlateCenterNormalPrincipalStresses")?,
        })
    }

    /// Returns center shear and membrane stresses `[SQX, SQY, SX, SY, SXY]` for `plate`
    /// under `load_case`.
    #[doc(alias = "GetAllPlateCenterForces")]
    pub fn plate_center_forces(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<PlateCenterForces> {
        let [sqx, sqy, sx, sy, sxy] = self.query_f64_fixed::<5>(
            "GetAllPlateCenterForces",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 5,
                },
            ],
        )?;
        Ok(PlateCenterForces {
            sqx,
            sqy,
            sx,
            sy,
            sxy,
        })
    }

    /// Returns center moments `[MX, MY, MXY]` for `plate` under `load_case`.
    #[doc(alias = "GetAllPlateCenterMoments")]
    pub fn plate_center_moments(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<PlateCenterMoments> {
        let [mx, my, mxy] = self.query_f64_fixed::<3>(
            "GetAllPlateCenterMoments",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        Ok(PlateCenterMoments { mx, my, mxy })
    }

    /// Returns center principal stresses, max shear stresses, and angles for `plate` under `load_case`.
    #[doc(alias = "GetAllPlateCenterPrincipalStressesAndAngles")]
    pub fn plate_center_principal_stresses_and_angles(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<PlatePrincipalStressesAndAngles> {
        let [
            top_max_principal,
            top_min_principal,
            top_max_shear,
            bottom_max_principal,
            bottom_min_principal,
            bottom_max_shear,
            top_angle,
            bottom_angle,
        ] = self.query_f64_fixed::<8>(
            "GetAllPlateCenterPrincipalStressesAndAngles",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 8,
                },
            ],
        )?;
        Ok(PlatePrincipalStressesAndAngles {
            top_max_principal,
            top_min_principal,
            top_max_shear,
            bottom_max_principal,
            bottom_min_principal,
            bottom_max_shear,
            top_angle,
            bottom_angle,
        })
    }

    /// Returns center principal stresses and angles via `GetAllPlateCenterPrincipalStressesAndAnglesEx`.
    #[doc(alias = "GetAllPlateCenterPrincipalStressesAndAnglesEx")]
    pub fn plate_center_principal_stresses_and_angles_ex(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<PlatePrincipalStressesAndAngles> {
        let res = self.inner.invoke(
            "GetAllPlateCenterPrincipalStressesAndAnglesEx",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 2,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) =
            res.into_out_values("GetAllPlateCenterPrincipalStressesAndAnglesEx", 2)?;
        let angles_vec = outs
            .remove(1)
            .into_f64_array("GetAllPlateCenterPrincipalStressesAndAnglesEx")?;
        let stresses_vec = outs
            .remove(0)
            .into_f64_array("GetAllPlateCenterPrincipalStressesAndAnglesEx")?;
        let [
            top_max_principal,
            top_min_principal,
            top_max_shear,
            bottom_max_principal,
            bottom_min_principal,
            bottom_max_shear,
        ] = vec_into_fixed(
            stresses_vec,
            "GetAllPlateCenterPrincipalStressesAndAnglesEx",
        )?;
        let [top_angle, bottom_angle] =
            vec_into_fixed(angles_vec, "GetAllPlateCenterPrincipalStressesAndAnglesEx")?;
        Ok(PlatePrincipalStressesAndAngles {
            top_max_principal,
            top_min_principal,
            top_max_shear,
            bottom_max_principal,
            bottom_min_principal,
            bottom_max_shear,
            top_angle,
            bottom_angle,
        })
    }

    /// Returns top and bottom Von Mises stresses at the center of `plate` under `load_case`.
    #[doc(alias = "GetPlateCenterVonMisesStresses")]
    pub fn plate_center_von_mises_stresses(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<PlateVonMisesStresses> {
        let (top, bottom) = self.query_f64_pair(
            "GetPlateCenterVonMisesStresses",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        Ok(PlateVonMisesStresses { top, bottom })
    }

    /// Returns nodal corner forces `[FX, FY, FZ, MX, MY, MZ]` for `plate` at `corner_node`
    /// under `load_case`.
    #[doc(alias = "GetPlateCornerForces")]
    pub fn plate_corner_forces(
        &self,
        plate: impl Into<PlateId>,
        corner_node: impl Into<NodeId>,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<Force6> {
        let values = self.query_f64_fixed::<6>(
            "GetPlateCornerForces",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(corner_node.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        Ok(Self::parse_force6(values))
    }

    /// Returns all 32 stress/force/moment components on `plate` at global `stress_point` with
    /// orientation `facing_point` under `load_case`.
    #[doc(alias = "GetPlateStressAtPoint")]
    pub fn plate_stress_at_point(
        &self,
        plate: impl Into<PlateId>,
        load_case: impl Into<LoadCaseId>,
        stress_point: Point3,
        facing_point: Point3,
    ) -> Result<PlatePointStresses> {
        let v = self.query_f64_fixed::<32>(
            "GetPlateStressAtPoint",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::InByRef(ComValue::F64Array(vec![
                    stress_point.x,
                    stress_point.y,
                    stress_point.z,
                ])),
                InvokeArg::InByRef(ComValue::F64Array(vec![
                    facing_point.x,
                    facing_point.y,
                    facing_point.z,
                ])),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 32,
                },
            ],
        )?;
        Ok(PlatePointStresses {
            none: v[0],
            max_abs: v[1],
            top_max: v[2],
            top_min: v[3],
            top_tau_max: v[4],
            bot_max: v[5],
            bot_min: v[6],
            bot_tau_max: v[7],
            max_vm: v[8],
            vm_top_max: v[9],
            vm_bot_max: v[10],
            max_tresca: v[11],
            top_tresca: v[12],
            bot_tresca: v[13],
            fx: v[14],
            fy: v[15],
            fxy: v[16],
            mx: v[17],
            my: v[18],
            mz: v[19],
            qx: v[20],
            qy: v[21],
            global: v[22],
            global_membrane_stresses: v[23],
            global_shear_stresses: v[24],
            base_pres: v[25],
            comb_x_top: v[26],
            comb_y_top: v[27],
            comb_xy_top: v[28],
            comb_x_bot: v[29],
            comb_y_bot: v[30],
            comb_xy_bot: v[31],
        })
    }

    fn decode_cut_line_forces(
        res: InvokeResult,
        expected_rows: usize,
        method: &'static str,
    ) -> Result<Vec<Force6>> {
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values(method, 1)?;
        let (rows, cols, data) = outs.remove(0).into_f64_array_2d(method)?;
        if rows != expected_rows || cols != 6 || data.len() != expected_rows * 6 {
            return Err(Error::TypeMismatch {
                operation: method,
                expected: "2D f64 array with 6 columns per load case",
                actual: format!("rows={rows}, cols={cols}, len={}", data.len()),
            });
        }
        Ok(data
            .chunks_exact(6)
            .map(|row| Self::parse_force6([row[0], row[1], row[2], row[3], row[4], row[5]]))
            .collect())
    }

    /// Returns resultant forces `[FX, FY, FZ, MX, MY, MZ]` along a cut line across `plates`
    /// for each load case in `load_cases`.
    #[doc(alias = "GetResultantForceAlongLineForPlateList")]
    pub fn resultant_force_along_line_for_plate_list(
        &self,
        plates: &[PlateId],
        load_cases: &[LoadCaseId],
        line: CutLineSpec,
    ) -> Result<Vec<Force6>> {
        if plates.is_empty() || load_cases.is_empty() {
            return Ok(Vec::new());
        }
        let n_plates = checked_i32_len(plates.len(), "plates")?;
        let raw_plates: Vec<i32> = plates.iter().map(|p| p.get()).collect();
        let raw_loads: Vec<i32> = load_cases.iter().map(|l| l.get()).collect();
        let res = self.inner.invoke(
            "GetResultantForceAlongLineForPlateList",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_plates)),
                InvokeArg::In(ComValue::I32(n_plates)),
                InvokeArg::InByRef(ComValue::I32Array(raw_loads)),
                InvokeArg::InByRef(ComValue::F64Array(vec![
                    line.start_point.x,
                    line.start_point.y,
                    line.start_point.z,
                ])),
                InvokeArg::InByRef(ComValue::F64Array(vec![
                    line.end_point.x,
                    line.end_point.y,
                    line.end_point.z,
                ])),
                InvokeArg::In(ComValue::I32(line.coordinate_system.as_code())),
                InvokeArg::In(ComValue::I32(line.origin_node.get())),
                InvokeArg::In(ComValue::I32(line.second_node.get())),
                InvokeArg::In(ComValue::I32(line.third_node.get())),
                InvokeArg::OutArray2D {
                    kind: ArrayOutKind::F64,
                    rows: load_cases.len(),
                    cols: 6,
                },
            ],
        )?;
        Self::decode_cut_line_forces(
            res,
            load_cases.len(),
            "GetResultantForceAlongLineForPlateList",
        )
    }

    /// Returns resultant forces `[FX, FY, FZ, MX, MY, MZ]` along a cut line across parametric
    /// surface `surface_name` for each load case in `load_cases`.
    #[doc(alias = "GetResultantForceAlongLineForParametricSurface")]
    pub fn resultant_force_along_line_for_parametric_surface(
        &self,
        surface_name: &str,
        load_cases: &[LoadCaseId],
        line: CutLineSpec,
    ) -> Result<Vec<Force6>> {
        if load_cases.is_empty() {
            return Ok(Vec::new());
        }
        let raw_loads: Vec<i32> = load_cases.iter().map(|l| l.get()).collect();
        let res = self.inner.invoke(
            "GetResultantForceAlongLineForParametricSurface",
            &[
                InvokeArg::In(ComValue::String(surface_name.to_string())),
                InvokeArg::InByRef(ComValue::I32Array(raw_loads)),
                InvokeArg::InByRef(ComValue::F64Array(vec![
                    line.start_point.x,
                    line.start_point.y,
                    line.start_point.z,
                ])),
                InvokeArg::InByRef(ComValue::F64Array(vec![
                    line.end_point.x,
                    line.end_point.y,
                    line.end_point.z,
                ])),
                InvokeArg::In(ComValue::I32(line.coordinate_system.as_code())),
                InvokeArg::In(ComValue::I32(line.origin_node.get())),
                InvokeArg::In(ComValue::I32(line.second_node.get())),
                InvokeArg::In(ComValue::I32(line.third_node.get())),
                InvokeArg::OutArray2D {
                    kind: ArrayOutKind::F64,
                    rows: load_cases.len(),
                    cols: 6,
                },
            ],
        )?;
        Self::decode_cut_line_forces(
            res,
            load_cases.len(),
            "GetResultantForceAlongLineForParametricSurface",
        )
    }

    /// Returns solid normal stresses `[SXX, SYY, SZZ]` at `corner` of `solid` under `load_case`.
    #[doc(alias = "GetAllSolidNormalStresses")]
    pub fn solid_normal_stresses(
        &self,
        solid: impl Into<SolidId>,
        corner: i32,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<SolidNormalStresses> {
        let [sxx, syy, szz] = self.query_f64_fixed::<3>(
            "GetAllSolidNormalStresses",
            &[
                InvokeArg::In(ComValue::I32(solid.into().get())),
                InvokeArg::In(ComValue::I32(corner)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        Ok(SolidNormalStresses { sxx, syy, szz })
    }

    /// Returns solid shear stresses `[SXY, SYZ, SZX]` at `corner` of `solid` under `load_case`.
    #[doc(alias = "GetAllSolidShearStresses")]
    pub fn solid_shear_stresses(
        &self,
        solid: impl Into<SolidId>,
        corner: i32,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<SolidShearStresses> {
        let [sxy, syz, szx] = self.query_f64_fixed::<3>(
            "GetAllSolidShearStresses",
            &[
                InvokeArg::In(ComValue::I32(solid.into().get())),
                InvokeArg::In(ComValue::I32(corner)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        Ok(SolidShearStresses { sxy, syz, szx })
    }

    /// Returns solid principal stresses `[S1, S2, S3]` at `corner` of `solid` under `load_case`.
    #[doc(alias = "GetAllSolidPrincipalStresses")]
    pub fn solid_principal_stresses(
        &self,
        solid: impl Into<SolidId>,
        corner: i32,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<SolidPrincipalStresses> {
        let [s1, s2, s3] = self.query_f64_fixed::<3>(
            "GetAllSolidPrincipalStresses",
            &[
                InvokeArg::In(ComValue::I32(solid.into().get())),
                InvokeArg::In(ComValue::I32(corner)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        Ok(SolidPrincipalStresses { s1, s2, s3 })
    }

    /// Returns the solid Von Mises stress at `corner` of `solid` under `load_case`.
    #[doc(alias = "GetAllSolidVonMisesStresses")]
    pub fn solid_von_mises_stresses(
        &self,
        solid: impl Into<SolidId>,
        corner: i32,
        load_case: impl Into<LoadCaseId>,
    ) -> Result<f64> {
        self.query_scalar_f64(
            "GetAllSolidVonMisesStresses",
            &[
                InvokeArg::In(ComValue::I32(solid.into().get())),
                InvokeArg::In(ComValue::I32(corner)),
                InvokeArg::In(ComValue::I32(load_case.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockObject;
    use crate::output::test_support::setup_staad_with_output;
    use crate::types::CoordinateSystem;

    #[test]
    fn queries_plate_center_and_corner_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetAllPlateCenterStressesAndMoments",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![
                    1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
                ])],
            }),
        )?;
        out_mock.push_response(
            "GetPlateCenterNormalPrincipalStresses",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64(12.0),
                    ComValue::F64(-4.0),
                    ComValue::F64(9.0),
                    ComValue::F64(-6.0),
                ],
            }),
        )?;
        out_mock.push_response(
            "GetAllPlateCenterForces",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![1.0, 2.0, 3.0, 4.0, 5.0])],
            }),
        )?;
        out_mock.push_response(
            "GetAllPlateCenterMoments",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![10.0, 20.0, 3.5])],
            }),
        )?;
        out_mock.push_response(
            "GetAllPlateCenterPrincipalStressesAndAngles",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![
                    15.0, -5.0, 10.0, 12.0, -4.0, 8.0, 30.0, -15.0,
                ])],
            }),
        )?;
        out_mock.push_response(
            "GetAllPlateCenterPrincipalStressesAndAnglesEx",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64Array(vec![15.0, -5.0, 10.0, 12.0, -4.0, 8.0]),
                    ComValue::F64Array(vec![30.0, -15.0]),
                ],
            }),
        )?;
        out_mock.push_response(
            "GetPlateCenterVonMisesStresses",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(18.5), ComValue::F64(14.2)],
            }),
        )?;
        out_mock.push_response(
            "GetPlateCornerForces",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        let sm = out.plate_center_stresses_and_moments(1, 1)?;
        assert!((sm.sxy - 8.0).abs() < f64::EPSILON);

        let np = out.plate_center_normal_principal_stresses(1, 1)?;
        assert!((np.bottom_min - (-6.0)).abs() < f64::EPSILON);

        let pf = out.plate_center_forces(1, 1)?;
        assert!((pf.sxy - 5.0).abs() < f64::EPSILON);

        let pm = out.plate_center_moments(1, 1)?;
        assert!((pm.mxy - 3.5).abs() < f64::EPSILON);

        let pa = out.plate_center_principal_stresses_and_angles(1, 1)?;
        let pa_ex = out.plate_center_principal_stresses_and_angles_ex(1, 1)?;
        assert_eq!(pa, pa_ex);

        let vm = out.plate_center_von_mises_stresses(1, 1)?;
        assert!((vm.top - 18.5).abs() < f64::EPSILON);

        let corner = out.plate_corner_forces(1, 2, 1)?;
        assert!((corner.mz - 6.0).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn queries_plate_point_and_cut_line_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        let point_vals: Vec<f64> = (0..32).map(f64::from).collect();
        out_mock.push_response(
            "GetPlateStressAtPoint",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(point_vals)],
            }),
        )?;
        out_mock.push_response(
            "GetResultantForceAlongLineForPlateList",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array2D {
                    rows: 2,
                    cols: 6,
                    data: vec![
                        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
                    ],
                }],
            }),
        )?;
        out_mock.push_response(
            "GetResultantForceAlongLineForParametricSurface",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array2D {
                    rows: 1,
                    cols: 6,
                    data: vec![10.0, 20.0, 30.0, 40.0, 50.0, 60.0],
                }],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        let pt = out.plate_stress_at_point(
            1,
            1,
            Point3::new(1.5, 0.0, 1.5),
            Point3::new(1.5, 0.0, 0.0),
        )?;
        assert!((pt.comb_xy_bot - 31.0).abs() < f64::EPSILON);

        let line = CutLineSpec {
            start_point: Point3::new(0.0, 0.0, 0.0),
            end_point: Point3::new(5.0, 0.0, 0.0),
            coordinate_system: CoordinateSystem::Global,
            origin_node: NodeId(1),
            second_node: NodeId(2),
            third_node: NodeId(3),
        };
        assert_eq!(
            out.resultant_force_along_line_for_plate_list(&[], &[LoadCaseId(1)], line)?,
            Vec::new()
        );
        assert_eq!(
            out.resultant_force_along_line_for_parametric_surface("WALL 1", &[], line)?,
            Vec::new()
        );
        let cut_plates = out.resultant_force_along_line_for_plate_list(
            &[PlateId(1), PlateId(2)],
            &[LoadCaseId(1), LoadCaseId(2)],
            line,
        )?;
        assert_eq!(cut_plates.len(), 2);
        assert!((cut_plates[1].mz - 12.0).abs() < f64::EPSILON);

        let cut_surf = out.resultant_force_along_line_for_parametric_surface(
            "WALL 1",
            &[LoadCaseId(1)],
            line,
        )?;
        assert_eq!(cut_surf.len(), 1);
        assert!((cut_surf[0].mz - 60.0).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn queries_solid_outputs() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        out_mock.push_response(
            "GetAllSolidNormalStresses",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![100.0, 200.0, -50.0])],
            }),
        )?;
        out_mock.push_response(
            "GetAllSolidShearStresses",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![10.0, 20.0, 30.0])],
            }),
        )?;
        out_mock.push_response(
            "GetAllSolidPrincipalStresses",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64Array(vec![250.0, 50.0, -80.0])],
            }),
        )?;
        out_mock.push_response(
            "GetAllSolidVonMisesStresses",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(295.0)],
            }),
        )?;

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;

        let sn = out.solid_normal_stresses(1, 1, 1)?;
        assert!((sn.szz - (-50.0)).abs() < f64::EPSILON);
        let ss = out.solid_shear_stresses(1, 1, 1)?;
        assert!((ss.szx - 30.0).abs() < f64::EPSILON);
        let sp = out.solid_principal_stresses(1, 1, 1)?;
        assert!((sp.s1 - 250.0).abs() < f64::EPSILON);
        let svm = out.solid_von_mises_stresses(1, 1, 1)?;
        assert!((svm - 295.0).abs() < f64::EPSILON);
        Ok(())
    }
}

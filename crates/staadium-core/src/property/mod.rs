//! `OpenSTAAD` `Property` automation wrapper.
//!
//! Fixes upstream `openstaadpy` bugs documented in `UPSTREAM_BUGS.md`.

mod attributes;
mod materials;
mod plates_solids;
mod sections;
mod specs;
mod upt;

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{check_optional_status, check_truthy_status, query_count_with_args};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{BeamId, MemberSpecId, PropertyId, UptTableId};

/// Wrapper around `OpenSTAAD`'s `Property` COM sub-object (`staad.Property`).
#[derive(Debug, Clone)]
pub struct Property {
    pub(super) inner: Rc<dyn ComObject>,
}

impl Property {
    /// Creates a [`Property`] wrapper from an acquired `Property` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    pub(super) fn check_zero_or_truthy_status(value: &ComValue) -> Result<()> {
        match value {
            ComValue::I32(code) if *code < 0 => Err(Error::from_openstaad_code(*code)),
            ComValue::Bool(false) => Err(Error::from_openstaad_code(-1)),
            ComValue::Bool(true) | ComValue::I32(_) | ComValue::Empty => Ok(()),
            other => Err(Error::TypeMismatch {
                operation: "OpenSTAAD status",
                expected: "Bool, status I32, or Empty",
                actual: other.kind_name().to_string(),
            }),
        }
    }

    pub(super) fn query_optional_string(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<Option<String>> {
        let res = self.inner.invoke(method, args)?;
        let text = res.return_value.into_string(method)?;
        if text.is_empty() {
            Ok(None)
        } else {
            Ok(Some(text))
        }
    }

    pub(super) fn query_optional_beam_string(
        &self,
        method: &'static str,
        beam: impl Into<BeamId>,
    ) -> Result<Option<String>> {
        self.query_optional_string(method, &[InvokeArg::In(ComValue::I32(beam.into().get()))])
    }

    pub(super) fn query_optional_property_string(
        &self,
        method: &'static str,
        property: impl Into<PropertyId>,
    ) -> Result<Option<String>> {
        self.query_optional_string(
            method,
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )
    }

    pub(super) fn query_positive_id(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<i32> {
        let res = self.inner.invoke(method, args)?;
        let id = Error::check_status(res.return_value.as_i32(method)?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(id)
    }

    pub(super) fn query_property_id(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<PropertyId> {
        self.query_positive_id(method, args).map(PropertyId)
    }

    pub(super) fn query_spec_id(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<MemberSpecId> {
        let res = self.inner.invoke(method, args)?;
        let id = Error::check_status(res.return_value.as_i32(method)?)?;
        Ok(MemberSpecId(id))
    }

    pub(super) fn query_upt_id(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<UptTableId> {
        self.query_positive_id(method, args).map(UptTableId)
    }

    pub(super) fn invoke_truthy(&self, method: &'static str, args: &[InvokeArg]) -> Result<()> {
        let res = self.inner.invoke(method, args)?;
        check_truthy_status(&res.return_value)
    }

    pub(super) fn invoke_zero_or_truthy(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<()> {
        let res = self.inner.invoke(method, args)?;
        Self::check_zero_or_truthy_status(&res.return_value)
    }

    pub(super) fn query_f64_scalars<const N: usize>(
        &self,
        method: &'static str,
        in_args: &[InvokeArg],
    ) -> Result<[f64; N]> {
        let mut args = Vec::with_capacity(in_args.len() + N);
        args.extend_from_slice(in_args);
        for _ in 0..N {
            args.push(InvokeArg::OutScalar(ScalarOutKind::F64));
        }
        let res = self.inner.invoke(method, &args)?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values(method, N)?;
        let mut values = [0.0; N];
        for (dst, src) in values.iter_mut().zip(outs.iter()) {
            *dst = src.as_f64(method)?;
        }
        Ok(values)
    }

    pub(super) fn query_count_backed_i32_list(
        &self,
        count_method: &'static str,
        list_method: &'static str,
        in_args: &[InvokeArg],
        require_truthy: bool,
    ) -> Result<Vec<i32>> {
        let count = query_count_with_args(&*self.inner, count_method, in_args)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut args = Vec::with_capacity(in_args.len() + 1);
        args.extend_from_slice(in_args);
        args.push(InvokeArg::OutArray {
            kind: ArrayOutKind::I32,
            len: count,
        });
        let res = self.inner.invoke(list_method, &args)?;
        if require_truthy {
            check_truthy_status(&res.return_value)?;
        } else {
            check_optional_status(&res.return_value)?;
        }
        let (_, mut outs) = res.into_out_values(list_method, 1)?;
        outs.remove(0).into_i32_array(list_method)
    }

    pub(super) fn query_count_backed_beam_list(
        &self,
        count_method: &'static str,
        list_method: &'static str,
        in_args: &[InvokeArg],
        require_truthy: bool,
    ) -> Result<Vec<BeamId>> {
        self.query_count_backed_i32_list(count_method, list_method, in_args, require_truthy)
            .map(|ids| ids.into_iter().map(BeamId).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;
    use crate::types::{
        AssignProfileType, CableSpecKind, CableTensionEnd, ConcreteMaterialSpec,
        ControlDependentRigidType, CoordinateSystem, ElementOffsetDirection, FireProofingSpecId,
        FireProofingType, IsotropicMaterialExSpec, IsotropicMaterialSpec, IsotropicMaterialType,
        MaterialWriteOutcome, MemberAttribute, MemberEnd, MemberSpecCode, NodeId,
        PhysicalMaterialSpec, PlateId, Point3, PrismaticGeneralSpec, ProfileSpecType,
        SectionCountry, SolidId, SolidShapeType, SteelMaterialSpec, TaperedISpec, TaperedTubeType,
        UptAngleSpec, UptBottomPlateSpec, UptChannelSpec, UptCompositeFlangeSpec,
        UptDoubleAngleSpec, UptGeneralSpec, UptISectionSpec, UptPipeSpec, UptPrismaticSpec,
        UptProfilePoint2D, UptSectionType, UptTableType, UptTeeSpec, UptTubeSpec,
        UptWideFlangeCompositeSpec, UptWideFlangeSpec, UptWideFlangeUnequalSpec,
    };

    fn setup_staad_with_property(prop_mock: &Rc<MockObject>) -> Result<Staadium> {
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Property",
            Ok(ComValue::Object(Rc::clone(prop_mock) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        Staadium::connect_with(&transport)
    }

    #[test]
    fn reads_section_names_material_beta_and_properties() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "GetBeamSectionName",
            Ok(InvokeResult {
                return_value: ComValue::String("ISMB400".to_string()),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetBeamSectionDisplayName",
            Ok(InvokeResult {
                return_value: ComValue::String(String::new()),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetBeamMaterialName",
            Ok(InvokeResult {
                return_value: ComValue::String("STEEL".to_string()),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetBetaAngle",
            Ok(InvokeResult {
                return_value: ComValue::I32(90),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetBeamProperty",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64(0.14),
                    ComValue::F64(0.40),
                    ComValue::F64(0.00784),
                    ComValue::F64(0.0),
                    ComValue::F64(0.0),
                    ComValue::F64(2.04e-4),
                    ComValue::F64(6.22e-6),
                    ComValue::F64(2.2e-7),
                ],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;

        assert_eq!(prop.beam_section_name(1)?, Some("ISMB400".to_string()));
        assert_eq!(prop.beam_section_display_name(1)?, None);
        assert_eq!(prop.beam_material_name(1)?, Some("STEEL".to_string()));
        assert!((prop.beta_angle(1)? - 90.0).abs() < f64::EPSILON);

        let sec = prop.beam_property(1)?;
        assert!((sec.depth - 0.40).abs() < f64::EPSILON);
        assert!((sec.area - 0.00784).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn creates_and_assigns_beam_plate_and_material_properties() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "CreateBeamPropertyFromTable",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        prop_mock.set_handler("AssignBeamProperty", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32Array(beams)),
                    InvokeArg::In(ComValue::I32(1)),
                ] if *beams == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        prop_mock.push_response(
            "CreatePlateThicknessProperty",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        prop_mock.set_handler("AssignPlateThickness", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::InByRef(ComValue::I32Array(plates)),
                    InvokeArg::In(ComValue::I32(2)),
                ] if *plates == [10]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            })
        })?;
        prop_mock.push_response(
            "AssignMaterialToMember",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "AssignMaterialToPlate",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "AssignMaterialToSolid",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;

        let sec_id = prop.create_beam_property_from_table(
            SectionCountry::Indian,
            "ISMB400",
            ProfileSpecType::Standard,
            0.0,
            0.0,
        )?;
        assert_eq!(sec_id, PropertyId(1));
        prop.assign_beam_property(&[BeamId(1), BeamId(2)], sec_id)?;

        let plate_prop = prop.create_plate_thickness_property([0.2, 0.2, 0.2, 0.2])?;
        assert_eq!(plate_prop, PropertyId(2));
        prop.assign_plate_thickness(&[PlateId(10)], plate_prop)?;
        prop.assign_material_to_members("STEEL", &[BeamId(1), BeamId(2)])?;
        prop.assign_material_to_plates("CONCRETE", &[PlateId(10)])?;
        prop.assign_material_to_solids("CONCRETE", &[SolidId(20)])?;
        Ok(())
    }

    #[test]
    fn creates_standard_table_sections() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        for (method, ret_id) in [
            ("CreateAnglePropertyFromTable", 2),
            ("CreateChannelPropertyFromTable", 3),
            ("CreateTubePropertyFromTable", 4),
            ("CreatePipePropertyFromTable", 5),
            ("CreateTeePropertyFromTable", 6),
        ] {
            prop_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::I32(ret_id),
                    out_values: vec![],
                }),
            )?;
        }

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        assert_eq!(
            prop.create_angle_property_from_table(
                SectionCountry::American,
                "L20203",
                ProfileSpecType::Standard,
                0.0
            )?,
            PropertyId(2)
        );
        assert_eq!(
            prop.create_channel_property_from_table(
                SectionCountry::Indian,
                "ISMC200",
                ProfileSpecType::Standard,
                0.0
            )?,
            PropertyId(3)
        );
        assert_eq!(
            prop.create_tube_property_from_table(
                SectionCountry::Indian,
                "TUB30302.6",
                ProfileSpecType::Standard,
                0.0,
                0.0,
                0.0
            )?,
            PropertyId(4)
        );
        assert_eq!(
            prop.create_pipe_property_from_table(
                SectionCountry::American,
                "PIP10",
                ProfileSpecType::Standard,
                0.0,
                0.0
            )?,
            PropertyId(5)
        );
        assert_eq!(
            prop.create_tee_property_from_table(
                SectionCountry::Indian,
                "ISNT20",
                ProfileSpecType::Standard
            )?,
            PropertyId(6)
        );
        Ok(())
    }

    #[test]
    fn creates_composite_cover_plate_and_wide_flange_table_sections() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        for (method, ret_id) in [
            ("CreateBeamPropertyFromTableEx", 7),
            ("CreateBeamPropertyFromTableComposite", 8),
            ("CreateBeamPropertyFromTableWithCoverPlates", 9),
        ] {
            prop_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::I32(ret_id),
                    out_values: vec![],
                }),
            )?;
        }
        prop_mock.set_handler("CreateWideFlangePropertyFromTable", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::String(name)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::InByRef(ComValue::F64Array(specs)),
                ] if name == "W14X873" && *specs == [0.0]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(10),
                out_values: vec![],
            })
        })?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        assert_eq!(
            prop.create_beam_property_from_table_ex(
                SectionCountry::Dutch,
                "HE100A",
                SolidShapeType::PlateStrip
            )?,
            PropertyId(7)
        );
        assert_eq!(
            prop.create_beam_property_from_table_composite(
                SectionCountry::Indian,
                "ISMB600",
                ProfileSpecType::Composite,
                &[0.15, 30.0, 1.5, 2400.0]
            )?,
            PropertyId(8)
        );
        assert_eq!(
            prop.create_beam_property_from_table_with_cover_plates(
                SectionCountry::Indian,
                "ISMB600",
                ProfileSpecType::TopCoverPlate,
                &[0.2, 0.02]
            )?,
            PropertyId(9)
        );
        assert_eq!(
            prop.create_wide_flange_property_from_table(
                SectionCountry::American,
                "W14X873",
                ProfileSpecType::Standard,
                &[]
            )?,
            PropertyId(10)
        );
        Ok(())
    }

    #[test]
    fn creates_prismatic_tapered_and_assign_profile_sections() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        for (method, ret_id) in [
            ("CreatePrismaticRectangleProperty", 11),
            ("CreatePrismaticCircleProperty", 12),
            ("CreatePrismaticTeeProperty", 13),
            ("CreatePrismaticTrapezoidalProperty", 14),
            ("CreatePrismaticGeneralProperty", 15),
            ("CreateTaperedIProperty", 16),
            ("CreateTaperedTubeProperty", 17),
            ("CreateAssignProfileProperty", 18),
        ] {
            prop_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::I32(ret_id),
                    out_values: vec![],
                }),
            )?;
        }

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        assert_eq!(
            prop.create_prismatic_rectangle_property(0.5, 0.3)?,
            PropertyId(11)
        );
        assert_eq!(prop.create_prismatic_circle_property(0.4)?, PropertyId(12));
        assert_eq!(
            prop.create_prismatic_tee_property(0.5, 0.3, 0.4, 0.1)?,
            PropertyId(13)
        );
        assert_eq!(
            prop.create_prismatic_trapezoidal_property(0.5, 0.3, 0.2)?,
            PropertyId(14)
        );
        assert_eq!(
            prop.create_prismatic_general_property(&PrismaticGeneralSpec {
                ax: 1.0,
                ay: 0.5,
                az: 0.5,
                ix: 0.1,
                iy: 0.2,
                iz: 0.3,
                yd: 0.4,
                zd: 0.3,
                yb: 0.0,
                zb: 0.0,
            })?,
            PropertyId(15)
        );
        assert_eq!(
            prop.create_tapered_i_property(&TaperedISpec {
                start_depth: 0.6,
                web_thickness: 0.01,
                end_depth: 0.4,
                top_flange_width: 0.2,
                top_flange_thickness: 0.02,
                bottom_flange_width: None,
                bottom_flange_thickness: None,
            })?,
            PropertyId(16)
        );
        assert_eq!(
            prop.create_tapered_tube_property(TaperedTubeType::Octagonal, 0.5, 0.3, 0.01)?,
            PropertyId(17)
        );
        assert_eq!(
            prop.create_assign_profile_property(AssignProfileType::Beam)?,
            PropertyId(18)
        );
        Ok(())
    }

    #[test]
    fn queries_section_lists_metadata_and_db_info() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "AssignBetaAngle",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetSectionPropertyCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetSectionPropertyCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetSectionPropertyList",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32Array(vec![1, 2])],
            }),
        )?;
        prop_mock.push_response(
            "GetSectionPropertyName",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::String("W14X873".to_string())],
            }),
        )?;
        prop_mock.push_response(
            "GetSectionPropertyValuesEx",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32(610), ComValue::F64Array(vec![0.1, 0.2, 0.3])],
            }),
        )?;
        prop_mock.push_response(
            "GetCentroidLocationForSection",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(0.05), ComValue::F64(-0.02)],
            }),
        )?;
        prop_mock.push_response(
            "GetPropertyUniqueID",
            Ok(InvokeResult {
                return_value: ComValue::String("UUID-1".to_string()),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "IsStandardDatabaseSection",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        prop.assign_beta_angle(&[BeamId(1)], 45.0)?;
        assert_eq!(prop.section_property_ids()?, Vec::<PropertyId>::new());
        assert_eq!(
            prop.section_property_ids()?,
            vec![PropertyId(1), PropertyId(2)]
        );
        assert_eq!(prop.section_property_name(1)?, Some("W14X873".to_string()));
        let ex = prop.section_property_values_ex(1)?;
        assert_eq!(ex.property_type, 610);
        assert_eq!(ex.values, vec![0.1, 0.2, 0.3]);
        let centroid = prop.centroid_location_for_section(1)?;
        assert!((centroid.y_offset - 0.05).abs() < f64::EPSILON);
        assert!((centroid.z_offset + 0.02).abs() < f64::EPSILON);
        assert_eq!(prop.property_unique_id(1)?, Some("UUID-1".to_string()));
        assert!(prop.is_standard_database_section(1)?);
        Ok(())
    }

    #[test]
    fn adds_upt_wide_flange_and_channel_sections() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "CreateUPTTable",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        for method in [
            "AddUPTPropertyWIDEFLANGE",
            "AddUPTPropertyWIDEFLANGEUNEQUAL",
            "AddUPTPropertyWIDEFLANGECOMPOSITE",
            "AddUPTPropertyCHANNEL",
        ] {
            prop_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Bool(true),
                    out_values: vec![],
                }),
            )?;
        }

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let tbl = prop.create_upt_table(UptTableType::WideFlange)?;
        assert_eq!(tbl, UptTableId(1));
        prop.add_upt_property_wide_flange(
            tbl,
            "WF1",
            &UptWideFlangeSpec {
                area: 1.0,
                depth: 2.0,
                web_thickness: 0.1,
                top_flange_width: 0.5,
                top_flange_thickness: 0.2,
                torsional_constant: 0.01,
                moi_y: 0.3,
                moi_z: 0.4,
                shear_area_y: 0.2,
                shear_area_z: 0.2,
            },
        )?;
        let unequal = UptWideFlangeUnequalSpec {
            ax: 1.0,
            d: 2.0,
            tw: 0.1,
            wf: 0.5,
            tf: 0.2,
            iz: 0.4,
            iy: 0.3,
            ix: 0.01,
            ay: 0.2,
            az: 0.2,
            wf1: 0.4,
            tf1: 0.15,
        };
        prop.add_upt_property_wide_flange_unequal(tbl, "WFU", &unequal)?;
        prop.add_upt_property_wide_flange_composite(
            tbl,
            "WFC",
            &UptWideFlangeCompositeSpec {
                base: unequal,
                composite_flange: Some(UptCompositeFlangeSpec {
                    cfr: 1.0,
                    cfl: 1.0,
                    cft: 0.15,
                    mr: 8.0,
                }),
                bottom_plate: Some(UptBottomPlateSpec {
                    bpr: 0.2,
                    bpl: 0.2,
                    bpt: 0.02,
                }),
            },
        )?;
        prop.add_upt_property_channel(
            tbl,
            "CH1",
            &UptChannelSpec {
                area: 1.0,
                depth: 2.0,
                web_thickness: 0.1,
                flange_width: 0.4,
                flange_thickness: 0.15,
                torsional_constant: 0.01,
                moi_y: 0.2,
                moi_z: 0.3,
                cz: 0.05,
                shear_area_y: 0.1,
                shear_area_z: 0.1,
            },
        )?;
        Ok(())
    }

    #[test]
    fn adds_upt_angle_tee_pipe_and_tube_sections() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        for method in [
            "AddUPTPropertyANGLE",
            "AddUPTPropertyDOUBLEANGLE",
            "AddUPTPropertyTEE",
            "AddUPTPropertyPIPE",
            "AddUPTPropertyTUBE",
        ] {
            prop_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Bool(true),
                    out_values: vec![],
                }),
            )?;
        }

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let tbl = UptTableId(1);
        prop.add_upt_property_angle(
            tbl,
            "ANG1",
            &UptAngleSpec {
                depth: 0.1,
                width: 0.1,
                flange_thickness: 0.01,
                gyration_radius: 0.03,
                shear_area_y: 0.0,
                shear_area_z: 0.0,
            },
        )?;
        prop.add_upt_property_double_angle(
            tbl,
            "DANG1",
            &UptDoubleAngleSpec {
                depth: 0.1,
                width: 0.1,
                flange_thickness: 0.01,
                spacing: 0.02,
                torsional_constant: 0.001,
                moi_y: 0.02,
                moi_z: 0.03,
                dist_z_top: 0.04,
                shear_area_y: 0.0,
                shear_area_z: 0.0,
            },
        )?;
        prop.add_upt_property_tee(
            tbl,
            "TEE1",
            &UptTeeSpec {
                area: 1.0,
                depth: 0.5,
                top_flange_width: 0.3,
                top_flange_thickness: 0.02,
                web_thickness: 0.01,
                torsional_constant: 0.001,
                moi_y: 0.02,
                moi_z: 0.03,
                dist_z_top: 0.04,
                shear_area_y: 0.0,
                shear_area_z: 0.0,
            },
        )?;
        prop.add_upt_property_pipe(
            tbl,
            "PIPE1",
            &UptPipeSpec {
                outer_diameter: 0.3,
                inner_diameter: 0.25,
                shear_area_y: 0.0,
                shear_area_z: 0.0,
            },
        )?;
        prop.add_upt_property_tube(
            tbl,
            "TUBE1",
            &UptTubeSpec {
                area: 0.1,
                depth: 0.2,
                width: 0.2,
                thickness: 0.01,
                torsional_constant: 0.001,
                moi_y: 0.002,
                moi_z: 0.003,
                shear_area_y: 0.0,
                shear_area_z: 0.0,
            },
        )?;
        Ok(())
    }

    #[test]
    fn adds_upt_general_i_and_prismatic_sections() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        for method in [
            "AddUPTPropertyGENERAL",
            "AddUPTPropertyISECTION",
            "AddUPTPropertyPRISMATIC",
        ] {
            prop_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Bool(true),
                    out_values: vec![],
                }),
            )?;
        }

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let tbl = UptTableId(1);
        prop.add_upt_property_general(
            tbl,
            "GEN1",
            &UptGeneralSpec {
                area: 1.0,
                depth: 1.0,
                thickness_parallel_depth: 0.1,
                width: 0.5,
                thickness_parallel_flange: 0.1,
                torsional_constant: 0.01,
                moi_y: 0.2,
                moi_z: 0.3,
                section_modulus_z: 0.4,
                section_modulus_y: 0.5,
                shear_area_y: 0.1,
                shear_area_z: 0.1,
                plastic_modulus_z: 0.45,
                plastic_modulus_y: 0.55,
                warping_constant: 0.001,
                depth_of_web: 0.8,
            },
        )?;
        prop.add_upt_property_i_section(
            tbl,
            "I1",
            &UptISectionSpec {
                depth_start: 0.5,
                web_thickness: 0.01,
                depth_end: 0.5,
                top_flange_width: 0.2,
                top_flange_thickness: 0.02,
                bottom_flange_width: 0.2,
                bottom_flange_thickness: 0.02,
                shear_area_y: 0.0,
                shear_area_z: 0.0,
                torsional_constant: 0.001,
            },
        )?;
        prop.add_upt_property_prismatic(
            tbl,
            "PRIS1",
            &UptPrismaticSpec {
                area: 0.2,
                torsional_constant: 0.001,
                moi_y: 0.01,
                moi_z: 0.02,
                shear_area_y: 0.0,
                shear_area_z: 0.0,
                depth_y: 0.5,
                depth_z: 0.4,
            },
        )?;
        Ok(())
    }

    #[test]
    fn queries_upt_metadata_and_general_profile_points() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "GetUserProvidedTableSectionType",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32(412)],
            }),
        )?;
        prop_mock.push_response(
            "GetUserProvidedTableSectionProperties",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32(482), ComValue::F64Array(vec![1.0, 2.0])],
            }),
        )?;
        prop_mock.push_response(
            "GetUptGeneralProfilePointsCount",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32(2), ComValue::I32(0)],
            }),
        )?;
        prop_mock.push_response(
            "GetUptGeneralProfilePointsCount",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32(2), ComValue::I32(0)],
            }),
        )?;
        prop_mock.set_handler("GetUptGeneralProfileBoundaryPoints", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::String(name)),
                    InvokeArg::In(ComValue::Bool(false)),
                    InvokeArg::OutArray { kind: ArrayOutKind::F64, len: 2 },
                    InvokeArg::OutArray { kind: ArrayOutKind::F64, len: 2 },
                ] if name == "GEN1"
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::F64Array(vec![0.0, 0.5]),
                    ComValue::F64Array(vec![0.0, 1.0]),
                ],
            })
        })?;
        prop_mock.push_response(
            "GetUptGeneralStressLocationPoints",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::F64Array(vec![0.1, 0.2, 0.3, 0.4]),
                    ComValue::F64Array(vec![1.1, 1.2, 1.3, 1.4]),
                ],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let tbl = UptTableId(1);
        assert_eq!(
            prop.upt_table_section_type(tbl)?,
            UptSectionType::WideFlange
        );
        let vals = prop.upt_table_section_properties(tbl, "GEN1")?;
        assert_eq!(vals.section_type, UptSectionType::General);
        assert_eq!(vals.values, vec![1.0, 2.0]);

        // inner = true has count 0 and must short-circuit without calling GetUptGeneralProfileBoundaryPoints
        assert_eq!(
            prop.upt_general_profile_boundary_points(tbl, "GEN1", true)?,
            Vec::<UptProfilePoint2D>::new()
        );
        assert_eq!(
            prop.upt_general_profile_boundary_points(tbl, "GEN1", false)?,
            vec![
                UptProfilePoint2D { z: 0.0, y: 0.0 },
                UptProfilePoint2D { z: 0.5, y: 1.0 },
            ]
        );
        let stress_pts = prop.upt_general_stress_location_points(tbl, "GEN1")?;
        assert_eq!(stress_pts[3], UptProfilePoint2D { z: 0.4, y: 1.4 });
        Ok(())
    }

    #[test]
    fn creates_isotropic_materials() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        let base_spec = IsotropicMaterialSpec {
            elasticity: 2.0e8,
            poisson: 0.3,
            shear_modulus: 7.7e7,
            density: 78.5,
            alpha: 1.2e-5,
            damping_ratio: 0.05,
        };
        for (method, code) in [
            ("CreateIsotropicMaterialProperties", 0),
            ("CreateIsotropicMaterialPropertiesEx", 1),
            ("CreateIsotropicMaterialSteel", 0),
            ("CreateIsotropicMaterialConcrete", 0),
            ("CreateIsotropicMaterialAluminum", 0),
            ("CreateIsotropicMaterialTimber", 0),
        ] {
            prop_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::I32(code),
                    out_values: vec![],
                }),
            )?;
        }

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        assert_eq!(
            prop.create_isotropic_material_properties("M1", &base_spec)?,
            MaterialWriteOutcome::Created
        );
        assert_eq!(
            prop.create_isotropic_material_properties_ex(
                "M1",
                &IsotropicMaterialExSpec {
                    base: base_spec,
                    fy: 250.0,
                    fu: 410.0,
                    ry: 1.5,
                    rt: 1.2,
                    fcu: 0.0,
                }
            )?,
            MaterialWriteOutcome::Updated
        );
        assert_eq!(
            prop.create_isotropic_material_steel(
                "ST",
                &SteelMaterialSpec {
                    base: base_spec,
                    fu: 410.0,
                    fy: 250.0,
                    rt: 1.2,
                    ry: 1.5,
                    is_physical: false,
                }
            )?,
            MaterialWriteOutcome::Created
        );
        assert_eq!(
            prop.create_isotropic_material_concrete(
                "CONC",
                &ConcreteMaterialSpec {
                    base: base_spec,
                    fcu: 30.0,
                    is_physical: false,
                }
            )?,
            MaterialWriteOutcome::Created
        );
        assert_eq!(
            prop.create_isotropic_material_aluminum(
                "AL",
                &PhysicalMaterialSpec {
                    base: base_spec,
                    is_physical: true,
                }
            )?,
            MaterialWriteOutcome::Created
        );
        assert_eq!(
            prop.create_isotropic_material_timber(
                "TIM",
                &PhysicalMaterialSpec {
                    base: base_spec,
                    is_physical: false,
                }
            )?,
            MaterialWriteOutcome::Created
        );
        Ok(())
    }

    #[test]
    fn queries_isotropic_and_orthotropic_materials() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "GetIsotropicMaterialPropertiesAssigned",
            Ok(InvokeResult {
                return_value: ComValue::String("STEEL".to_string()),
                out_values: vec![
                    ComValue::F64(2.0e8),
                    ComValue::F64(0.3),
                    ComValue::F64(7.7e7),
                    ComValue::F64(78.5),
                    ComValue::F64(1.2e-5),
                    ComValue::F64(0.05),
                    ComValue::I32(1),
                ],
            }),
        )?;
        prop_mock.push_response(
            "GetMaterialPropertyEx",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64(2.0e8),
                    ComValue::F64(0.3),
                    ComValue::F64(78.5),
                    ComValue::F64(1.2e-5),
                    ComValue::F64(0.05),
                    ComValue::F64(250.0),
                    ComValue::F64(410.0),
                    ComValue::F64(1.5),
                    ComValue::F64(1.2),
                    ComValue::F64(0.0),
                ],
            }),
        )?;
        prop_mock.push_response(
            "GetOrthotropic2DMaterialProperties",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::F64Array(vec![1.0, 2.0]),
                    ComValue::F64Array(vec![0.2, 0.25]),
                    ComValue::F64Array(vec![0.5, 0.6, 0.7]),
                    ComValue::F64Array(vec![10.0, 10.0]),
                    ComValue::F64Array(vec![1e-5, 1e-5]),
                    ComValue::F64Array(vec![0.02, 0.02]),
                ],
            }),
        )?;
        prop_mock.push_response(
            "GetTypeForIsotropicMaterial",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32(1)],
            }),
        )?;
        prop_mock.push_response(
            "GetIsotropicMaterialAssignedBeamCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let assigned = prop.isotropic_material_properties_assigned(0)?;
        assert_eq!(assigned.material.name, "STEEL");
        assert!(assigned.is_assigned);

        let mat_ex = prop.material_property_ex("STEEL")?;
        assert!((mat_ex.fy - 250.0).abs() < f64::EPSILON);

        let ortho2d = prop.orthotropic_2d_material_properties(0)?;
        assert_eq!(ortho2d.shear_modulus, [0.5, 0.6, 0.7]);
        assert_eq!(
            prop.type_for_isotropic_material("STEEL")?,
            IsotropicMaterialType::Steel
        );
        assert_eq!(
            prop.isotropic_material_assigned_beams("STEEL")?,
            Vec::<BeamId>::new()
        );
        Ok(())
    }

    #[test]
    fn handles_member_specs_releases_and_fireproofing() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "CreateMemberReleaseSpec",
            Ok(InvokeResult {
                return_value: ComValue::I32(10),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetMemberReleaseSpecEx",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::I32Array(vec![0, 0, 0, 0, 1, 1]),
                    ComValue::F64Array(vec![0.0; 6]),
                    ComValue::F64(0.5),
                    ComValue::F64Array(vec![0.0, 0.5, 0.5]),
                ],
            }),
        )?;
        prop_mock.push_response(
            "GetMemberSpecCode",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![ComValue::I32(0)],
            }),
        )?;
        prop_mock.push_response(
            "CreateMemberCableSpecEx",
            Ok(InvokeResult {
                return_value: ComValue::I32(11),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "AddControlDependentRelation",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "DeleteAllControlDependentRelations",
            Ok(InvokeResult {
                return_value: ComValue::I32(-1),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let rel_id = prop.create_member_release_spec(
            MemberEnd::Start,
            [false, false, false, false, true, true],
            [0.0; 6],
        )?;
        assert_eq!(rel_id, MemberSpecId(10));
        let rel_ex = prop.member_release_spec_ex(1, MemberEnd::Start)?;
        assert_eq!(rel_ex.releases, [0, 0, 0, 0, 1, 1]);
        assert!((rel_ex.partial_moment_factor - 0.5).abs() < f64::EPSILON);

        assert_eq!(prop.member_spec_code(1)?, MemberSpecCode::Truss);
        assert_eq!(
            prop.create_member_cable_spec_ex(
                CableSpecKind::InitialTension,
                50.0,
                CableTensionEnd::StartNode,
                Point3::new(0.0, 1.0, 0.0),
            )?,
            MemberSpecId(11)
        );
        prop.add_control_dependent_relation(
            NodeId(1),
            ControlDependentRigidType::Custom {
                fx: true,
                fy: false,
                fz: true,
                mx: false,
                my: false,
                mz: false,
            },
            &[NodeId(2), NodeId(3)],
        )?;
        prop.delete_all_control_dependent_relations()?;
        Ok(())
    }

    #[test]
    fn handles_fireproofing_specs() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.push_response(
            "CreateMemberFireProofingSpec",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetFireProofingSpecDetails",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::I32(1),
                    ComValue::F64(0.025),
                    ComValue::F64(300.0),
                    ComValue::I32(4),
                ],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let fp_id = prop.create_member_fire_proofing_spec(FireProofingType::Block, 0.025, 300.0)?;
        assert_eq!(fp_id, FireProofingSpecId(0));
        let fp = prop.fire_proofing_spec_details(1)?;
        assert_eq!(fp.data.fire_proof_type, FireProofingType::Block);
        assert_eq!(fp.assigned_beam_count, 4);
        Ok(())
    }

    #[test]
    fn handles_element_offsets_and_member_attributes() -> Result<()> {
        let prop_mock = MockObject::new("OSProperty");
        prop_mock.set_handler("GetElementOffSetSpec", |args| {
            // Verify 1-based plate_node_index is passed directly (no +1 bug).
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(5)),
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::OutScalar(ScalarOutKind::I32),
                    InvokeArg::OutScalar(ScalarOutKind::F64),
                    InvokeArg::OutScalar(ScalarOutKind::F64),
                    InvokeArg::OutScalar(ScalarOutKind::F64),
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::I32(2),
                    ComValue::F64(0.0),
                    ComValue::F64(0.0),
                    ComValue::F64(0.15),
                ],
            })
        })?;
        prop_mock.push_response(
            "CreateElementOffsetSpec",
            Ok(InvokeResult {
                return_value: ComValue::I32(7),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "CreateMemberAttribute",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetMemberAttributeCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        prop_mock.push_response(
            "GetMemberAttributeList",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![
                    ComValue::StringArray(vec!["MEMBTYPE".to_string()]),
                    ComValue::StringArray(vec!["BRACE".to_string()]),
                ],
            }),
        )?;

        let staad = setup_staad_with_property(&prop_mock)?;
        let prop = staad.property()?;
        let elem_off = prop.element_offset_spec(PlateId(5), 1)?;
        assert_eq!(elem_off.direction, ElementOffsetDirection::LocalZ);
        assert!((elem_off.offset.z - 0.15).abs() < f64::EPSILON);

        let off_id = prop.create_element_offset_spec(
            CoordinateSystem::Local,
            1,
            Point3::new(0.1, 0.0, 0.0),
        )?;
        assert_eq!(off_id, MemberSpecId(7));

        prop.create_member_attribute("MEMBTYPE", "BRACE")?;
        assert_eq!(
            prop.member_attributes()?,
            vec![MemberAttribute {
                name: "MEMBTYPE".to_string(),
                value: "BRACE".to_string(),
            }]
        );
        Ok(())
    }
}

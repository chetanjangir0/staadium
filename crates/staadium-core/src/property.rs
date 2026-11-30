//! Read-only `OpenSTAAD` `Property` automation wrapper.

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{check_optional_status, check_truthy_status};
use crate::transport::{ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, BeamSectionProperties, BeamSectionPropertiesDetailed, PlateId, ProfileSpecType,
    PropertyId, SectionCountry, SolidId,
};

/// Wrapper around `OpenSTAAD`'s `Property` COM sub-object (`staad.Property`).
#[derive(Debug, Clone)]
pub struct Property {
    inner: Rc<dyn ComObject>,
}

impl Property {
    /// Creates a [`Property`] wrapper from an acquired `Property` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    fn query_optional_beam_string(
        &self,
        method: &'static str,
        beam: impl Into<BeamId>,
    ) -> Result<Option<String>> {
        let res = self
            .inner
            .invoke(method, &[InvokeArg::In(ComValue::I32(beam.into().get()))])?;
        let text = res.return_value.into_string(method)?;
        if text.is_empty() {
            Ok(None)
        } else {
            Ok(Some(text))
        }
    }

    /// Returns the section profile name assigned to `beam` (e.g. `"W36X925"`, `"ISMB400"`),
    /// or `None` if unassigned or empty.
    #[doc(alias = "GetBeamSectionName")]
    pub fn beam_section_name(&self, beam: impl Into<BeamId>) -> Result<Option<String>> {
        self.query_optional_beam_string("GetBeamSectionName", beam)
    }

    /// Returns the display section name of `beam`, or `None` if unassigned.
    #[doc(alias = "GetBeamSectionDisplayName")]
    pub fn beam_section_display_name(&self, beam: impl Into<BeamId>) -> Result<Option<String>> {
        self.query_optional_beam_string("GetBeamSectionDisplayName", beam)
    }

    /// Returns the material name assigned to `beam` (e.g. `"STEEL"`, `"CONCRETE"`),
    /// or `None` if unassigned or empty.
    #[doc(alias = "GetBeamMaterialName")]
    pub fn beam_material_name(&self, beam: impl Into<BeamId>) -> Result<Option<String>> {
        self.query_optional_beam_string("GetBeamMaterialName", beam)
    }

    /// Returns the beta angle (in degrees) for `beam`.
    #[doc(alias = "GetBetaAngle")]
    pub fn beta_angle(&self, beam: impl Into<BeamId>) -> Result<f64> {
        let res = self.inner.invoke(
            "GetBetaAngle",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        check_optional_status(&res.return_value)?;
        res.return_value.as_f64("GetBetaAngle")
    }

    /// Returns the section property type number for `beam` (e.g. `610` for `BEAM ST`).
    #[doc(alias = "GetBeamSectionPropertyTypeNo")]
    pub fn beam_section_property_type_no(&self, beam: impl Into<BeamId>) -> Result<i32> {
        let res = self.inner.invoke(
            "GetBeamSectionPropertyTypeNo",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        let code = res.return_value.as_i32("GetBeamSectionPropertyTypeNo")?;
        Error::check_status(code)
    }

    /// Returns the 8 core cross-sectional properties for `beam`.
    #[doc(alias = "GetBeamProperty")]
    pub fn beam_property(&self, beam: impl Into<BeamId>) -> Result<BeamSectionProperties> {
        let res = self.inner.invoke(
            "GetBeamProperty",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetBeamProperty", 8)?;
        Ok(BeamSectionProperties {
            width: outs[0].as_f64("GetBeamProperty")?,
            depth: outs[1].as_f64("GetBeamProperty")?,
            area: outs[2].as_f64("GetBeamProperty")?,
            shear_area_y: outs[3].as_f64("GetBeamProperty")?,
            shear_area_z: outs[4].as_f64("GetBeamProperty")?,
            moment_of_inertia_z: outs[5].as_f64("GetBeamProperty")?,
            moment_of_inertia_y: outs[6].as_f64("GetBeamProperty")?,
            torsional_constant: outs[7].as_f64("GetBeamProperty")?,
        })
    }

    /// Returns the 10 detailed cross-sectional properties for `beam` (including flange/web thickness).
    #[doc(alias = "GetBeamPropertyAll")]
    pub fn beam_property_all(
        &self,
        beam: impl Into<BeamId>,
    ) -> Result<BeamSectionPropertiesDetailed> {
        let res = self.inner.invoke(
            "GetBeamPropertyAll",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetBeamPropertyAll", 10)?;
        Ok(BeamSectionPropertiesDetailed {
            base: BeamSectionProperties {
                width: outs[0].as_f64("GetBeamPropertyAll")?,
                depth: outs[1].as_f64("GetBeamPropertyAll")?,
                area: outs[2].as_f64("GetBeamPropertyAll")?,
                shear_area_y: outs[3].as_f64("GetBeamPropertyAll")?,
                shear_area_z: outs[4].as_f64("GetBeamPropertyAll")?,
                moment_of_inertia_z: outs[5].as_f64("GetBeamPropertyAll")?,
                moment_of_inertia_y: outs[6].as_f64("GetBeamPropertyAll")?,
                torsional_constant: outs[7].as_f64("GetBeamPropertyAll")?,
            },
            top_flange_thickness: outs[8].as_f64("GetBeamPropertyAll")?,
            web_thickness: outs[9].as_f64("GetBeamPropertyAll")?,
        })
    }

    /// Creates a standard steel/table beam property and returns its [`PropertyId`].
    #[doc(alias = "CreateBeamPropertyFromTable")]
    pub fn create_beam_property_from_table(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        add_spec_1: f64,
        add_spec_2: f64,
    ) -> Result<PropertyId> {
        let res = self.inner.invoke(
            "CreateBeamPropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::In(ComValue::F64(add_spec_1)),
                InvokeArg::In(ComValue::F64(add_spec_2)),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateBeamPropertyFromTable")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(PropertyId(id))
    }

    /// Creates a 4-node plate thickness property and returns its [`PropertyId`].
    #[doc(alias = "CreatePlateThicknessProperty")]
    pub fn create_plate_thickness_property(&self, thicknesses: [f64; 4]) -> Result<PropertyId> {
        let res = self.inner.invoke(
            "CreatePlateThicknessProperty",
            &[InvokeArg::In(ComValue::F64Array(thicknesses.to_vec()))],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreatePlateThicknessProperty")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(PropertyId(id))
    }

    /// Assigns `property` to one or more `beams`.
    #[doc(alias = "AssignBeamProperty")]
    pub fn assign_beam_property(
        &self,
        beams: &[BeamId],
        property: impl Into<PropertyId>,
    ) -> Result<()> {
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "AssignBeamProperty",
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::I32(property.into().get())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Assigns plate thickness `property` to one or more `plates`.
    #[doc(alias = "AssignPlateThickness")]
    pub fn assign_plate_thickness(
        &self,
        plates: &[PlateId],
        property: impl Into<PropertyId>,
    ) -> Result<()> {
        if plates.is_empty() {
            return Ok(());
        }
        let raw_plates: Vec<i32> = plates.iter().map(|p| p.get()).collect();
        let res = self.inner.invoke(
            "AssignPlateThickness",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_plates)),
                InvokeArg::In(ComValue::I32(property.into().get())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Assigns `material_name` (e.g. `"STEEL"`, `"CONCRETE"`) to `beams`.
    #[doc(alias = "AssignMaterialToMember")]
    pub fn assign_material_to_members(&self, material_name: &str, beams: &[BeamId]) -> Result<()> {
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        let res = self.inner.invoke(
            "AssignMaterialToMember",
            &[
                InvokeArg::In(ComValue::String(material_name.to_string())),
                InvokeArg::In(ComValue::I32Array(raw_beams)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Assigns `material_name` (e.g. `"CONCRETE"`, `"STEEL"`) to `plates`.
    #[doc(alias = "AssignMaterialToPlate")]
    pub fn assign_material_to_plates(&self, material_name: &str, plates: &[PlateId]) -> Result<()> {
        if plates.is_empty() {
            return Ok(());
        }
        let raw_plates: Vec<i32> = plates.iter().map(|p| p.get()).collect();
        let res = self.inner.invoke(
            "AssignMaterialToPlate",
            &[
                InvokeArg::In(ComValue::String(material_name.to_string())),
                InvokeArg::InByRef(ComValue::I32Array(raw_plates)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Assigns `material_name` (e.g. `"CONCRETE"`, `"STEEL"`) to `solids`.
    #[doc(alias = "AssignMaterialToSolid")]
    pub fn assign_material_to_solids(&self, material_name: &str, solids: &[SolidId]) -> Result<()> {
        if solids.is_empty() {
            return Ok(());
        }
        let raw_solids: Vec<i32> = solids.iter().map(|s| s.get()).collect();
        let res = self.inner.invoke(
            "AssignMaterialToSolid",
            &[
                InvokeArg::In(ComValue::String(material_name.to_string())),
                InvokeArg::InByRef(ComValue::I32Array(raw_solids)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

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
}

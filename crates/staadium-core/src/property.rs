//! Read-only `OpenSTAAD` `Property` automation wrapper.

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{check_optional_status, check_truthy_status};
use crate::transport::{ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{BeamId, BeamSectionProperties, BeamSectionPropertiesDetailed};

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
}

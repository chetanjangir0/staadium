//! Section property creation, assignment, query, and profile database methods.

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, query_count, query_presized_i32_list,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    AssignProfileType, BeamId, BeamSectionProperties, BeamSectionPropertiesDetailed,
    MemberConstants, PrismaticGeneralSpec, ProfileSpecType, PropertyId, SectionCentroid,
    SectionCountry, SectionPropertyValuesEx, SolidShapeType, TaperedISpec, TaperedTubeType,
};

use super::Property;

impl Property {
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
        self.query_positive_id(
            "GetBeamSectionPropertyTypeNo",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns the 8 core cross-sectional properties for `beam`.
    #[doc(alias = "GetBeamProperty")]
    pub fn beam_property(&self, beam: impl Into<BeamId>) -> Result<BeamSectionProperties> {
        let [
            width,
            depth,
            area,
            shear_area_y,
            shear_area_z,
            moment_of_inertia_z,
            moment_of_inertia_y,
            torsional_constant,
        ] = self.query_f64_scalars(
            "GetBeamProperty",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        Ok(BeamSectionProperties {
            width,
            depth,
            area,
            shear_area_y,
            shear_area_z,
            moment_of_inertia_z,
            moment_of_inertia_y,
            torsional_constant,
        })
    }

    /// Returns the 10 detailed cross-sectional properties for `beam` (including flange/web thickness).
    #[doc(alias = "GetBeamPropertyAll")]
    pub fn beam_property_all(
        &self,
        beam: impl Into<BeamId>,
    ) -> Result<BeamSectionPropertiesDetailed> {
        let [
            width,
            depth,
            area,
            shear_area_y,
            shear_area_z,
            moment_of_inertia_z,
            moment_of_inertia_y,
            torsional_constant,
            top_flange_thickness,
            web_thickness,
        ] = self.query_f64_scalars(
            "GetBeamPropertyAll",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        Ok(BeamSectionPropertiesDetailed {
            base: BeamSectionProperties {
                width,
                depth,
                area,
                shear_area_y,
                shear_area_z,
                moment_of_inertia_z,
                moment_of_inertia_y,
                torsional_constant,
            },
            top_flange_thickness,
            web_thickness,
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
        self.query_property_id(
            "CreateBeamPropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::In(ComValue::F64(add_spec_1)),
                InvokeArg::In(ComValue::F64(add_spec_2)),
            ],
        )
    }

    /// Creates an angle section property from a standard database table.
    #[doc(alias = "CreateAnglePropertyFromTable")]
    pub fn create_angle_property_from_table(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        add_spec: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateAnglePropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::In(ComValue::F64(add_spec)),
            ],
        )
    }

    /// Creates a channel section property from a standard database table.
    #[doc(alias = "CreateChannelPropertyFromTable")]
    pub fn create_channel_property_from_table(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        add_spec_1: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateChannelPropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::In(ComValue::F64(add_spec_1)),
            ],
        )
    }

    /// Creates a tube section property from a standard database table.
    #[doc(alias = "CreateTubePropertyFromTable")]
    pub fn create_tube_property_from_table(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        add_spec_1: f64,
        add_spec_2: f64,
        add_spec_3: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateTubePropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::In(ComValue::F64(add_spec_1)),
                InvokeArg::In(ComValue::F64(add_spec_2)),
                InvokeArg::In(ComValue::F64(add_spec_3)),
            ],
        )
    }

    /// Creates a pipe section property from a standard database table.
    #[doc(alias = "CreatePipePropertyFromTable")]
    pub fn create_pipe_property_from_table(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        add_spec_1: f64,
        add_spec_2: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePipePropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::In(ComValue::F64(add_spec_1)),
                InvokeArg::In(ComValue::F64(add_spec_2)),
            ],
        )
    }

    /// Creates a Tee section property from a standard database table.
    #[doc(alias = "CreateTeePropertyFromTable")]
    pub fn create_tee_property_from_table(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateTeePropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
            ],
        )
    }

    /// Creates a solid-shape beam property (plate strip, solid rect/round, cable) from a table.
    #[doc(alias = "CreateBeamPropertyFromTableEx")]
    pub fn create_beam_property_from_table_ex(
        &self,
        country: SectionCountry,
        section_name: &str,
        solid_shape: SolidShapeType,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateBeamPropertyFromTableEx",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(solid_shape.as_code())),
            ],
        )
    }

    /// Creates a composite beam property from a table with `additional_specs` (e.g. `[CT, FC, CW, CD]`).
    #[doc(alias = "CreateBeamPropertyFromTableComposite")]
    pub fn create_beam_property_from_table_composite(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        additional_specs: &[f64],
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateBeamPropertyFromTableComposite",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::InByRef(ComValue::F64Array(additional_specs.to_vec())),
            ],
        )
    }

    /// Creates a table beam property with cover plates specified in `additional_specs`.
    #[doc(alias = "CreateBeamPropertyFromTableWithCoverPlates")]
    pub fn create_beam_property_from_table_with_cover_plates(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        additional_specs: &[f64],
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateBeamPropertyFromTableWithCoverPlates",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::InByRef(ComValue::F64Array(additional_specs.to_vec())),
            ],
        )
    }

    /// Creates a wide-flange property from a table with optional specification values `specs`.
    #[doc(alias = "CreateWideFlangePropertyFromTable")]
    pub fn create_wide_flange_property_from_table(
        &self,
        country: SectionCountry,
        section_name: &str,
        spec: ProfileSpecType,
        specs: &[f64],
    ) -> Result<PropertyId> {
        let payload = if specs.is_empty() {
            vec![0.0]
        } else {
            specs.to_vec()
        };
        self.query_property_id(
            "CreateWideFlangePropertyFromTable",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(spec.as_code())),
                InvokeArg::InByRef(ComValue::F64Array(payload)),
            ],
        )
    }

    /// Creates a prismatic rectangular section property (`depth_y` along local Y, `depth_z` along local Z).
    #[doc(alias = "CreatePrismaticRectangleProperty")]
    pub fn create_prismatic_rectangle_property(
        &self,
        depth_y: f64,
        depth_z: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePrismaticRectangleProperty",
            &[
                InvokeArg::In(ComValue::F64(depth_y)),
                InvokeArg::In(ComValue::F64(depth_z)),
            ],
        )
    }

    /// Creates a prismatic circular section property with the given `diameter`.
    #[doc(alias = "CreatePrismaticCircleProperty")]
    pub fn create_prismatic_circle_property(&self, diameter: f64) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePrismaticCircleProperty",
            &[InvokeArg::In(ComValue::F64(diameter))],
        )
    }

    /// Creates a prismatic Tee section property.
    #[doc(alias = "CreatePrismaticTeeProperty")]
    pub fn create_prismatic_tee_property(
        &self,
        total_depth: f64,
        flange_width: f64,
        stem_depth: f64,
        stem_width: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePrismaticTeeProperty",
            &[
                InvokeArg::In(ComValue::F64(total_depth)),
                InvokeArg::In(ComValue::F64(flange_width)),
                InvokeArg::In(ComValue::F64(stem_depth)),
                InvokeArg::In(ComValue::F64(stem_width)),
            ],
        )
    }

    /// Creates a prismatic trapezoidal section property.
    #[doc(alias = "CreatePrismaticTrapezoidalProperty")]
    pub fn create_prismatic_trapezoidal_property(
        &self,
        depth: f64,
        top_width: f64,
        bottom_width: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePrismaticTrapezoidalProperty",
            &[
                InvokeArg::In(ComValue::F64(depth)),
                InvokeArg::In(ComValue::F64(top_width)),
                InvokeArg::In(ComValue::F64(bottom_width)),
            ],
        )
    }

    /// Creates a general prismatic section property from explicit geometric constants.
    #[doc(alias = "CreatePrismaticGeneralProperty")]
    pub fn create_prismatic_general_property(
        &self,
        spec: &PrismaticGeneralSpec,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePrismaticGeneralProperty",
            &[InvokeArg::InByRef(ComValue::F64Array(
                spec.to_array().to_vec(),
            ))],
        )
    }

    /// Creates a tapered I-section property.
    #[doc(alias = "CreateTaperedIProperty")]
    pub fn create_tapered_i_property(&self, spec: &TaperedISpec) -> Result<PropertyId> {
        self.query_property_id(
            "CreateTaperedIProperty",
            &[InvokeArg::InByRef(ComValue::F64Array(spec.to_vec()))],
        )
    }

    /// Creates a tapered polygonal/round tube section property.
    #[doc(alias = "CreateTaperedTubeProperty")]
    pub fn create_tapered_tube_property(
        &self,
        tube_type: TaperedTubeType,
        start_depth: f64,
        end_depth: f64,
        thickness: f64,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateTaperedTubeProperty",
            &[
                InvokeArg::In(ComValue::I32(tube_type.as_code())),
                InvokeArg::In(ComValue::F64(start_depth)),
                InvokeArg::In(ComValue::F64(end_depth)),
                InvokeArg::In(ComValue::F64(thickness)),
            ],
        )
    }

    /// Creates an `ASSIGN` profile property for auto-selection.
    #[doc(alias = "CreateAssignProfileProperty")]
    pub fn create_assign_profile_property(
        &self,
        profile_type: AssignProfileType,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateAssignProfileProperty",
            &[InvokeArg::In(ComValue::I32(profile_type.as_code()))],
        )
    }

    /// Assigns `property` to one or more `beams`.
    #[doc(alias = "AssignBeamProperty")]
    pub fn assign_beam_property(
        &self,
        beams: &[BeamId],
        property: impl Into<PropertyId>,
    ) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_truthy(
            "AssignBeamProperty",
            &[
                InvokeArg::In(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::I32(property.into().get())),
            ],
        )
    }

    /// Assigns `beta_angle` (in degrees) to one or more `beams`.
    #[doc(alias = "AssignBetaAngle")]
    pub fn assign_beta_angle(&self, beams: &[BeamId], beta_angle: f64) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_truthy(
            "AssignBetaAngle",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::F64(beta_angle)),
            ],
        )
    }

    /// Returns the country table number assigned to `beam`.
    #[doc(alias = "GetCountryTableNo")]
    pub fn country_table_no(&self, beam: impl Into<BeamId>) -> Result<i32> {
        self.query_positive_id(
            "GetCountryTableNo",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns the section table number assigned to `beam`.
    #[doc(alias = "GetSectionTableNo")]
    pub fn section_table_no(&self, beam: impl Into<BeamId>) -> Result<i32> {
        self.query_positive_id(
            "GetSectionTableNo",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns the material/elastic constants `(elasticity, poisson, density, alpha, damping_ratio)` for `beam`.
    #[doc(alias = "GetBeamConstants")]
    pub fn beam_constants(&self, beam: impl Into<BeamId>) -> Result<MemberConstants> {
        let [elasticity, poisson, density, alpha, damping_ratio] = self.query_f64_scalars(
            "GetBeamConstants",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )?;
        Ok(MemberConstants {
            elasticity,
            poisson,
            density,
            alpha,
            damping_ratio,
        })
    }

    /// Returns the total number of section properties defined in the current model.
    #[doc(alias = "GetSectionPropertyCount")]
    pub fn section_property_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetSectionPropertyCount")
    }

    /// Returns all section property reference IDs defined in the current model.
    #[doc(alias = "GetSectionPropertyList")]
    pub fn section_property_ids(&self) -> Result<Vec<PropertyId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetSectionPropertyCount",
            "GetSectionPropertyList",
        )
        .map(|ids| ids.into_iter().map(PropertyId).collect())
    }

    /// Returns the property name for `property`, or `None` if empty.
    #[doc(alias = "GetSectionPropertyName")]
    pub fn section_property_name(&self, property: impl Into<PropertyId>) -> Result<Option<String>> {
        let res = self.inner.invoke(
            "GetSectionPropertyName",
            &[
                InvokeArg::In(ComValue::I32(property.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::String),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetSectionPropertyName", 1)?;
        let name = outs.remove(0).into_string("GetSectionPropertyName")?;
        if name.is_empty() {
            Ok(None)
        } else {
            Ok(Some(name))
        }
    }

    /// Returns the section property type code for `property`.
    #[doc(alias = "GetSectionPropertyType")]
    pub fn section_property_type(&self, property: impl Into<PropertyId>) -> Result<i32> {
        self.query_positive_id(
            "GetSectionPropertyType",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )
    }

    /// Returns the country code for section property `property`.
    #[doc(alias = "GetSectionPropertyCountry")]
    pub fn section_property_country(&self, property: impl Into<PropertyId>) -> Result<i32> {
        self.query_positive_id(
            "GetSectionPropertyCountry",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )
    }

    /// Returns the 10 detailed cross-sectional property values for section `property`.
    #[doc(alias = "GetSectionPropertyValues")]
    pub fn section_property_values(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<BeamSectionPropertiesDetailed> {
        let [
            width,
            depth,
            area,
            shear_area_y,
            shear_area_z,
            moment_of_inertia_z,
            moment_of_inertia_y,
            torsional_constant,
            top_flange_thickness,
            web_thickness,
        ] = self.query_f64_scalars(
            "GetSectionPropertyValues",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )?;
        Ok(BeamSectionPropertiesDetailed {
            base: BeamSectionProperties {
                width,
                depth,
                area,
                shear_area_y,
                shear_area_z,
                moment_of_inertia_z,
                moment_of_inertia_y,
                torsional_constant,
            },
            top_flange_thickness,
            web_thickness,
        })
    }

    /// Returns the property type code and parameter array for section `property`.
    #[doc(alias = "GetSectionPropertyValuesEx")]
    pub fn section_property_values_ex(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<SectionPropertyValuesEx> {
        let res = self.inner.invoke(
            "GetSectionPropertyValuesEx",
            &[
                InvokeArg::In(ComValue::I32(property.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 24,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetSectionPropertyValuesEx", 2)?;
        let property_type = outs[0].as_i32("GetSectionPropertyValuesEx")?;
        let values = outs
            .remove(1)
            .into_f64_array("GetSectionPropertyValuesEx")?;
        Ok(SectionPropertyValuesEx {
            property_type,
            values,
        })
    }

    /// Returns the property type code and parameter array for the section assigned to `beam`.
    #[doc(alias = "GetBeamSectionPropertyValuesEx")]
    pub fn beam_section_property_values_ex(
        &self,
        beam: impl Into<BeamId>,
    ) -> Result<SectionPropertyValuesEx> {
        let res = self.inner.invoke(
            "GetBeamSectionPropertyValuesEx",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 24,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetBeamSectionPropertyValuesEx", 2)?;
        let property_type = outs[0].as_i32("GetBeamSectionPropertyValuesEx")?;
        let values = outs
            .remove(1)
            .into_f64_array("GetBeamSectionPropertyValuesEx")?;
        Ok(SectionPropertyValuesEx {
            property_type,
            values,
        })
    }

    /// Returns the total count of extended section property values.
    #[doc(alias = "GetCountofSectionPropertyValuesEx")]
    pub fn section_property_values_ex_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetCountofSectionPropertyValuesEx")
    }

    /// Returns the number of beams assigned section `property`.
    #[doc(alias = "GetSectionPropertyAssignedBeamCount")]
    pub fn section_property_assigned_beam_count(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<usize> {
        crate::helpers::query_count_with_args(
            &*self.inner,
            "GetSectionPropertyAssignedBeamCount",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )
    }

    /// Returns the IDs of all beams assigned section `property`.
    #[doc(alias = "GetSectionPropertyAssignedBeamList")]
    pub fn section_property_assigned_beams(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<Vec<BeamId>> {
        self.query_count_backed_beam_list(
            "GetSectionPropertyAssignedBeamCount",
            "GetSectionPropertyAssignedBeamList",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
            true,
        )
    }

    /// Returns the section property reference ID assigned to `beam`.
    #[doc(alias = "GetBeamSectionPropertyRefNo")]
    pub fn beam_section_property_ref_no(&self, beam: impl Into<BeamId>) -> Result<PropertyId> {
        self.query_property_id(
            "GetBeamSectionPropertyRefNo",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Removes the assigned section property from `beam`.
    #[doc(alias = "RemovePropertyFromBeam")]
    pub fn remove_property_from_beam(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_truthy(
            "RemovePropertyFromBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Deletes section/thickness property `property` from the model.
    #[doc(alias = "DeleteProperty")]
    pub fn delete_property(&self, property: impl Into<PropertyId>) -> Result<()> {
        self.invoke_truthy(
            "DeleteProperty",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )
    }

    /// Returns the unique ID string assigned to `property`, or `None` if unset.
    #[doc(alias = "GetPropertyUniqueID")]
    pub fn property_unique_id(&self, property: impl Into<PropertyId>) -> Result<Option<String>> {
        self.query_optional_property_string("GetPropertyUniqueID", property)
    }

    /// Sets the unique ID string for `property`.
    #[doc(alias = "SetPropertyUniqueID")]
    pub fn set_property_unique_id(
        &self,
        property: impl Into<PropertyId>,
        unique_id: &str,
    ) -> Result<()> {
        self.invoke_zero_or_truthy(
            "SetPropertyUniqueID",
            &[
                InvokeArg::In(ComValue::I32(property.into().get())),
                InvokeArg::In(ComValue::String(unique_id.to_string())),
            ],
        )
    }

    /// Returns the alpha angle (in radians) between principal and geometric axes of `property`.
    #[doc(alias = "GetAlphaAngleForSection")]
    pub fn alpha_angle_for_section(&self, property: impl Into<PropertyId>) -> Result<f64> {
        let [alpha] = self.query_f64_scalars(
            "GetAlphaAngleForSection",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )?;
        Ok(alpha)
    }

    /// Returns the section centroid offsets along local Y and Z axes for `property`.
    #[doc(alias = "GetCentroidLocationForSection")]
    pub fn centroid_location_for_section(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<SectionCentroid> {
        let [y_offset, z_offset] = self.query_f64_scalars(
            "GetCentroidLocationForSection",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )?;
        Ok(SectionCentroid { y_offset, z_offset })
    }

    /// Translates a `STAAD.Pro` profile name to its published catalog name for `country`.
    #[doc(alias = "GetPublishedProfileName")]
    pub fn published_profile_name(
        &self,
        staad_profile_name: &str,
        country: SectionCountry,
    ) -> Result<Option<String>> {
        self.query_optional_string(
            "GetPublishedProfileName",
            &[
                InvokeArg::In(ComValue::String(staad_profile_name.to_string())),
                InvokeArg::In(ComValue::I32(country.as_code())),
            ],
        )
    }

    /// Translates a published catalog profile name to its `STAAD.Pro` profile name for `country`.
    #[doc(alias = "GetSTAADProfileName")]
    pub fn staad_profile_name(
        &self,
        published_name: &str,
        country: SectionCountry,
    ) -> Result<Option<String>> {
        self.query_optional_string(
            "GetSTAADProfileName",
            &[
                InvokeArg::In(ComValue::String(published_name.to_string())),
                InvokeArg::In(ComValue::I32(country.as_code())),
            ],
        )
    }

    /// Returns the shape code for `section_name` in `country`'s standard database.
    #[doc(alias = "GetShapeCode")]
    pub fn shape_code(&self, country: SectionCountry, section_name: &str) -> Result<i32> {
        let res = self.inner.invoke(
            "GetShapeCode",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
            ],
        )?;
        Error::check_status(res.return_value.as_i32("GetShapeCode")?)
    }

    /// Returns the database record number for `section_name` in `country`.
    #[doc(alias = "GetRecordForSection")]
    pub fn record_for_section(&self, country: SectionCountry, section_name: &str) -> Result<i32> {
        let res = self.inner.invoke(
            "GetRecordForSection",
            &[
                InvokeArg::In(ComValue::I32(country.as_code())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
            ],
        )?;
        Error::check_status(res.return_value.as_i32("GetRecordForSection")?)
    }

    /// Updates all section properties that were resized via a `SELECT MEMBER` design command.
    #[doc(alias = "UpdatePropertiesToDesignSection")]
    pub fn update_properties_to_design_section(&self) -> Result<()> {
        self.invoke_truthy("UpdatePropertiesToDesignSection", &[])
    }

    /// Sets the standard profile database folder path.
    #[doc(alias = "SetStandardProfileDBFolder")]
    pub fn set_standard_profile_db_folder(&self, folder_name: &str) -> Result<()> {
        self.invoke_zero_or_truthy(
            "SetStandardProfileDBFolder",
            &[InvokeArg::In(ComValue::String(folder_name.to_string()))],
        )
    }

    /// Returns the currently configured standard profile database folder path, or `None` if empty.
    #[doc(alias = "GetStandardProfileDBFolder")]
    pub fn standard_profile_db_folder(&self) -> Result<Option<String>> {
        self.query_optional_string("GetStandardProfileDBFolder", &[])
    }

    /// Returns the default standard profile database folder path, or `None` if empty.
    #[doc(alias = "GetDefaultStandardProfileDBFolder")]
    pub fn default_standard_profile_db_folder(&self) -> Result<Option<String>> {
        self.query_optional_string("GetDefaultStandardProfileDBFolder", &[])
    }

    /// Returns `true` if `property` originates from the standard section database.
    #[doc(alias = "IsStandardDatabaseSection")]
    pub fn is_standard_database_section(&self, property: impl Into<PropertyId>) -> Result<bool> {
        let res = self.inner.invoke(
            "IsStandardDatabaseSection",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )?;
        res.return_value.as_bool("IsStandardDatabaseSection")
    }

    /// Returns the standard section database name for `property`, or `None` if not from standard DB.
    #[doc(alias = "GetStandardSectionDatabaseName")]
    pub fn standard_section_database_name(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<Option<String>> {
        self.query_optional_property_string("GetStandardSectionDatabaseName", property)
    }

    /// Returns the standard section table name for `property`, or `None` if not from standard DB.
    #[doc(alias = "GetStandardSectionTableName")]
    pub fn standard_section_table_name(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<Option<String>> {
        self.query_optional_property_string("GetStandardSectionTableName", property)
    }

    /// Returns the standard section name for `property`, or `None` if not from standard DB.
    #[doc(alias = "GetStandardSectionName")]
    pub fn standard_section_name(&self, property: impl Into<PropertyId>) -> Result<Option<String>> {
        self.query_optional_property_string("GetStandardSectionName", property)
    }
}

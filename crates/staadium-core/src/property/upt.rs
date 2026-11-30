//! User Provided Table (UPT) creation, section definitions, and queries.

use crate::error::{Error, Result};
use crate::helpers::{
    check_truthy_status, checked_i32_len, query_count, query_count_with_args,
    query_presized_i32_list, vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    PropertyId, UptAngleSpec, UptChannelSpec, UptDoubleAngleSpec, UptGeneralSpec, UptISectionSpec,
    UptPipeSpec, UptPrismaticSpec, UptProfilePoint2D, UptProfilePointsCount,
    UptSectionPropertyValues, UptSectionType, UptTableId, UptTableType, UptTeeSpec, UptTubeSpec,
    UptWideFlangeCompositeSpec, UptWideFlangeSpec, UptWideFlangeUnequalSpec,
};

use super::Property;

impl Property {
    /// Creates a new User Provided Table (UPT) for `table_type` and returns its [`UptTableId`].
    #[doc(alias = "CreateUPTTable")]
    pub fn create_upt_table(&self, table_type: UptTableType) -> Result<UptTableId> {
        self.query_upt_id(
            "CreateUPTTable",
            &[InvokeArg::In(ComValue::I32(table_type.as_code()))],
        )
    }

    /// Creates a User Provided Table (UPT) with explicit `table` ID and `table_type`.
    #[doc(alias = "CreateUPTTableEx")]
    pub fn create_upt_table_ex(
        &self,
        table: impl Into<UptTableId>,
        table_type: UptTableType,
    ) -> Result<UptTableId> {
        self.query_upt_id(
            "CreateUPTTableEx",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(table_type.as_code())),
            ],
        )
    }

    /// Removes the entire User Provided Table identified by `table`.
    #[doc(alias = "RemoveUPTTable")]
    pub fn remove_upt_table(&self, table: impl Into<UptTableId>) -> Result<()> {
        self.invoke_truthy(
            "RemoveUPTTable",
            &[InvokeArg::In(ComValue::I32(table.into().get()))],
        )
    }

    /// Creates a beam [`PropertyId`] from `section_name` in user table `table`.
    #[doc(alias = "CreatePropertyFromUserTable")]
    pub fn create_property_from_user_table(
        &self,
        section_name: &str,
        table: impl Into<UptTableId>,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePropertyFromUserTable",
            &[
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::I32(table.into().get())),
            ],
        )
    }

    /// Creates a beam [`PropertyId`] from `section_name` in UPT table `table`.
    #[doc(alias = "CreatePropertyFromUPTTable")]
    pub fn create_property_from_upt_table(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePropertyFromUPTTable",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
            ],
        )
    }

    /// Adds a wide-flange section to UPT `table`.
    #[doc(alias = "AddUPTPropertyWIDEFLANGE")]
    pub fn add_upt_property_wide_flange(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptWideFlangeSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyWIDEFLANGE",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.area)),
                InvokeArg::In(ComValue::F64(spec.depth)),
                InvokeArg::In(ComValue::F64(spec.web_thickness)),
                InvokeArg::In(ComValue::F64(spec.top_flange_width)),
                InvokeArg::In(ComValue::F64(spec.top_flange_thickness)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
                InvokeArg::In(ComValue::F64(spec.moi_y)),
                InvokeArg::In(ComValue::F64(spec.moi_z)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
            ],
        )
    }

    /// Adds an unequal wide-flange section to UPT `table`.
    #[doc(alias = "AddUPTPropertyWIDEFLANGEUNEQUAL")]
    pub fn add_upt_property_wide_flange_unequal(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptWideFlangeUnequalSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyWIDEFLANGEUNEQUAL",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::InByRef(ComValue::F64Array(spec.to_array().to_vec())),
            ],
        )
    }

    /// Adds a composite wide-flange section (with optional slab and bottom plate) to UPT `table`.
    #[doc(alias = "AddUPTPropertyWIDEFLANGECOMPOSITE")]
    pub fn add_upt_property_wide_flange_composite(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptWideFlangeCompositeSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyWIDEFLANGECOMPOSITE",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::InByRef(ComValue::F64Array(spec.to_vec())),
            ],
        )
    }

    /// Adds a channel section to UPT `table`.
    #[doc(alias = "AddUPTPropertyCHANNEL")]
    pub fn add_upt_property_channel(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptChannelSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyCHANNEL",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.area)),
                InvokeArg::In(ComValue::F64(spec.depth)),
                InvokeArg::In(ComValue::F64(spec.web_thickness)),
                InvokeArg::In(ComValue::F64(spec.flange_width)),
                InvokeArg::In(ComValue::F64(spec.flange_thickness)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
                InvokeArg::In(ComValue::F64(spec.moi_y)),
                InvokeArg::In(ComValue::F64(spec.moi_z)),
                InvokeArg::In(ComValue::F64(spec.cz)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
            ],
        )
    }

    /// Adds an angle section to UPT `table`.
    #[doc(alias = "AddUPTPropertyANGLE")]
    pub fn add_upt_property_angle(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptAngleSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyANGLE",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.depth)),
                InvokeArg::In(ComValue::F64(spec.width)),
                InvokeArg::In(ComValue::F64(spec.flange_thickness)),
                InvokeArg::In(ComValue::F64(spec.gyration_radius)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
            ],
        )
    }

    /// Adds a double-angle section to UPT `table`.
    #[doc(alias = "AddUPTPropertyDOUBLEANGLE")]
    pub fn add_upt_property_double_angle(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptDoubleAngleSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyDOUBLEANGLE",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.depth)),
                InvokeArg::In(ComValue::F64(spec.width)),
                InvokeArg::In(ComValue::F64(spec.flange_thickness)),
                InvokeArg::In(ComValue::F64(spec.spacing)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
                InvokeArg::In(ComValue::F64(spec.moi_y)),
                InvokeArg::In(ComValue::F64(spec.moi_z)),
                InvokeArg::In(ComValue::F64(spec.dist_z_top)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
            ],
        )
    }

    /// Adds a Tee section to UPT `table`.
    #[doc(alias = "AddUPTPropertyTEE")]
    pub fn add_upt_property_tee(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptTeeSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyTEE",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.area)),
                InvokeArg::In(ComValue::F64(spec.depth)),
                InvokeArg::In(ComValue::F64(spec.top_flange_width)),
                InvokeArg::In(ComValue::F64(spec.top_flange_thickness)),
                InvokeArg::In(ComValue::F64(spec.web_thickness)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
                InvokeArg::In(ComValue::F64(spec.moi_y)),
                InvokeArg::In(ComValue::F64(spec.moi_z)),
                InvokeArg::In(ComValue::F64(spec.dist_z_top)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
            ],
        )
    }

    /// Adds a pipe section to UPT `table`.
    #[doc(alias = "AddUPTPropertyPIPE")]
    pub fn add_upt_property_pipe(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptPipeSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyPIPE",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.outer_diameter)),
                InvokeArg::In(ComValue::F64(spec.inner_diameter)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
            ],
        )
    }

    /// Adds a tube section to UPT `table`.
    #[doc(alias = "AddUPTPropertyTUBE")]
    pub fn add_upt_property_tube(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptTubeSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyTUBE",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.area)),
                InvokeArg::In(ComValue::F64(spec.depth)),
                InvokeArg::In(ComValue::F64(spec.width)),
                InvokeArg::In(ComValue::F64(spec.thickness)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
                InvokeArg::In(ComValue::F64(spec.moi_y)),
                InvokeArg::In(ComValue::F64(spec.moi_z)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
            ],
        )
    }

    /// Adds a general section to UPT `table`.
    #[doc(alias = "AddUPTPropertyGENERAL")]
    pub fn add_upt_property_general(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptGeneralSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyGENERAL",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.area)),
                InvokeArg::In(ComValue::F64(spec.depth)),
                InvokeArg::In(ComValue::F64(spec.thickness_parallel_depth)),
                InvokeArg::In(ComValue::F64(spec.width)),
                InvokeArg::In(ComValue::F64(spec.thickness_parallel_flange)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
                InvokeArg::In(ComValue::F64(spec.moi_y)),
                InvokeArg::In(ComValue::F64(spec.moi_z)),
                InvokeArg::In(ComValue::F64(spec.section_modulus_z)),
                InvokeArg::In(ComValue::F64(spec.section_modulus_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
                InvokeArg::In(ComValue::F64(spec.plastic_modulus_z)),
                InvokeArg::In(ComValue::F64(spec.plastic_modulus_y)),
                InvokeArg::In(ComValue::F64(spec.warping_constant)),
                InvokeArg::In(ComValue::F64(spec.depth_of_web)),
            ],
        )
    }

    /// Adds a tapered/custom I-section to UPT `table`.
    #[doc(alias = "AddUPTPropertyISECTION")]
    pub fn add_upt_property_i_section(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptISectionSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyISECTION",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.depth_start)),
                InvokeArg::In(ComValue::F64(spec.web_thickness)),
                InvokeArg::In(ComValue::F64(spec.depth_end)),
                InvokeArg::In(ComValue::F64(spec.top_flange_width)),
                InvokeArg::In(ComValue::F64(spec.top_flange_thickness)),
                InvokeArg::In(ComValue::F64(spec.bottom_flange_width)),
                InvokeArg::In(ComValue::F64(spec.bottom_flange_thickness)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
            ],
        )
    }

    /// Adds a prismatic section to UPT `table`.
    #[doc(alias = "AddUPTPropertyPRISMATIC")]
    pub fn add_upt_property_prismatic(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        spec: &UptPrismaticSpec,
    ) -> Result<()> {
        self.invoke_truthy(
            "AddUPTPropertyPRISMATIC",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::F64(spec.area)),
                InvokeArg::In(ComValue::F64(spec.torsional_constant)),
                InvokeArg::In(ComValue::F64(spec.moi_y)),
                InvokeArg::In(ComValue::F64(spec.moi_z)),
                InvokeArg::In(ComValue::F64(spec.shear_area_y)),
                InvokeArg::In(ComValue::F64(spec.shear_area_z)),
                InvokeArg::In(ComValue::F64(spec.depth_y)),
                InvokeArg::In(ComValue::F64(spec.depth_z)),
            ],
        )
    }

    /// Removes `section_name` from UPT `table`.
    #[doc(alias = "RemovePropertyFromUPTTable")]
    pub fn remove_property_from_upt_table(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemovePropertyFromUPTTable",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
            ],
        )
    }

    /// Returns the number of User Provided Tables defined in the model.
    #[doc(alias = "GetUserProvidedTableCount")]
    pub fn upt_table_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetUserProvidedTableCount")
    }

    /// Returns all User Provided Table IDs defined in the model.
    #[doc(alias = "GetUserProvidedTableList")]
    pub fn upt_table_ids(&self) -> Result<Vec<UptTableId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetUserProvidedTableCount",
            "GetUserProvidedTableList",
        )
        .map(|ids| ids.into_iter().map(UptTableId).collect())
    }

    /// Returns the User Provided Table reference ID at `table_index`.
    #[doc(alias = "GetUserProvidedTableNo")]
    pub fn upt_table_no(&self, table_index: usize) -> Result<UptTableId> {
        let index = checked_i32_len(table_index, "table_index")?;
        self.query_upt_id(
            "GetUserProvidedTableNo",
            &[InvokeArg::In(ComValue::I32(index))],
        )
    }

    /// Returns the number of sections defined in UPT `table`.
    #[doc(alias = "GetUserProvidedTableSectionCount")]
    pub fn upt_table_section_count(&self, table: impl Into<UptTableId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetUserProvidedTableSectionCount",
            &[InvokeArg::In(ComValue::I32(table.into().get()))],
        )
    }

    /// Returns all section names defined in UPT `table`.
    #[doc(alias = "GetUserProvidedTableSectionList")]
    pub fn upt_table_section_names(&self, table: impl Into<UptTableId>) -> Result<Vec<String>> {
        let table_id = table.into().get();
        let count = query_count_with_args(
            &*self.inner,
            "GetUserProvidedTableSectionCount",
            &[InvokeArg::In(ComValue::I32(table_id))],
        )?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetUserProvidedTableSectionList",
            &[
                InvokeArg::In(ComValue::I32(table_id)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::String,
                    len: count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetUserProvidedTableSectionList", 1)?;
        outs.remove(0)
            .into_string_array("GetUserProvidedTableSectionList")
    }

    /// Returns the section type code of UPT `table`.
    #[doc(alias = "GetUserProvidedTableSectionType")]
    pub fn upt_table_section_type(&self, table: impl Into<UptTableId>) -> Result<UptSectionType> {
        let res = self.inner.invoke(
            "GetUserProvidedTableSectionType",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetUserProvidedTableSectionType", 1)?;
        let code = outs[0].as_i32("GetUserProvidedTableSectionType")?;
        Ok(UptSectionType::from_code(code))
    }

    /// Returns the number of section property values for `section_name` in UPT `table`.
    #[doc(alias = "GetUserProvidedTableSectionPropertyCount")]
    pub fn upt_table_section_property_count(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
    ) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetUserProvidedTableSectionPropertyCount",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
            ],
        )
    }

    /// Returns the UPT section type and property parameter list for `section_name` in `table`.
    #[doc(alias = "GetUserProvidedTableSectionProperties")]
    pub fn upt_table_section_properties(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
    ) -> Result<UptSectionPropertyValues> {
        let res = self.inner.invoke(
            "GetUserProvidedTableSectionProperties",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 24,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetUserProvidedTableSectionProperties", 2)?;
        let code = outs[0].as_i32("GetUserProvidedTableSectionProperties")?;
        let values = outs
            .remove(1)
            .into_f64_array("GetUserProvidedTableSectionProperties")?;
        Ok(UptSectionPropertyValues {
            section_type: UptSectionType::from_code(code),
            values,
        })
    }

    /// Returns the outer and inner boundary point counts for a UPT general section.
    #[doc(alias = "GetUptGeneralProfilePointsCount")]
    pub fn upt_general_profile_points_count(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
    ) -> Result<UptProfilePointsCount> {
        let res = self.inner.invoke(
            "GetUptGeneralProfilePointsCount",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetUptGeneralProfilePointsCount", 2)?;
        let outer = usize::try_from(Error::check_status(
            outs[0].as_i32("GetUptGeneralProfilePointsCount")?,
        )?)
        .map_err(|_| Error::from_openstaad_code(-1))?;
        let inner = usize::try_from(Error::check_status(
            outs[1].as_i32("GetUptGeneralProfilePointsCount")?,
        )?)
        .map_err(|_| Error::from_openstaad_code(-1))?;
        Ok(UptProfilePointsCount { outer, inner })
    }

    /// Returns the local `(Z, Y)` boundary coordinates for a UPT general section.
    ///
    /// Unlike `openstaadpy` (which always sized arrays using `outer` count and did not guard `0`),
    /// this selects `inner` vs `outer` count based on `is_inner` and short-circuits empty counts.
    #[doc(alias = "GetUptGeneralProfileBoundaryPoints")]
    pub fn upt_general_profile_boundary_points(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
        is_inner: bool,
    ) -> Result<Vec<UptProfilePoint2D>> {
        let table_id = table.into();
        let counts = self.upt_general_profile_points_count(table_id, section_name)?;
        let count = if is_inner { counts.inner } else { counts.outer };
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetUptGeneralProfileBoundaryPoints",
            &[
                InvokeArg::In(ComValue::I32(table_id.get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::In(ComValue::Bool(is_inner)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: count,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetUptGeneralProfileBoundaryPoints", 2)?;
        let ys = outs
            .remove(1)
            .into_f64_array("GetUptGeneralProfileBoundaryPoints")?;
        let zs = outs
            .remove(0)
            .into_f64_array("GetUptGeneralProfileBoundaryPoints")?;
        Ok(zs
            .into_iter()
            .zip(ys)
            .map(|(z, y)| UptProfilePoint2D { z, y })
            .collect())
    }

    /// Returns the 4 local `(Z, Y)` stress-location points for a UPT general section.
    #[doc(alias = "GetUptGeneralStressLocationPoints")]
    pub fn upt_general_stress_location_points(
        &self,
        table: impl Into<UptTableId>,
        section_name: &str,
    ) -> Result<[UptProfilePoint2D; 4]> {
        let res = self.inner.invoke(
            "GetUptGeneralStressLocationPoints",
            &[
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(section_name.to_string())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 4,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 4,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetUptGeneralStressLocationPoints", 2)?;
        let ys: [f64; 4] = vec_into_fixed(
            outs.remove(1)
                .into_f64_array("GetUptGeneralStressLocationPoints")?,
            "GetUptGeneralStressLocationPoints",
        )?;
        let zs: [f64; 4] = vec_into_fixed(
            outs.remove(0)
                .into_f64_array("GetUptGeneralStressLocationPoints")?,
            "GetUptGeneralStressLocationPoints",
        )?;
        Ok([
            UptProfilePoint2D { z: zs[0], y: ys[0] },
            UptProfilePoint2D { z: zs[1], y: ys[1] },
            UptProfilePoint2D { z: zs[2], y: ys[2] },
            UptProfilePoint2D { z: zs[3], y: ys[3] },
        ])
    }
}

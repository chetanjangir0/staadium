//! Plate thickness, parametric surface thickness, and plate element specification/offset methods.

use crate::error::Result;
use crate::helpers::{
    check_optional_status, check_truthy_status, query_count, query_presized_i32_list,
    vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    CoordinateSystem, ElementOffsetDirection, ElementOffsetSpec, MemberSpecId, NodeId, PlateId,
    Point3, PropertyId,
};

use super::Property;

impl Property {
    /// Creates a 4-node plate thickness property and returns its [`PropertyId`].
    #[doc(alias = "CreatePlateThicknessProperty")]
    pub fn create_plate_thickness_property(&self, thicknesses: [f64; 4]) -> Result<PropertyId> {
        self.query_property_id(
            "CreatePlateThicknessProperty",
            &[InvokeArg::In(ComValue::F64Array(thicknesses.to_vec()))],
        )
    }

    /// Creates a uniform or varying parametric surface thickness property from `node_thicknesses`.
    #[doc(alias = "CreateParametricSurfaceThicknessProperty")]
    pub fn create_parametric_surface_thickness_property(
        &self,
        node_thicknesses: &[f64],
    ) -> Result<PropertyId> {
        self.query_property_id(
            "CreateParametricSurfaceThicknessProperty",
            &[InvokeArg::InByRef(ComValue::F64Array(
                node_thicknesses.to_vec(),
            ))],
        )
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

    /// Returns the 4 corner thickness values for `plate`.
    #[doc(alias = "GetPlateThickness")]
    pub fn plate_thickness(&self, plate: impl Into<PlateId>) -> Result<[f64; 4]> {
        let res = self.inner.invoke(
            "GetPlateThickness",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 4,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetPlateThickness", 1)?;
        vec_into_fixed(
            outs.remove(0).into_f64_array("GetPlateThickness")?,
            "GetPlateThickness",
        )
    }

    /// Returns the number of plate thickness properties in the model.
    #[doc(alias = "GetThicknessPropertyCount")]
    pub fn thickness_property_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetThicknessPropertyCount")
    }

    /// Returns all plate thickness property reference IDs in the model.
    #[doc(alias = "GetThicknessPropertyList")]
    pub fn thickness_property_ids(&self) -> Result<Vec<PropertyId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetThicknessPropertyCount",
            "GetThicknessPropertyList",
        )
        .map(|ids| ids.into_iter().map(PropertyId).collect())
    }

    /// Returns the number of plates assigned thickness `property`.
    #[doc(alias = "GetThicknessPropertyAssignedPlateCount")]
    pub fn thickness_property_assigned_plate_count(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<usize> {
        crate::helpers::query_count_with_args(
            &*self.inner,
            "GetThicknessPropertyAssignedPlateCount",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
        )
    }

    /// Returns the IDs of all plates assigned thickness `property`.
    #[doc(alias = "GetThicknessPropertyAssignedPlateList")]
    pub fn thickness_property_assigned_plates(
        &self,
        property: impl Into<PropertyId>,
    ) -> Result<Vec<PlateId>> {
        self.query_count_backed_i32_list(
            "GetThicknessPropertyAssignedPlateCount",
            "GetThicknessPropertyAssignedPlateList",
            &[InvokeArg::In(ComValue::I32(property.into().get()))],
            true,
        )
        .map(|ids| ids.into_iter().map(PlateId).collect())
    }

    /// Returns the 4 node thickness values for thickness `property`.
    #[doc(alias = "GetThicknessPropertyValues")]
    pub fn thickness_property_values(&self, property: impl Into<PropertyId>) -> Result<[f64; 4]> {
        let res = self.inner.invoke(
            "GetThicknessPropertyValues",
            &[
                InvokeArg::In(ComValue::I32(property.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 4,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetThicknessPropertyValues", 1)?;
        vec_into_fixed(
            outs.remove(0)
                .into_f64_array("GetThicknessPropertyValues")?,
            "GetThicknessPropertyValues",
        )
    }

    /// Returns the thickness/section property reference ID assigned to `plate`.
    #[doc(alias = "GetPlateSectionPropertyRefNo")]
    pub fn plate_section_property_ref_no(&self, plate: impl Into<PlateId>) -> Result<PropertyId> {
        self.query_property_id(
            "GetPlateSectionPropertyRefNo",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Removes the assigned thickness property from `plate`.
    #[doc(alias = "RemovePropertyFromPlate")]
    pub fn remove_property_from_plate(&self, plate: impl Into<PlateId>) -> Result<()> {
        self.invoke_truthy(
            "RemovePropertyFromPlate",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Creates an element `PLANE STRESS` specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateElementPlaneStressSpec")]
    pub fn create_element_plane_stress_spec(&self) -> Result<MemberSpecId> {
        self.query_spec_id("CreateElementPlaneStressSpec", &[])
    }

    /// Creates an element `IGNORE INPLANE ROTATION` specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateElementIgnoreInplaneRotnSpec")]
    pub fn create_element_ignore_inplane_rotation_spec(&self) -> Result<MemberSpecId> {
        self.query_spec_id("CreateElementIgnoreInplaneRotnSpec", &[])
    }

    /// Creates an element node release specification for `node` across `[FX, FY, FZ, MX, MY, MZ]`.
    #[doc(alias = "CreateElementNodeReleaseSpec")]
    pub fn create_element_node_release_spec(
        &self,
        node: impl Into<NodeId>,
        releases: [bool; 6],
    ) -> Result<MemberSpecId> {
        let raw_releases: Vec<i32> = releases.into_iter().map(i32::from).collect();
        self.query_spec_id(
            "CreateElementNodeReleaseSpec",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::InByRef(ComValue::I32Array(raw_releases)),
            ],
        )
    }

    /// Assigns element specification `spec` to one or more `plates`.
    #[doc(alias = "AssignElementSpecToPlate")]
    pub fn assign_element_spec_to_plates(
        &self,
        plates: &[PlateId],
        spec: impl Into<MemberSpecId>,
    ) -> Result<()> {
        if plates.is_empty() {
            return Ok(());
        }
        let raw_plates: Vec<i32> = plates.iter().map(|p| p.get()).collect();
        self.invoke_truthy(
            "AssignElementSpecToPlate",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_plates)),
                InvokeArg::In(ComValue::I32(spec.into().get())),
            ],
        )
    }

    /// Removes the `PLANE STRESS` specification from `plate`.
    #[doc(alias = "RemoveElementPlaneStressSpecFromPlate")]
    pub fn remove_element_plane_stress_spec_from_plate(
        &self,
        plate: impl Into<PlateId>,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemoveElementPlaneStressSpecFromPlate",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Removes the `IGNORE INPLANE ROTATION` specification from `plate`.
    #[doc(alias = "RemoveElementIgnoreInplaneRotnSpecFromPlate")]
    pub fn remove_element_ignore_inplane_rotation_spec_from_plate(
        &self,
        plate: impl Into<PlateId>,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemoveElementIgnoreInplaneRotnSpecFromPlate",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Removes the element node release specification for `node` from `plate`.
    #[doc(alias = "RemoveElementNodeReleaseSpecFromPlate")]
    pub fn remove_element_node_release_spec_from_plate(
        &self,
        plate: impl Into<PlateId>,
        node: impl Into<NodeId>,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemoveElementNodeReleaseSpecFromPlate",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(node.into().get())),
            ],
        )
    }

    /// Removes all element node release specifications from the model.
    #[doc(alias = "RemoveAllElementNodeReleaseSpec")]
    pub fn remove_all_element_node_release_specs(&self) -> Result<()> {
        self.invoke_truthy("RemoveAllElementNodeReleaseSpec", &[])
    }

    /// Creates a plate element offset specification (`Local` or `Global`) for 1-based corner index `plate_node_index` (`1..=4`).
    #[doc(alias = "CreateElementOffsetSpec")]
    pub fn create_element_offset_spec(
        &self,
        coords: CoordinateSystem,
        plate_node_index: i32,
        offset: Point3,
    ) -> Result<MemberSpecId> {
        self.query_spec_id(
            "CreateElementOffsetSpec",
            &[
                InvokeArg::In(ComValue::I32(coords.as_code())),
                InvokeArg::In(ComValue::I32(plate_node_index)),
                InvokeArg::In(ComValue::F64(offset.x)),
                InvokeArg::In(ComValue::F64(offset.y)),
                InvokeArg::In(ComValue::F64(offset.z)),
            ],
        )
    }

    /// Creates a plate element local-Z offset specification for its 4 corners.
    #[doc(alias = "CreateElementLocalZOffsetSpec")]
    pub fn create_element_local_z_offset_spec(&self, offsets: [f64; 4]) -> Result<MemberSpecId> {
        self.query_spec_id(
            "CreateElementLocalZOffsetSpec",
            &[
                InvokeArg::In(ComValue::F64(offsets[0])),
                InvokeArg::In(ComValue::F64(offsets[1])),
                InvokeArg::In(ComValue::F64(offsets[2])),
                InvokeArg::In(ComValue::F64(offsets[3])),
            ],
        )
    }

    /// Returns the local `(x, y, z)` offset of `plate` at 1-based corner `plate_node_index` (`1..=4`).
    #[doc(alias = "GetElementLocalOffset")]
    pub fn element_local_offset(
        &self,
        plate: impl Into<PlateId>,
        plate_node_index: i32,
    ) -> Result<Point3> {
        let [x, y, z] = self.query_f64_scalars(
            "GetElementLocalOffset",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(plate_node_index)),
            ],
        )?;
        Ok(Point3::new(x, y, z))
    }

    /// Returns the global `(x, y, z)` offset of `plate` at 1-based corner `plate_node_index` (`1..=4`).
    #[doc(alias = "GetElementGlobalOffSet")]
    pub fn element_global_offset(
        &self,
        plate: impl Into<PlateId>,
        plate_node_index: i32,
    ) -> Result<Point3> {
        let [x, y, z] = self.query_f64_scalars(
            "GetElementGlobalOffSet",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(plate_node_index)),
            ],
        )?;
        Ok(Point3::new(x, y, z))
    }

    /// Returns the offset direction and `(x, y, z)` vector of `plate` at 1-based corner `plate_node_index` (`1..=4`).
    ///
    /// Passes `plate_node_index` directly without `openstaadpy`'s `+ 1` shift bug.
    #[doc(alias = "GetElementOffSetSpec")]
    pub fn element_offset_spec(
        &self,
        plate: impl Into<PlateId>,
        plate_node_index: i32,
    ) -> Result<ElementOffsetSpec> {
        let res = self.inner.invoke(
            "GetElementOffSetSpec",
            &[
                InvokeArg::In(ComValue::I32(plate.into().get())),
                InvokeArg::In(ComValue::I32(plate_node_index)),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetElementOffSetSpec", 4)?;
        Ok(ElementOffsetSpec {
            direction: ElementOffsetDirection::from_code(outs[0].as_i32("GetElementOffSetSpec")?),
            offset: Point3::new(
                outs[1].as_f64("GetElementOffSetSpec")?,
                outs[2].as_f64("GetElementOffSetSpec")?,
                outs[3].as_f64("GetElementOffSetSpec")?,
            ),
        })
    }

    /// Returns the total number of element offset specifications in the model.
    #[doc(alias = "GetElementOffsetSpecCount")]
    pub fn element_offset_spec_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetElementOffsetSpecCount")
    }

    /// Removes all element offset specifications from the model.
    #[doc(alias = "RemoveAllElementOffsetSpec")]
    pub fn remove_all_element_offset_specs(&self) -> Result<()> {
        self.invoke_truthy("RemoveAllElementOffsetSpec", &[])
    }
}

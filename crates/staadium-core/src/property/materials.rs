//! Material creation, assignment, removal, and property queries.

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, query_count, query_count_with_args, vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, ConcreteMaterialSpec, IsotropicMaterial, IsotropicMaterialAssigned,
    IsotropicMaterialEx, IsotropicMaterialExSpec, IsotropicMaterialSpec, IsotropicMaterialType,
    MaterialProperty, MaterialPropertyEx, MaterialWriteOutcome, Orthotropic2DMaterial,
    Orthotropic3DMaterial, PhysicalMaterialSpec, PlateId, SolidId, SteelMaterialSpec,
};

use super::Property;

impl Property {
    fn query_material_write(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<MaterialWriteOutcome> {
        let res = self.inner.invoke(method, args)?;
        let code = Error::check_status(res.return_value.as_i32(method)?)?;
        if code == 0 {
            Ok(MaterialWriteOutcome::Created)
        } else {
            Ok(MaterialWriteOutcome::Updated)
        }
    }

    fn query_isotropic_name_and_scalars<const N: usize>(
        &self,
        method: &'static str,
        material_index: usize,
    ) -> Result<(String, [f64; N])> {
        let idx = crate::helpers::checked_i32_len(material_index, "material_index")?;
        let mut args = Vec::with_capacity(1 + N);
        args.push(InvokeArg::In(ComValue::I32(idx)));
        for _ in 0..N {
            args.push(InvokeArg::OutScalar(ScalarOutKind::F64));
        }
        let res = self.inner.invoke(method, &args)?;
        let name = res.return_value.clone().into_string(method)?;
        if name.is_empty() {
            return Err(Error::from_openstaad_code(-1));
        }
        let (_, outs) = res.into_out_values(method, N)?;
        let mut values = [0.0; N];
        for (dst, src) in values.iter_mut().zip(outs.iter()) {
            *dst = src.as_f64(method)?;
        }
        Ok((name, values))
    }

    /// Returns the material name assigned to `beam` (e.g. `"STEEL"`, `"CONCRETE"`),
    /// or `None` if unassigned or empty.
    #[doc(alias = "GetBeamMaterialName")]
    pub fn beam_material_name(&self, beam: impl Into<BeamId>) -> Result<Option<String>> {
        self.query_optional_beam_string("GetBeamMaterialName", beam)
    }

    /// Returns the material name assigned to `element`, or `None` if unassigned or empty.
    #[doc(alias = "GetElementMaterialName")]
    pub fn element_material_name(&self, element: i32) -> Result<Option<String>> {
        self.query_optional_string(
            "GetElementMaterialName",
            &[InvokeArg::In(ComValue::I32(element))],
        )
    }

    /// Returns the material name assigned to `plate`, or `None` if unassigned or empty.
    #[doc(alias = "GetPlateMaterialName")]
    pub fn plate_material_name(&self, plate: impl Into<PlateId>) -> Result<Option<String>> {
        self.query_optional_string(
            "GetPlateMaterialName",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Returns the material name assigned to `solid`, or `None` if unassigned or empty.
    #[doc(alias = "GetSolidMaterialName")]
    pub fn solid_material_name(&self, solid: impl Into<SolidId>) -> Result<Option<String>> {
        self.query_optional_string(
            "GetSolidMaterialName",
            &[InvokeArg::In(ComValue::I32(solid.into().get()))],
        )
    }

    /// Sets the active/default material name used when creating subsequent section properties.
    #[doc(alias = "SetMaterialName")]
    pub fn set_material_name(&self, material_name: &str) -> Result<()> {
        self.invoke_zero_or_truthy(
            "SetMaterialName",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
        )
    }

    /// Deletes the material named `material_name`.
    #[doc(alias = "DeleteMaterial")]
    pub fn delete_material(&self, material_name: &str) -> Result<()> {
        self.invoke_truthy(
            "DeleteMaterial",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
        )
    }

    /// Assigns `material_name` (e.g. `"STEEL"`, `"CONCRETE"`) to `beams`.
    #[doc(alias = "AssignMaterialToMember")]
    pub fn assign_material_to_members(&self, material_name: &str, beams: &[BeamId]) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_truthy(
            "AssignMaterialToMember",
            &[
                InvokeArg::In(ComValue::String(material_name.to_string())),
                InvokeArg::In(ComValue::I32Array(raw_beams)),
            ],
        )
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
        self.invoke_truthy(
            "AssignMaterialToSolid",
            &[
                InvokeArg::In(ComValue::String(material_name.to_string())),
                InvokeArg::InByRef(ComValue::I32Array(raw_solids)),
            ],
        )
    }

    /// Removes assigned material from one or more `beams`.
    #[doc(alias = "RemoveMaterialFromBeam")]
    pub fn remove_material_from_beams(&self, beams: &[BeamId]) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_truthy(
            "RemoveMaterialFromBeam",
            &[InvokeArg::InByRef(ComValue::I32Array(raw_beams))],
        )
    }

    /// Removes assigned material from one or more `plates`.
    #[doc(alias = "RemoveMaterialFromPlate")]
    pub fn remove_material_from_plates(&self, plates: &[PlateId]) -> Result<()> {
        if plates.is_empty() {
            return Ok(());
        }
        let raw_plates: Vec<i32> = plates.iter().map(|p| p.get()).collect();
        self.invoke_truthy(
            "RemoveMaterialFromPlate",
            &[InvokeArg::InByRef(ComValue::I32Array(raw_plates))],
        )
    }

    /// Removes assigned material from one or more `solids`.
    #[doc(alias = "RemoveMaterialFromSolid")]
    pub fn remove_material_from_solids(&self, solids: &[SolidId]) -> Result<()> {
        if solids.is_empty() {
            return Ok(());
        }
        let raw_solids: Vec<i32> = solids.iter().map(|s| s.get()).collect();
        self.invoke_truthy(
            "RemoveMaterialFromSolid",
            &[InvokeArg::InByRef(ComValue::I32Array(raw_solids))],
        )
    }

    /// Returns basic material constants for `material_name`.
    #[doc(alias = "GetMaterialProperty")]
    pub fn material_property(&self, material_name: &str) -> Result<MaterialProperty> {
        let [elasticity, poisson, density, alpha, damping_ratio] = self.query_f64_scalars(
            "GetMaterialProperty",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
        )?;
        Ok(MaterialProperty {
            elasticity,
            poisson,
            density,
            alpha,
            damping_ratio,
        })
    }

    /// Returns extended material constants (including `Fy`, `Fu`, `Ry`, `Rt`, `Fcu`) for `material_name`.
    #[doc(alias = "GetMaterialPropertyEx")]
    pub fn material_property_ex(&self, material_name: &str) -> Result<MaterialPropertyEx> {
        let [
            elasticity,
            poisson,
            density,
            alpha,
            damping_ratio,
            fy,
            fu,
            ry,
            rt,
            fcu,
        ] = self.query_f64_scalars(
            "GetMaterialPropertyEx",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
        )?;
        Ok(MaterialPropertyEx {
            elasticity,
            poisson,
            density,
            alpha,
            damping_ratio,
            fy,
            fu,
            ry,
            rt,
            fcu,
        })
    }

    /// Returns the total count of all materials (isotropic and orthotropic) in the model.
    #[doc(alias = "GetMaterialPropertyCount")]
    pub fn material_property_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetMaterialPropertyCount")
    }

    /// Returns the number of isotropic materials in the model.
    #[doc(alias = "GetIsotropicMaterialCount")]
    pub fn isotropic_material_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetIsotropicMaterialCount")
    }

    /// Returns isotropic material properties at 0-based `material_index` in the full material list.
    #[doc(alias = "GetIsotropicMaterialProperties")]
    pub fn isotropic_material_properties(
        &self,
        material_index: usize,
    ) -> Result<IsotropicMaterial> {
        let (
            name,
            [
                elasticity,
                poisson,
                shear_modulus,
                density,
                alpha,
                damping_ratio,
            ],
        ) = self
            .query_isotropic_name_and_scalars("GetIsotropicMaterialProperties", material_index)?;
        Ok(IsotropicMaterial {
            name,
            elasticity,
            poisson,
            shear_modulus,
            density,
            alpha,
            damping_ratio,
        })
    }

    /// Returns extended isotropic material properties at 0-based `material_index`.
    #[doc(alias = "GetIsotropicMaterialPropertiesEx")]
    pub fn isotropic_material_properties_ex(
        &self,
        material_index: usize,
    ) -> Result<IsotropicMaterialEx> {
        let (
            name,
            [
                elasticity,
                poisson,
                shear_modulus,
                density,
                alpha,
                damping_ratio,
                fy,
                fu,
                ry,
                rt,
                fcu,
            ],
        ) = self
            .query_isotropic_name_and_scalars("GetIsotropicMaterialPropertiesEx", material_index)?;
        Ok(IsotropicMaterialEx {
            name,
            elasticity,
            poisson,
            shear_modulus,
            density,
            alpha,
            damping_ratio,
            fy,
            fu,
            ry,
            rt,
            fcu,
        })
    }

    /// Returns isotropic material properties and assignment status at 0-based `material_index`.
    #[doc(alias = "GetIsotropicMaterialPropertiesAssigned")]
    pub fn isotropic_material_properties_assigned(
        &self,
        material_index: usize,
    ) -> Result<IsotropicMaterialAssigned> {
        let idx = crate::helpers::checked_i32_len(material_index, "material_index")?;
        let res = self.inner.invoke(
            "GetIsotropicMaterialPropertiesAssigned",
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        let name = res
            .return_value
            .clone()
            .into_string("GetIsotropicMaterialPropertiesAssigned")?;
        if name.is_empty() {
            return Err(Error::from_openstaad_code(-1));
        }
        let (_, outs) = res.into_out_values("GetIsotropicMaterialPropertiesAssigned", 7)?;
        let assigned = outs[6].as_bool("GetIsotropicMaterialPropertiesAssigned")?;
        Ok(IsotropicMaterialAssigned {
            material: IsotropicMaterial {
                name,
                elasticity: outs[0].as_f64("GetIsotropicMaterialPropertiesAssigned")?,
                poisson: outs[1].as_f64("GetIsotropicMaterialPropertiesAssigned")?,
                shear_modulus: outs[2].as_f64("GetIsotropicMaterialPropertiesAssigned")?,
                density: outs[3].as_f64("GetIsotropicMaterialPropertiesAssigned")?,
                alpha: outs[4].as_f64("GetIsotropicMaterialPropertiesAssigned")?,
                damping_ratio: outs[5].as_f64("GetIsotropicMaterialPropertiesAssigned")?,
            },
            is_assigned: assigned,
        })
    }

    /// Returns the number of 2D orthotropic materials in the model.
    #[doc(alias = "GetOrthotropic2DMaterialCount")]
    pub fn orthotropic_2d_material_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetOrthotropic2DMaterialCount")
    }

    /// Returns 2D orthotropic material properties at 0-based `material_index`.
    #[doc(alias = "GetOrthotropic2DMaterialProperties")]
    pub fn orthotropic_2d_material_properties(
        &self,
        material_index: usize,
    ) -> Result<Orthotropic2DMaterial> {
        let idx = crate::helpers::checked_i32_len(material_index, "material_index")?;
        let res = self.inner.invoke(
            "GetOrthotropic2DMaterialProperties",
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 2,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 2,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 2,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 2,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 2,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetOrthotropic2DMaterialProperties", 6)?;
        let damping_ratio = vec_into_fixed(
            outs.remove(5)
                .into_f64_array("GetOrthotropic2DMaterialProperties")?,
            "GetOrthotropic2DMaterialProperties",
        )?;
        let alpha = vec_into_fixed(
            outs.remove(4)
                .into_f64_array("GetOrthotropic2DMaterialProperties")?,
            "GetOrthotropic2DMaterialProperties",
        )?;
        let density = vec_into_fixed(
            outs.remove(3)
                .into_f64_array("GetOrthotropic2DMaterialProperties")?,
            "GetOrthotropic2DMaterialProperties",
        )?;
        let shear_modulus = vec_into_fixed(
            outs.remove(2)
                .into_f64_array("GetOrthotropic2DMaterialProperties")?,
            "GetOrthotropic2DMaterialProperties",
        )?;
        let poisson = vec_into_fixed(
            outs.remove(1)
                .into_f64_array("GetOrthotropic2DMaterialProperties")?,
            "GetOrthotropic2DMaterialProperties",
        )?;
        let elasticity = vec_into_fixed(
            outs.remove(0)
                .into_f64_array("GetOrthotropic2DMaterialProperties")?,
            "GetOrthotropic2DMaterialProperties",
        )?;
        Ok(Orthotropic2DMaterial {
            elasticity,
            poisson,
            shear_modulus,
            density,
            alpha,
            damping_ratio,
        })
    }

    /// Returns the number of 3D orthotropic materials in the model.
    #[doc(alias = "GetOrthotropic3DMaterialCount")]
    pub fn orthotropic_3d_material_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetOrthotropic3DMaterialCount")
    }

    /// Returns 3D orthotropic material properties at 0-based `material_index`.
    #[doc(alias = "GetOrthotropic3DMaterialProperties")]
    pub fn orthotropic_3d_material_properties(
        &self,
        material_index: usize,
    ) -> Result<Orthotropic3DMaterial> {
        let idx = crate::helpers::checked_i32_len(material_index, "material_index")?;
        let res = self.inner.invoke(
            "GetOrthotropic3DMaterialProperties",
            &[
                InvokeArg::In(ComValue::I32(idx)),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetOrthotropic3DMaterialProperties", 6)?;
        let damping_ratio = vec_into_fixed(
            outs.remove(5)
                .into_f64_array("GetOrthotropic3DMaterialProperties")?,
            "GetOrthotropic3DMaterialProperties",
        )?;
        let alpha = vec_into_fixed(
            outs.remove(4)
                .into_f64_array("GetOrthotropic3DMaterialProperties")?,
            "GetOrthotropic3DMaterialProperties",
        )?;
        let density = vec_into_fixed(
            outs.remove(3)
                .into_f64_array("GetOrthotropic3DMaterialProperties")?,
            "GetOrthotropic3DMaterialProperties",
        )?;
        let shear_modulus = vec_into_fixed(
            outs.remove(2)
                .into_f64_array("GetOrthotropic3DMaterialProperties")?,
            "GetOrthotropic3DMaterialProperties",
        )?;
        let poisson = vec_into_fixed(
            outs.remove(1)
                .into_f64_array("GetOrthotropic3DMaterialProperties")?,
            "GetOrthotropic3DMaterialProperties",
        )?;
        let elasticity = vec_into_fixed(
            outs.remove(0)
                .into_f64_array("GetOrthotropic3DMaterialProperties")?,
            "GetOrthotropic3DMaterialProperties",
        )?;
        Ok(Orthotropic3DMaterial {
            elasticity,
            poisson,
            shear_modulus,
            density,
            alpha,
            damping_ratio,
        })
    }

    /// Creates or updates an isotropic material with basic elastic constants.
    #[doc(alias = "CreateIsotropicMaterialProperties")]
    pub fn create_isotropic_material_properties(
        &self,
        name: &str,
        spec: &IsotropicMaterialSpec,
    ) -> Result<MaterialWriteOutcome> {
        self.query_material_write(
            "CreateIsotropicMaterialProperties",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::F64(spec.elasticity)),
                InvokeArg::In(ComValue::F64(spec.poisson)),
                InvokeArg::In(ComValue::F64(spec.shear_modulus)),
                InvokeArg::In(ComValue::F64(spec.density)),
                InvokeArg::In(ComValue::F64(spec.alpha)),
                InvokeArg::In(ComValue::F64(spec.damping_ratio)),
            ],
        )
    }

    /// Creates or updates an isotropic material with extended strength parameters.
    #[doc(alias = "CreateIsotropicMaterialPropertiesEx")]
    pub fn create_isotropic_material_properties_ex(
        &self,
        name: &str,
        spec: &IsotropicMaterialExSpec,
    ) -> Result<MaterialWriteOutcome> {
        self.query_material_write(
            "CreateIsotropicMaterialPropertiesEx",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::F64(spec.base.elasticity)),
                InvokeArg::In(ComValue::F64(spec.base.poisson)),
                InvokeArg::In(ComValue::F64(spec.base.shear_modulus)),
                InvokeArg::In(ComValue::F64(spec.base.density)),
                InvokeArg::In(ComValue::F64(spec.base.alpha)),
                InvokeArg::In(ComValue::F64(spec.base.damping_ratio)),
                InvokeArg::In(ComValue::F64(spec.fy)),
                InvokeArg::In(ComValue::F64(spec.fu)),
                InvokeArg::In(ComValue::F64(spec.ry)),
                InvokeArg::In(ComValue::F64(spec.rt)),
                InvokeArg::In(ComValue::F64(spec.fcu)),
            ],
        )
    }

    /// Creates or updates an isotropic steel material.
    #[doc(alias = "CreateIsotropicMaterialSteel")]
    pub fn create_isotropic_material_steel(
        &self,
        name: &str,
        spec: &SteelMaterialSpec,
    ) -> Result<MaterialWriteOutcome> {
        self.query_material_write(
            "CreateIsotropicMaterialSteel",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::F64(spec.base.elasticity)),
                InvokeArg::In(ComValue::F64(spec.base.poisson)),
                InvokeArg::In(ComValue::F64(spec.base.shear_modulus)),
                InvokeArg::In(ComValue::F64(spec.base.density)),
                InvokeArg::In(ComValue::F64(spec.base.alpha)),
                InvokeArg::In(ComValue::F64(spec.base.damping_ratio)),
                InvokeArg::In(ComValue::F64(spec.fu)),
                InvokeArg::In(ComValue::F64(spec.fy)),
                InvokeArg::In(ComValue::F64(spec.rt)),
                InvokeArg::In(ComValue::F64(spec.ry)),
                InvokeArg::In(ComValue::Bool(spec.is_physical)),
            ],
        )
    }

    /// Creates or updates an isotropic concrete material.
    #[doc(alias = "CreateIsotropicMaterialConcrete")]
    pub fn create_isotropic_material_concrete(
        &self,
        name: &str,
        spec: &ConcreteMaterialSpec,
    ) -> Result<MaterialWriteOutcome> {
        self.query_material_write(
            "CreateIsotropicMaterialConcrete",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::F64(spec.base.elasticity)),
                InvokeArg::In(ComValue::F64(spec.base.poisson)),
                InvokeArg::In(ComValue::F64(spec.base.shear_modulus)),
                InvokeArg::In(ComValue::F64(spec.base.density)),
                InvokeArg::In(ComValue::F64(spec.base.alpha)),
                InvokeArg::In(ComValue::F64(spec.base.damping_ratio)),
                InvokeArg::In(ComValue::F64(spec.fcu)),
                InvokeArg::In(ComValue::Bool(spec.is_physical)),
            ],
        )
    }

    /// Creates or updates an isotropic aluminum material.
    #[doc(alias = "CreateIsotropicMaterialAluminum")]
    pub fn create_isotropic_material_aluminum(
        &self,
        name: &str,
        spec: &PhysicalMaterialSpec,
    ) -> Result<MaterialWriteOutcome> {
        self.query_material_write(
            "CreateIsotropicMaterialAluminum",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::F64(spec.base.elasticity)),
                InvokeArg::In(ComValue::F64(spec.base.poisson)),
                InvokeArg::In(ComValue::F64(spec.base.shear_modulus)),
                InvokeArg::In(ComValue::F64(spec.base.density)),
                InvokeArg::In(ComValue::F64(spec.base.alpha)),
                InvokeArg::In(ComValue::F64(spec.base.damping_ratio)),
                InvokeArg::In(ComValue::Bool(spec.is_physical)),
            ],
        )
    }

    /// Creates or updates an isotropic timber material.
    #[doc(alias = "CreateIsotropicMaterialTimber")]
    pub fn create_isotropic_material_timber(
        &self,
        name: &str,
        spec: &PhysicalMaterialSpec,
    ) -> Result<MaterialWriteOutcome> {
        self.query_material_write(
            "CreateIsotropicMaterialTimber",
            &[
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::F64(spec.base.elasticity)),
                InvokeArg::In(ComValue::F64(spec.base.poisson)),
                InvokeArg::In(ComValue::F64(spec.base.shear_modulus)),
                InvokeArg::In(ComValue::F64(spec.base.density)),
                InvokeArg::In(ComValue::F64(spec.base.alpha)),
                InvokeArg::In(ComValue::F64(spec.base.damping_ratio)),
                InvokeArg::In(ComValue::Bool(spec.is_physical)),
            ],
        )
    }

    /// Sets the material classification type for isotropic material `material_name`.
    #[doc(alias = "SetTypeToIsotropicMaterial")]
    pub fn set_type_to_isotropic_material(
        &self,
        material_name: &str,
        material_type: IsotropicMaterialType,
    ) -> Result<()> {
        self.invoke_truthy(
            "SetTypeToIsotropicMaterial",
            &[
                InvokeArg::In(ComValue::String(material_name.to_string())),
                InvokeArg::In(ComValue::I32(material_type.as_code())),
            ],
        )
    }

    /// Returns the material classification type for isotropic material `material_name`.
    #[doc(alias = "GetTypeForIsotropicMaterial")]
    pub fn type_for_isotropic_material(
        &self,
        material_name: &str,
    ) -> Result<IsotropicMaterialType> {
        let res = self.inner.invoke(
            "GetTypeForIsotropicMaterial",
            &[
                InvokeArg::In(ComValue::String(material_name.to_string())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetTypeForIsotropicMaterial", 1)?;
        Ok(IsotropicMaterialType::from_code(
            outs[0].as_i32("GetTypeForIsotropicMaterial")?,
        ))
    }

    /// Returns the count of beams assigned isotropic material `material_name`.
    #[doc(alias = "GetIsotropicMaterialAssignedBeamCount")]
    pub fn isotropic_material_assigned_beam_count(&self, material_name: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetIsotropicMaterialAssignedBeamCount",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
        )
    }

    /// Returns the IDs of all beams assigned isotropic material `material_name`.
    #[doc(alias = "GetIsotropicMaterialAssignedBeamList")]
    pub fn isotropic_material_assigned_beams(&self, material_name: &str) -> Result<Vec<BeamId>> {
        self.query_count_backed_beam_list(
            "GetIsotropicMaterialAssignedBeamCount",
            "GetIsotropicMaterialAssignedBeamList",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
            true,
        )
    }

    /// Returns the count of plates assigned isotropic material `material_name`.
    #[doc(alias = "GetIsotropicMaterialAssignedPlateCount")]
    pub fn isotropic_material_assigned_plate_count(&self, material_name: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetIsotropicMaterialAssignedPlateCount",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
        )
    }

    /// Returns the IDs of all plates assigned isotropic material `material_name`.
    #[doc(alias = "GetIsotropicMaterialAssignedPlateList")]
    pub fn isotropic_material_assigned_plates(&self, material_name: &str) -> Result<Vec<PlateId>> {
        self.query_count_backed_i32_list(
            "GetIsotropicMaterialAssignedPlateCount",
            "GetIsotropicMaterialAssignedPlateList",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
            true,
        )
        .map(|ids| ids.into_iter().map(PlateId).collect())
    }

    /// Returns the count of solids assigned isotropic material `material_name`.
    #[doc(alias = "GetIsotropicMaterialAssignedSolidCount")]
    pub fn isotropic_material_assigned_solid_count(&self, material_name: &str) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetIsotropicMaterialAssignedSolidCount",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
        )
    }

    /// Returns the IDs of all solids assigned isotropic material `material_name`.
    #[doc(alias = "GetIsotropicMaterialAssignedSolidList")]
    pub fn isotropic_material_assigned_solids(&self, material_name: &str) -> Result<Vec<SolidId>> {
        self.query_count_backed_i32_list(
            "GetIsotropicMaterialAssignedSolidCount",
            "GetIsotropicMaterialAssignedSolidList",
            &[InvokeArg::In(ComValue::String(material_name.to_string()))],
            true,
        )
        .map(|ids| ids.into_iter().map(SolidId).collect())
    }
}

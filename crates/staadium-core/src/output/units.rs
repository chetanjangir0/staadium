//! Output unit queries on [`Output`].

use crate::error::Result;
use crate::helpers::query_unit_bstr;

use super::Output;

impl Output {
    /// Returns the output unit string for geometry dimensions (e.g. `"m"`, `"ft"`).
    #[doc(alias = "GetOutputUnitForDimension")]
    pub fn output_unit_for_dimension(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForDimension")
    }

    /// Returns the output unit string for section dimensions (e.g. `"mm"`, `"in"`).
    #[doc(alias = "GetOutputUnitForSectDimension")]
    pub fn output_unit_for_section_dimension(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForSectDimension")
    }

    /// Returns the output unit string for section areas (e.g. `"cm2"`, `"in2"`).
    #[doc(alias = "GetOutputUnitForSectArea")]
    pub fn output_unit_for_section_area(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForSectArea")
    }

    /// Returns the output unit string for section moments of inertia (e.g. `"cm4"`, `"in4"`).
    #[doc(alias = "GetOutputUnitForSectInertia")]
    pub fn output_unit_for_section_inertia(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForSectInertia")
    }

    /// Returns the output unit string for section moduli (e.g. `"cm3"`, `"in3"`).
    #[doc(alias = "GetOutputUnitForSectModulus")]
    pub fn output_unit_for_section_modulus(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForSectModulus")
    }

    /// Returns the output unit string for material density (e.g. `"kN/m3"`, `"kip/in3"`).
    #[doc(alias = "GetOutputUnitForDensity")]
    pub fn output_unit_for_density(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForDensity")
    }

    /// Returns the output unit string for nodal displacement (e.g. `"mm"`, `"in"`).
    #[doc(alias = "GetOutputUnitForDisplacement")]
    pub fn output_unit_for_displacement(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForDisplacement")
    }

    /// Returns the output unit string for nodal rotation (e.g. `"rad"`).
    #[doc(alias = "GetOutputUnitForRotation")]
    pub fn output_unit_for_rotation(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForRotation")
    }

    /// Returns the output unit string for forces (e.g. `"kN"`, `"kip"`).
    #[doc(alias = "GetOutputUnitForForce")]
    pub fn output_unit_for_force(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForForce")
    }

    /// Returns the output unit string for moments (e.g. `"kN-m"`, `"kip-ft"`).
    #[doc(alias = "GetOutputUnitForMoment")]
    pub fn output_unit_for_moment(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForMoment")
    }

    /// Returns the output unit string for distributed forces (e.g. `"kN/m"`, `"kip/ft"`).
    #[doc(alias = "GetOutputUnitForDistForce")]
    pub fn output_unit_for_distributed_force(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForDistForce")
    }

    /// Returns the output unit string for distributed moments (e.g. `"kN-m/m"`).
    #[doc(alias = "GetOutputUnitForDistMoment")]
    pub fn output_unit_for_distributed_moment(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForDistMoment")
    }

    /// Returns the output unit string for stresses (e.g. `"MPa"`, `"ksi"`).
    #[doc(alias = "GetOutputUnitForStress")]
    pub fn output_unit_for_stress(&self) -> Result<String> {
        query_unit_bstr(&*self.inner, "GetOutputUnitForStress")
    }
}

#[cfg(test)]
mod tests {
    use crate::error::Result;
    use crate::mock::MockObject;
    use crate::output::test_support::setup_staad_with_output;
    use crate::transport::{ComValue, InvokeResult};

    #[test]
    fn queries_all_output_units() -> Result<()> {
        let out_mock = MockObject::new("OSOutput");
        let cases = [
            ("GetOutputUnitForDimension", "m"),
            ("GetOutputUnitForSectDimension", "mm"),
            ("GetOutputUnitForSectArea", "cm2"),
            ("GetOutputUnitForSectInertia", "cm4"),
            ("GetOutputUnitForSectModulus", "cm3"),
            ("GetOutputUnitForDensity", "kN/m3"),
            ("GetOutputUnitForDisplacement", "mm"),
            ("GetOutputUnitForRotation", "rad"),
            ("GetOutputUnitForForce", "kN"),
            ("GetOutputUnitForMoment", "kN-m"),
            ("GetOutputUnitForDistForce", "kN/m"),
            ("GetOutputUnitForDistMoment", "kN-m/m"),
            ("GetOutputUnitForStress", "MPa"),
        ];
        for (method, unit) in cases {
            out_mock.push_response(
                method,
                Ok(InvokeResult {
                    return_value: ComValue::Empty,
                    out_values: vec![ComValue::String(unit.to_string())],
                }),
            )?;
        }

        let staad = setup_staad_with_output(&out_mock)?;
        let out = staad.output()?;
        assert_eq!(out.output_unit_for_dimension()?, "m");
        assert_eq!(out.output_unit_for_section_dimension()?, "mm");
        assert_eq!(out.output_unit_for_section_area()?, "cm2");
        assert_eq!(out.output_unit_for_section_inertia()?, "cm4");
        assert_eq!(out.output_unit_for_section_modulus()?, "cm3");
        assert_eq!(out.output_unit_for_density()?, "kN/m3");
        assert_eq!(out.output_unit_for_displacement()?, "mm");
        assert_eq!(out.output_unit_for_rotation()?, "rad");
        assert_eq!(out.output_unit_for_force()?, "kN");
        assert_eq!(out.output_unit_for_moment()?, "kN-m");
        assert_eq!(out.output_unit_for_distributed_force()?, "kN/m");
        assert_eq!(out.output_unit_for_distributed_moment()?, "kN-m/m");
        assert_eq!(out.output_unit_for_stress()?, "MPa");
        Ok(())
    }
}

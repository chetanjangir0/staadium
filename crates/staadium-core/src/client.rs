//! Root `OpenSTAAD` session client.

use std::marker::PhantomData;
use std::rc::Rc;

use crate::error::{Error, Result};
use crate::geometry::Geometry;
use crate::helpers::query_unit_bstr;
use crate::load::Load;
use crate::output::Output;
use crate::property::Property;
use crate::support::Support;
use crate::transport::{ComObject, ComTransport, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{AppVersion, BaseUnit, ForceUnit, LengthUnit};

/// Synchronous, thread-pinned (`!Send` / `!Sync`) handle to an `OpenSTAAD` session.
#[derive(Debug)]
pub struct Staadium {
    root: Rc<dyn ComObject>,
    // Pin to the thread/STA apartment that created this COM session.
    _not_send_sync: PhantomData<*const ()>,
}

impl Staadium {
    /// Connects to an already-running `STAAD.Pro` instance via the supplied [`ComTransport`].
    pub fn connect_with(transport: &dyn ComTransport) -> Result<Self> {
        let root = transport.connect_active()?;
        Ok(Self {
            root,
            _not_send_sync: PhantomData,
        })
    }

    /// Connects to or opens a `.std` model using the supplied [`ComTransport`].
    pub fn open_file_with(transport: &dyn ComTransport, windows_path: &str) -> Result<Self> {
        if windows_path.trim().is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "windows_path",
                reason: "model file path must not be empty".to_string(),
            });
        }
        let root = transport.open_file(windows_path)?;
        Ok(Self {
            root,
            _not_send_sync: PhantomData,
        })
    }

    /// Wraps an already-acquired root [`ComObject`].
    #[must_use]
    pub fn from_root_object(root: Rc<dyn ComObject>) -> Self {
        Self {
            root,
            _not_send_sync: PhantomData,
        }
    }

    /// Returns a reference to the underlying root [`ComObject`].
    #[must_use]
    pub fn root_object(&self) -> &Rc<dyn ComObject> {
        &self.root
    }

    /// Returns the `OpenSTAAD` `Geometry` sub-object wrapper (`staad.Geometry`).
    #[doc(alias = "Geometry")]
    pub fn geometry(&self) -> Result<Geometry> {
        let obj = self
            .root
            .get_property("Geometry")?
            .into_object("Geometry")?;
        Ok(Geometry::new(obj))
    }

    /// Returns the `OpenSTAAD` `Load` sub-object wrapper (`staad.Load`).
    #[doc(alias = "Load")]
    pub fn load(&self) -> Result<Load> {
        let obj = self.root.get_property("Load")?.into_object("Load")?;
        Ok(Load::new(obj))
    }

    /// Returns the `OpenSTAAD` `Output` sub-object wrapper (`staad.Output`).
    #[doc(alias = "Output")]
    pub fn output(&self) -> Result<Output> {
        let obj = self.root.get_property("Output")?.into_object("Output")?;
        Ok(Output::new(obj))
    }

    /// Returns the `OpenSTAAD` `Property` sub-object wrapper (`staad.Property`).
    #[doc(alias = "Property")]
    pub fn property(&self) -> Result<Property> {
        let obj = self
            .root
            .get_property("Property")?
            .into_object("Property")?;
        Ok(Property::new(obj))
    }

    /// Returns the `OpenSTAAD` `Support` sub-object wrapper (`staad.Support`).
    #[doc(alias = "Support")]
    pub fn support(&self) -> Result<Support> {
        let obj = self.root.get_property("Support")?.into_object("Support")?;
        Ok(Support::new(obj))
    }

    /// Returns the active input force unit for the open model.
    #[doc(alias = "GetInputUnitForForce")]
    pub fn input_unit_for_force(&self) -> Result<ForceUnit> {
        let symbol = query_unit_bstr(&*self.root, "GetInputUnitForForce")?;
        Ok(ForceUnit::from_symbol(&symbol))
    }

    /// Returns the active input length unit for the open model.
    #[doc(alias = "GetInputUnitForLength")]
    pub fn input_unit_for_length(&self) -> Result<LengthUnit> {
        let symbol = query_unit_bstr(&*self.root, "GetInputUnitForLength")?;
        Ok(LengthUnit::from_symbol(&symbol))
    }

    /// Opens the specified `.std` file in the connected `STAAD.Pro` session.
    #[doc(alias = "OpenSTAADFile")]
    pub fn open_staad_file(&self, windows_path: &str) -> Result<()> {
        if windows_path.trim().is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "windows_path",
                reason: "model file path must not be empty".to_string(),
            });
        }
        self.root.invoke(
            "OpenSTAADFile",
            &[InvokeArg::In(ComValue::String(windows_path.to_string()))],
        )?;
        Ok(())
    }

    /// Closes the currently open `.std` file in `STAAD.Pro`.
    #[doc(alias = "CloseSTAADFile")]
    pub fn close_staad_file(&self) -> Result<()> {
        self.root.invoke("CloseSTAADFile", &[])?;
        Ok(())
    }

    /// Returns the running `STAAD.Pro` application version quadruple.
    #[doc(alias = "GetApplicationVersion")]
    pub fn application_version(&self) -> Result<AppVersion> {
        let res = self.root.invoke(
            "GetApplicationVersion",
            &[
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        let (_, outs) = res.into_out_values("GetApplicationVersion", 4)?;
        Ok(AppVersion {
            major_a: outs[0].as_i32("GetApplicationVersion")?,
            major_b: outs[1].as_i32("GetApplicationVersion")?,
            minor: outs[2].as_i32("GetApplicationVersion")?,
            build: outs[3].as_i32("GetApplicationVersion")?,
        })
    }

    /// Retrieves the path or file name of the currently open `.std` model.
    #[doc(alias = "GetSTAADFile")]
    pub fn staad_file(&self, full_path: bool) -> Result<String> {
        let res = self.root.invoke(
            "GetSTAADFile",
            &[
                InvokeArg::OutScalar(ScalarOutKind::String),
                InvokeArg::In(ComValue::Bool(full_path)),
            ],
        )?;
        let (_, mut outs) = res.into_out_values("GetSTAADFile", 1)?;
        outs.remove(0).into_string("GetSTAADFile")
    }

    /// Retrieves the folder path of the currently open `.std` model.
    #[doc(alias = "GetSTAADFileFolder")]
    pub fn staad_file_folder(&self) -> Result<String> {
        let res = self.root.invoke(
            "GetSTAADFileFolder",
            &[InvokeArg::OutScalar(ScalarOutKind::String)],
        )?;
        let (_, mut outs) = res.into_out_values("GetSTAADFileFolder", 1)?;
        outs.remove(0).into_string("GetSTAADFileFolder")
    }

    /// Returns the base unit system (`English` or `Metric`) of the active model.
    #[doc(alias = "GetBaseUnit")]
    pub fn base_unit(&self) -> Result<BaseUnit> {
        let res = self.root.invoke("GetBaseUnit", &[])?;
        let code = res.return_value.as_i32("GetBaseUnit")?;
        match code {
            1 => Ok(BaseUnit::English),
            2 => Ok(BaseUnit::Metric),
            other if other < 0 => Err(Error::from_openstaad_code(other)),
            other => Err(Error::TypeMismatch {
                operation: "GetBaseUnit",
                expected: "1 (English) or 2 (Metric)",
                actual: other.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

    #[test]
    fn connect_and_query_root_metadata() -> Result<()> {
        let root = MockObject::new("OSRoot");
        root.push_response(
            "GetApplicationVersion",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![
                    ComValue::I32(26),
                    ComValue::I32(0),
                    ComValue::I32(1),
                    ComValue::I32(491),
                ],
            }),
        )?;
        root.push_response(
            "GetSTAADFile",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String(r"C:\Models\frame.std".to_string())],
            }),
        )?;
        root.push_response(
            "GetBaseUnit",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        root.push_response(
            "GetInputUnitForForce",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String("kN".to_string())],
            }),
        )?;
        root.push_response(
            "GetInputUnitForLength",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String("m".to_string())],
            }),
        )?;

        let transport = MockTransport::with_root(Rc::clone(&root));
        let staad = Staadium::connect_with(&transport)?;

        let ver = staad.application_version()?;
        assert_eq!(ver.to_string(), "26.0.1.491");
        assert_eq!(staad.staad_file(true)?, r"C:\Models\frame.std");
        assert_eq!(staad.base_unit()?, BaseUnit::Metric);
        assert_eq!(staad.input_unit_for_force()?, ForceUnit::KiloNewton);
        assert_eq!(staad.input_unit_for_length()?, LengthUnit::Meter);
        Ok(())
    }

    #[test]
    fn rejects_empty_file_path_before_com_call() -> Result<()> {
        let transport = MockTransport::with_root(MockObject::new("OSRoot"));
        let err = Staadium::open_file_with(&transport, "   ");
        assert!(matches!(
            err,
            Err(Error::InvalidArgument {
                parameter: "windows_path",
                ..
            })
        ));
        assert_eq!(transport.opened_files()?, Vec::<String>::new());
        Ok(())
    }
}

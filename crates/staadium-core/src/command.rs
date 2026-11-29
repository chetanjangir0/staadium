//! `OpenSTAAD` `Command` automation wrapper (analysis & design command blocks).

use std::rc::Rc;

use crate::error::Result;
use crate::helpers::check_optional_status;
use crate::transport::{ComObject, ComValue, InvokeArg};
use crate::types::PrintOption;

/// Wrapper around `OpenSTAAD`'s `Command` COM sub-object (`staad.Command`).
#[derive(Debug, Clone)]
pub struct Command {
    inner: Rc<dyn ComObject>,
}

impl Command {
    /// Creates a [`Command`] wrapper from an acquired `Command` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Adds a standard `PERFORM ANALYSIS` command with `print_option`.
    #[doc(alias = "PerformAnalysis")]
    pub fn perform_analysis(&self, print_option: PrintOption) -> Result<()> {
        let res = self.inner.invoke(
            "PerformAnalysis",
            &[InvokeArg::In(ComValue::I32(print_option.as_code()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a `PERFORM ANALYSIS` P-Delta non-convergent command.
    #[doc(alias = "PerformPDeltaAnalysisNoConverge")]
    pub fn perform_p_delta_analysis_no_converge(
        &self,
        iterations: i32,
        print_option: PrintOption,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "PerformPDeltaAnalysisNoConverge",
            &[
                InvokeArg::In(ComValue::I32(iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a `PERFORM CABLE ANALYSIS` command.
    #[doc(alias = "PerformCableAnalysis")]
    pub fn perform_cable_analysis(&self, iterations: i32, print_option: PrintOption) -> Result<()> {
        let res = self.inner.invoke(
            "PerformCableAnalysis",
            &[
                InvokeArg::In(ComValue::I32(iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a `PERFORM BUCKLING ANALYSIS` command.
    #[doc(alias = "PerformBucklingAnalysis")]
    pub fn perform_buckling_analysis(
        &self,
        max_iterations: i32,
        print_option: PrintOption,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "PerformBucklingAnalysis",
            &[
                InvokeArg::In(ComValue::I32(max_iterations)),
                InvokeArg::In(ComValue::I32(print_option.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Deletes all analysis commands from the active model.
    #[doc(alias = "DeleteAllAnalysisCommands")]
    pub fn delete_all_analysis_commands(&self) -> Result<()> {
        let res = self.inner.invoke("DeleteAllAnalysisCommands", &[])?;
        check_optional_status(&res.return_value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

    #[test]
    fn invokes_analysis_commands() -> Result<()> {
        let cmd_mock = MockObject::new("OSCommand");
        cmd_mock.push_response(
            "PerformAnalysis",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;
        cmd_mock.push_response(
            "DeleteAllAnalysisCommands",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            }),
        )?;

        let root = MockObject::new("OSRoot");
        root.set_property(
            "Command",
            Ok(ComValue::Object(Rc::clone(&cmd_mock) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        let staad = Staadium::connect_with(&transport)?;
        let cmd = staad.command()?;

        cmd.perform_analysis(PrintOption::StaticsCheck)?;
        cmd.delete_all_analysis_commands()?;
        assert_eq!(cmd_mock.calls()?.len(), 2);
        Ok(())
    }
}

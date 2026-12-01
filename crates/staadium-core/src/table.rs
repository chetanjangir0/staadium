//! `OpenSTAAD` `Table` automation wrapper (`staad.Table`).

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{check_optional_status, checked_i32_len, query_count, query_count_with_args};
use crate::transport::{ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{ReportId, RgbColor, TableHorizontalAlignment, TableId, TableVerticalAlignment};

/// Wrapper around `OpenSTAAD`'s `Table` COM sub-object (`staad.Table`).
#[derive(Debug, Clone)]
pub struct Table {
    inner: Rc<dyn ComObject>,
}

impl Table {
    /// Creates a [`Table`] wrapper from an acquired `Table` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Creates a report with `title` and returns its [`ReportId`].
    #[doc(alias = "CreateReport")]
    pub fn create_report(&self, title: &str) -> Result<ReportId> {
        let res = self.inner.invoke(
            "CreateReport",
            &[InvokeArg::In(ComValue::String(title.to_string()))],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateReport")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(ReportId(id))
    }

    /// Saves the specified report along with all its tables.
    #[doc(alias = "SaveReport")]
    pub fn save_report(&self, report: impl Into<ReportId>) -> Result<()> {
        let res = self.inner.invoke(
            "SaveReport",
            &[InvokeArg::In(ComValue::I32(report.into().get()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Saves all created reports.
    #[doc(alias = "SaveReportAll")]
    pub fn save_report_all(&self) -> Result<()> {
        let res = self.inner.invoke("SaveReportAll", &[])?;
        check_optional_status(&res.return_value)
    }

    /// Returns the number of reports created in the active model.
    #[doc(alias = "GetReportCount")]
    pub fn report_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetReportCount")
    }

    /// Deletes an existing report (`DeleteReport`).
    #[doc(alias = "DeleteReport")]
    pub fn delete_report(&self, report: impl Into<ReportId>) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteReport",
            &[InvokeArg::In(ComValue::I32(report.into().get()))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Adds a table with `name` and `(row_count, col_count)` dimensions to `report`,
    /// returning its [`TableId`].
    #[doc(alias = "AddTable")]
    pub fn add_table(
        &self,
        report: impl Into<ReportId>,
        name: &str,
        row_count: usize,
        col_count: usize,
    ) -> Result<TableId> {
        let rows = checked_i32_len(row_count, "row_count")?;
        let cols = checked_i32_len(col_count, "col_count")?;
        let res = self.inner.invoke(
            "AddTable",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::String(name.to_string())),
                InvokeArg::In(ComValue::I32(rows)),
                InvokeArg::In(ComValue::I32(cols)),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("AddTable")?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(TableId(id))
    }

    /// Renames an existing `table` inside `report`.
    #[doc(alias = "RenameTable")]
    pub fn rename_table(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        name: &str,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "RenameTable",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::String(name.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Deletes an existing `table` from `report`.
    #[doc(alias = "DeleteTable")]
    pub fn delete_table(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteTable",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Resizes an existing `table` in `report` to `(row_count, col_count)`.
    #[doc(alias = "ResizeTable")]
    pub fn resize_table(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row_count: usize,
        col_count: usize,
    ) -> Result<()> {
        let rows = checked_i32_len(row_count, "row_count")?;
        let cols = checked_i32_len(col_count, "col_count")?;
        let res = self.inner.invoke(
            "ResizeTable",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(rows)),
                InvokeArg::In(ComValue::I32(cols)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Saves a specific `table` inside `report`.
    #[doc(alias = "SaveTable")]
    pub fn save_table(&self, report: impl Into<ReportId>, table: impl Into<TableId>) -> Result<()> {
        let res = self.inner.invoke(
            "SaveTable",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the number of tables in `report`.
    #[doc(alias = "GetTableCount")]
    pub fn table_count(&self, report: impl Into<ReportId>) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetTableCount",
            &[InvokeArg::In(ComValue::I32(report.into().get()))],
        )
    }

    /// Sets the string `value` of cell `(row, col)` (1-based) in `table`.
    #[doc(alias = "SetCellValue")]
    pub fn set_cell_value(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
        value: &str,
    ) -> Result<()> {
        let row_i32 = checked_i32_len(row, "row")?;
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "SetCellValue",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::In(ComValue::String(value.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Returns the string value of cell `(row, col)` (1-based) in `table`.
    #[doc(alias = "GetCellValue")]
    pub fn cell_value(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
    ) -> Result<String> {
        let row_i32 = checked_i32_len(row, "row")?;
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "GetCellValue",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::OutScalar(ScalarOutKind::String),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetCellValue", 1)?;
        match outs.remove(0) {
            ComValue::Empty => Ok(String::new()),
            other => other.into_string("GetCellValue"),
        }
    }

    /// Sets the `header` text for 1-based column `col` in `table`.
    #[doc(alias = "SetColumnHeader")]
    pub fn set_column_header(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        col: usize,
        header: &str,
    ) -> Result<()> {
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "SetColumnHeader",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::In(ComValue::String(header.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the `unit` label for 1-based column `col` in `table`.
    #[doc(alias = "SetColumnUnitString")]
    pub fn set_column_unit_string(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        col: usize,
        unit: &str,
    ) -> Result<()> {
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "SetColumnUnitString",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::In(ComValue::String(unit.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the `header` text for 1-based row `row` in `table`.
    #[doc(alias = "SetRowHeader")]
    pub fn set_row_header(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        header: &str,
    ) -> Result<()> {
        let row_i32 = checked_i32_len(row, "row")?;
        let res = self.inner.invoke(
            "SetRowHeader",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::String(header.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the RGB text color of cell `(row, col)` (1-based) in `table`.
    #[doc(alias = "SetCellTextColor")]
    pub fn set_cell_text_color(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
        color: RgbColor,
    ) -> Result<()> {
        let row_i32 = checked_i32_len(row, "row")?;
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "SetCellTextColor",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::In(ComValue::I32(i32::from(color.red))),
                InvokeArg::In(ComValue::I32(i32::from(color.green))),
                InvokeArg::In(ComValue::I32(i32::from(color.blue))),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Marks the text of cell `(row, col)` (1-based) in `table` as bold.
    #[doc(alias = "SetCellTextBold")]
    pub fn set_cell_text_bold(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
    ) -> Result<()> {
        self.invoke_cell_action("SetCellTextBold", report.into(), table.into(), row, col)
    }

    /// Marks the text of cell `(row, col)` (1-based) in `table` as italic.
    #[doc(alias = "SetCellTextItalic")]
    pub fn set_cell_text_italic(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
    ) -> Result<()> {
        self.invoke_cell_action("SetCellTextItalic", report.into(), table.into(), row, col)
    }

    /// Underlines the text of cell `(row, col)` (1-based) in `table`.
    #[doc(alias = "SetCellTextUnderline")]
    pub fn set_cell_text_underline(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
    ) -> Result<()> {
        self.invoke_cell_action(
            "SetCellTextUnderline",
            report.into(),
            table.into(),
            row,
            col,
        )
    }

    /// Sets the horizontal alignment of cell `(row, col)` (1-based) in `table`.
    #[doc(alias = "SetCellTextHorzAlignment")]
    pub fn set_cell_text_horz_alignment(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
        alignment: TableHorizontalAlignment,
    ) -> Result<()> {
        let row_i32 = checked_i32_len(row, "row")?;
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "SetCellTextHorzAlignment",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::In(ComValue::I32(alignment.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the vertical alignment of cell `(row, col)` (1-based) in `table`.
    #[doc(alias = "SetCellTextVertAlignment")]
    pub fn set_cell_text_vert_alignment(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
        alignment: TableVerticalAlignment,
    ) -> Result<()> {
        let row_i32 = checked_i32_len(row, "row")?;
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "SetCellTextVertAlignment",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::In(ComValue::I32(alignment.as_code())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the font point `size` of cell `(row, col)` (1-based) in `table`.
    #[doc(alias = "SetCellTextSize")]
    pub fn set_cell_text_size(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        row: usize,
        col: usize,
        size: f64,
    ) -> Result<()> {
        let row_i32 = checked_i32_len(row, "row")?;
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            "SetCellTextSize",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::I32(col_i32)),
                InvokeArg::In(ComValue::F64(size)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Sets the font point `size` for all cells in `table`.
    #[doc(alias = "SetCellTextSizeAll")]
    pub fn set_cell_text_size_all(
        &self,
        report: impl Into<ReportId>,
        table: impl Into<TableId>,
        size: f64,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetCellTextSizeAll",
            &[
                InvokeArg::In(ComValue::I32(report.into().get())),
                InvokeArg::In(ComValue::I32(table.into().get())),
                InvokeArg::In(ComValue::F64(size)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    fn invoke_cell_action(
        &self,
        method: &'static str,
        report: ReportId,
        table: TableId,
        row: usize,
        col: usize,
    ) -> Result<()> {
        let row_i32 = checked_i32_len(row, "row")?;
        let col_i32 = checked_i32_len(col, "col")?;
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32(report.get())),
                InvokeArg::In(ComValue::I32(table.get())),
                InvokeArg::In(ComValue::I32(row_i32)),
                InvokeArg::In(ComValue::I32(col_i32)),
            ],
        )?;
        check_optional_status(&res.return_value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

    fn ok_empty() -> InvokeResult {
        InvokeResult {
            return_value: ComValue::Empty,
            out_values: Vec::new(),
        }
    }

    fn ok_i32(value: i32) -> InvokeResult {
        InvokeResult {
            return_value: ComValue::I32(value),
            out_values: Vec::new(),
        }
    }

    #[test]
    fn report_and_table_lifecycle() -> Result<()> {
        let root = MockObject::new("OSRoot");
        let table = MockObject::new("OSTable");

        table.push_response("CreateReport", Ok(ok_i32(1)))?;
        table.push_response("GetReportCount", Ok(ok_i32(1)))?;
        table.push_response("AddTable", Ok(ok_i32(2)))?;
        table.push_response("GetTableCount", Ok(ok_i32(1)))?;
        table.push_response("RenameTable", Ok(ok_empty()))?;
        table.push_response("ResizeTable", Ok(ok_empty()))?;
        table.push_response("SaveTable", Ok(ok_empty()))?;
        table.push_response("SaveReport", Ok(ok_empty()))?;
        table.push_response("SaveReportAll", Ok(ok_empty()))?;
        table.push_response("DeleteTable", Ok(ok_empty()))?;
        table.push_response("DeleteReport", Ok(ok_empty()))?;

        root.set_property("Table", Ok(ComValue::Object(Rc::clone(&table) as _)))?;
        let staad = Staadium::connect_with(&MockTransport::with_root(root))?;
        let tbl = staad.table()?;

        let report_id = tbl.create_report("Summary")?;
        assert_eq!(report_id, ReportId(1));
        assert_eq!(tbl.report_count()?, 1);

        let table_id = tbl.add_table(report_id, "Reactions", 10, 5)?;
        assert_eq!(table_id, TableId(2));
        assert_eq!(tbl.table_count(report_id)?, 1);

        tbl.rename_table(report_id, table_id, "Support Reactions")?;
        tbl.resize_table(report_id, table_id, 12, 6)?;
        tbl.save_table(report_id, table_id)?;
        tbl.save_report(report_id)?;
        tbl.save_report_all()?;
        tbl.delete_table(report_id, table_id)?;
        tbl.delete_report(report_id)?;

        let recorded = table.calls()?;
        assert_eq!(recorded.len(), 11);
        assert!(matches!(
            recorded[2].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::String(name)),
                InvokeArg::In(ComValue::I32(10)),
                InvokeArg::In(ComValue::I32(5)),
            ]) if name == "Reactions"
        ));
        Ok(())
    }

    #[test]
    fn cell_values_headers_and_formatting() -> Result<()> {
        let table = MockObject::new("OSTable");
        table.push_response("SetColumnHeader", Ok(ok_empty()))?;
        table.push_response("SetColumnUnitString", Ok(ok_empty()))?;
        table.push_response("SetRowHeader", Ok(ok_empty()))?;
        table.push_response("SetCellValue", Ok(ok_empty()))?;
        table.push_response(
            "GetCellValue",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::String("125.4".to_string())],
            }),
        )?;
        table.push_response(
            "GetCellValue",
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![ComValue::Empty],
            }),
        )?;
        table.push_response("SetCellTextColor", Ok(ok_empty()))?;
        table.push_response("SetCellTextBold", Ok(ok_empty()))?;
        table.push_response("SetCellTextItalic", Ok(ok_empty()))?;
        table.push_response("SetCellTextUnderline", Ok(ok_empty()))?;
        table.push_response("SetCellTextHorzAlignment", Ok(ok_empty()))?;
        table.push_response("SetCellTextVertAlignment", Ok(ok_empty()))?;
        table.push_response("SetCellTextSize", Ok(ok_empty()))?;
        table.push_response("SetCellTextSizeAll", Ok(ok_empty()))?;

        let tbl = Table::new(Rc::clone(&table) as _);
        let report = ReportId(1);
        let tid = TableId(1);

        tbl.set_column_header(report, tid, 1, "Node")?;
        tbl.set_column_unit_string(report, tid, 2, "kN")?;
        tbl.set_row_header(report, tid, 1, "Row 1")?;
        tbl.set_cell_value(report, tid, 1, 2, "125.4")?;
        assert_eq!(tbl.cell_value(report, tid, 1, 2)?, "125.4");
        assert_eq!(tbl.cell_value(report, tid, 2, 2)?, "");

        tbl.set_cell_text_color(report, tid, 1, 2, RgbColor::new(240, 10, 0))?;
        tbl.set_cell_text_bold(report, tid, 1, 2)?;
        tbl.set_cell_text_italic(report, tid, 1, 2)?;
        tbl.set_cell_text_underline(report, tid, 1, 2)?;
        tbl.set_cell_text_horz_alignment(report, tid, 1, 2, TableHorizontalAlignment::Right)?;
        tbl.set_cell_text_vert_alignment(report, tid, 1, 2, TableVerticalAlignment::Center)?;
        tbl.set_cell_text_size(report, tid, 1, 2, 12.25)?;
        tbl.set_cell_text_size_all(report, tid, 10.0)?;

        let recorded = table.calls()?;
        assert_eq!(recorded.len(), 14);
        assert!(matches!(
            recorded[6].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(2)),
                InvokeArg::In(ComValue::I32(240)),
                InvokeArg::In(ComValue::I32(10)),
                InvokeArg::In(ComValue::I32(0)),
            ])
        ));
        assert!(matches!(
            recorded[10].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(2)),
                InvokeArg::In(ComValue::I32(2)),
            ])
        ));
        assert!(matches!(
            recorded[11].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(2)),
                InvokeArg::In(ComValue::I32(4)),
            ])
        ));
        assert!(matches!(
            recorded[12].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::I32(2)),
                InvokeArg::In(ComValue::F64(size)),
            ]) if (*size - 12.25).abs() < f64::EPSILON
        ));
        Ok(())
    }

    #[test]
    fn rejects_non_positive_report_and_table_ids_and_overflow_indices() -> Result<()> {
        let table = MockObject::new("OSTable");
        table.push_response("CreateReport", Ok(ok_i32(0)))?;
        table.push_response("AddTable", Ok(ok_i32(-1)))?;

        let tbl = Table::new(Rc::clone(&table) as _);
        assert!(tbl.create_report("Empty").is_err());
        assert!(tbl.add_table(1, "Bad", 2, 2).is_err());

        let overflow = (i32::MAX as usize).saturating_add(1);
        assert!(matches!(
            tbl.set_cell_value(1, 1, overflow, 1, "x"),
            Err(Error::InvalidArgument {
                parameter: "row",
                ..
            })
        ));
        Ok(())
    }
}

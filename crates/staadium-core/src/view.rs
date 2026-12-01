//! `OpenSTAAD` `View` automation wrapper (`staad.View`).

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{
    check_com_bool_return, check_optional_status, check_truthy_status, checked_i32_len, query_count,
};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamAnnotationType, BeamAnnotationValue, BeamId, ConnectedEntityKind, DesignResultDisplay,
    DiagramMode, EntityKind, GlobalAxis, InterfaceMode, MissingAttribute, NodeAnnotationMode,
    NodeId, ParametricSurfaceId, PixelSize, PlateId, ReactionAnnotationMode, ScaleType,
    SectionPlane, SelectionViewTarget, SolidId, ViewExportFormat, ViewLabel, ViewOpenOutcome,
    ViewSectionPage, ViewStressContour, ViewSubPage, ViewUnitKind, ViewWriteOutcome, WindowId,
};

/// Wrapper around `OpenSTAAD`'s `View` COM sub-object (`staad.View`).
///
/// Methods map 1-to-1 to the underlying `OpenSTAAD` `View` COM methods without hidden
/// `RefreshView`, `ZoomExtentsMainView`, or `ClearMemberSelection` side effects.
#[derive(Debug, Clone)]
pub struct View {
    inner: Rc<dyn ComObject>,
}

impl View {
    /// Creates a [`View`] wrapper from an acquired `View` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    // -------------------------------------------------------------------------
    // Refresh, Visibility & View Orientation
    // -------------------------------------------------------------------------

    /// Refreshes the active `STAAD.Pro` graphics window.
    #[doc(alias = "RefreshView")]
    pub fn refresh_view(&self) -> Result<()> {
        self.invoke_unit("RefreshView", &[])
    }

    /// Shows all structural members in the active view.
    #[doc(alias = "ShowAllMembers")]
    pub fn show_all_members(&self) -> Result<()> {
        self.invoke_unit("ShowAllMembers", &[])
    }

    /// Hides all structural members in the active view.
    #[doc(alias = "HideAllMembers")]
    pub fn hide_all_members(&self) -> Result<()> {
        self.invoke_unit("HideAllMembers", &[])
    }

    /// Zooms the main `STAAD.Pro` view to fit all visible entities.
    #[doc(alias = "ZoomExtentsMainView")]
    pub fn zoom_extents_main_view(&self) -> Result<()> {
        self.invoke_unit("ZoomExtentsMainView", &[])
    }

    /// Shows the specified `beam` in the active view.
    #[doc(alias = "ShowMember")]
    pub fn show_member(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_unit(
            "ShowMember",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Shows only the specified `beams` in the active view.
    #[doc(alias = "ShowMembers")]
    pub fn show_members(&self, beams: &[BeamId]) -> Result<()> {
        self.invoke_beam_slice("ShowMembers", beams)
    }

    /// Hides the specified `beam` in the active view.
    #[doc(alias = "HideMember")]
    pub fn hide_member(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_unit(
            "HideMember",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Hides the specified `beams` in the active view.
    #[doc(alias = "HideMembers")]
    pub fn hide_members(&self, beams: &[BeamId]) -> Result<()> {
        self.invoke_beam_slice("HideMembers", beams)
    }

    /// Hides the specified `plate` in the active view.
    #[doc(alias = "HidePlate")]
    pub fn hide_plate(&self, plate: impl Into<PlateId>) -> Result<()> {
        self.invoke_unit(
            "HidePlate",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Hides the specified `solid` in the active view.
    #[doc(alias = "HideSolid")]
    pub fn hide_solid(&self, solid: impl Into<SolidId>) -> Result<()> {
        self.invoke_unit(
            "HideSolid",
            &[InvokeArg::In(ComValue::I32(solid.into().get()))],
        )
    }

    /// Hides the specified parametric `surface` in the active view.
    #[doc(alias = "HideSurface")]
    pub fn hide_surface(&self, surface: impl Into<ParametricSurfaceId>) -> Result<()> {
        self.invoke_unit(
            "HideSurface",
            &[InvokeArg::In(ComValue::I32(surface.into().get()))],
        )
    }

    /// Hides the specified entity (beam, plate, solid, or surface) by its numeric `entity_id`.
    #[doc(alias = "HideEntity")]
    pub fn hide_entity(&self, entity_id: i32) -> Result<()> {
        self.invoke_unit("HideEntity", &[InvokeArg::In(ComValue::I32(entity_id))])
    }

    /// Sets the active view camera to the back orientation.
    #[doc(alias = "ShowBack")]
    pub fn show_back(&self) -> Result<()> {
        self.invoke_unit("ShowBack", &[])
    }

    /// Sets the active view camera to the bottom orientation.
    #[doc(alias = "ShowBottom")]
    pub fn show_bottom(&self) -> Result<()> {
        self.invoke_unit("ShowBottom", &[])
    }

    /// Sets the active view camera to the front orientation.
    #[doc(alias = "ShowFront")]
    pub fn show_front(&self) -> Result<()> {
        self.invoke_unit("ShowFront", &[])
    }

    /// Sets the active view camera to the isometric orientation.
    #[doc(alias = "ShowIsometric")]
    pub fn show_isometric(&self) -> Result<()> {
        self.invoke_unit("ShowIsometric", &[])
    }

    /// Sets the active view camera to the left orientation.
    #[doc(alias = "ShowLeft")]
    pub fn show_left(&self) -> Result<()> {
        self.invoke_unit("ShowLeft", &[])
    }

    /// Sets the active view camera to the plan (top) orientation.
    #[doc(alias = "ShowPlan")]
    pub fn show_plan(&self) -> Result<()> {
        self.invoke_unit("ShowPlan", &[])
    }

    /// Sets the active view camera to the right orientation.
    #[doc(alias = "ShowRight")]
    pub fn show_right(&self) -> Result<()> {
        self.invoke_unit("ShowRight", &[])
    }

    /// Spins the active view camera left by `degrees`.
    #[doc(alias = "SpinLeft")]
    pub fn spin_left(&self, degrees: f64) -> Result<()> {
        self.invoke_unit("SpinLeft", &[InvokeArg::In(ComValue::F64(degrees))])
    }

    /// Spins the active view camera right by `degrees`.
    #[doc(alias = "SpinRight")]
    pub fn spin_right(&self, degrees: f64) -> Result<()> {
        self.invoke_unit("SpinRight", &[InvokeArg::In(ComValue::F64(degrees))])
    }

    /// Rotates the structure up about the global X-axis by `degrees`.
    #[doc(alias = "RotateUp")]
    pub fn rotate_up(&self, degrees: f64) -> Result<()> {
        self.invoke_unit("RotateUp", &[InvokeArg::In(ComValue::F64(degrees))])
    }

    /// Rotates the structure down about the global X-axis by `degrees`.
    #[doc(alias = "RotateDown")]
    pub fn rotate_down(&self, degrees: f64) -> Result<()> {
        self.invoke_unit("RotateDown", &[InvokeArg::In(ComValue::F64(degrees))])
    }

    /// Rotates the structure left about the global Y-axis by `degrees`.
    #[doc(alias = "RotateLeft")]
    pub fn rotate_left(&self, degrees: f64) -> Result<()> {
        self.invoke_unit("RotateLeft", &[InvokeArg::In(ComValue::F64(degrees))])
    }

    /// Rotates the structure right about the global Y-axis by `degrees`.
    #[doc(alias = "RotateRight")]
    pub fn rotate_right(&self, degrees: f64) -> Result<()> {
        self.invoke_unit("RotateRight", &[InvokeArg::In(ComValue::F64(degrees))])
    }

    /// Zooms to display all objects in the active view.
    #[doc(alias = "ZoomAll")]
    pub fn zoom_all(&self) -> Result<()> {
        self.invoke_unit("ZoomAll", &[])
    }

    /// Cuts a section view on `plane` between `min_val` and `max_val`.
    #[doc(alias = "SetSectionView")]
    pub fn set_section_view(&self, plane: SectionPlane, min_val: f64, max_val: f64) -> Result<()> {
        self.invoke_unit(
            "SetSectionView",
            &[
                InvokeArg::In(ComValue::I32(plane.as_code())),
                InvokeArg::In(ComValue::F64(min_val)),
                InvokeArg::In(ComValue::F64(max_val)),
            ],
        )
    }

    // -------------------------------------------------------------------------
    // Window Management & Sizing
    // -------------------------------------------------------------------------

    /// Returns the desktop/client area width and height in pixels (`GetApplicationDesktopSize`).
    #[doc(alias = "GetApplicationDesktopSize")]
    pub fn application_desktop_size(&self) -> Result<PixelSize> {
        let res = self.inner.invoke(
            "GetApplicationDesktopSize",
            &[
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_com_bool_return(&res.return_value, "GetApplicationDesktopSize")?;
        let (_, outs) = res.into_out_values("GetApplicationDesktopSize", 2)?;
        Ok(PixelSize::new(
            outs[0].as_i32("GetApplicationDesktopSize")?,
            outs[1].as_i32("GetApplicationDesktopSize")?,
        ))
    }

    /// Sets the `STAAD.Pro` application window position `(x_top, y_top)` and size `(width, height)`.
    #[doc(alias = "SetWindowPosition")]
    pub fn set_window_position(
        &self,
        x_top: i32,
        y_top: i32,
        width: i32,
        height: i32,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetWindowPosition",
            &[
                InvokeArg::In(ComValue::I32(x_top)),
                InvokeArg::In(ComValue::I32(y_top)),
                InvokeArg::In(ComValue::I32(width)),
                InvokeArg::In(ComValue::I32(height)),
            ],
        )?;
        check_com_bool_return(&res.return_value, "SetWindowPosition")
    }

    /// Returns the number of open graphic and table windows (`GetWindowCount`).
    #[doc(alias = "GetWindowCount")]
    pub fn window_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetWindowCount")
    }

    /// Returns the title of the 1-based `window`, or `None` if no matching window exists.
    #[doc(alias = "GetWindowTitle")]
    pub fn window_title(&self, window: impl Into<WindowId>) -> Result<Option<String>> {
        let res = self.inner.invoke(
            "GetWindowTitle",
            &[InvokeArg::In(ComValue::I32(window.into().get()))],
        )?;
        if matches!(res.return_value, ComValue::Empty) {
            return Ok(None);
        }
        let title = res.return_value.into_string("GetWindowTitle")?;
        if title.is_empty() {
            Ok(None)
        } else {
            Ok(Some(title))
        }
    }

    /// Activates the 1-based graphic or table `window`.
    #[doc(alias = "SetActiveWindow")]
    pub fn set_active_window(&self, window: impl Into<WindowId>) -> Result<()> {
        let res = self.inner.invoke(
            "SetActiveWindow",
            &[InvokeArg::In(ComValue::I32(window.into().get()))],
        )?;
        check_com_bool_return(&res.return_value, "SetActiveWindow")
    }

    /// Closes the currently active graphic or table window (window `1` cannot be closed).
    #[doc(alias = "CloseActiveWindow")]
    pub fn close_active_window(&self) -> Result<()> {
        let res = self.inner.invoke("CloseActiveWindow", &[])?;
        check_com_bool_return(&res.return_value, "CloseActiveWindow")
    }

    // -------------------------------------------------------------------------
    // Labels, Diagrams, Annotations, Units & Modes
    // -------------------------------------------------------------------------

    /// Turns a structure diagram `label` overlay on (`show = true`) or off (`show = false`).
    #[doc(alias = "SetLabel")]
    pub fn set_label(&self, label: ViewLabel, show: bool) -> Result<()> {
        self.invoke_unit(
            "SetLabel",
            &[
                InvokeArg::In(ComValue::I32(label.as_code())),
                InvokeArg::In(ComValue::Bool(show)),
            ],
        )
    }

    /// Toggles a `diagram` mode on or off, optionally refreshing the viewing windows.
    #[doc(alias = "SetDiagramMode")]
    pub fn set_diagram_mode(&self, diagram: DiagramMode, show: bool, refresh: bool) -> Result<()> {
        self.invoke_unit(
            "SetDiagramMode",
            &[
                InvokeArg::In(ComValue::I32(diagram.as_code())),
                InvokeArg::In(ComValue::Bool(show)),
                InvokeArg::In(ComValue::Bool(refresh)),
            ],
        )
    }

    /// Selects the plate or solid contour stress component for stress contour diagrams.
    #[doc(alias = "SetStressType")]
    pub fn set_stress_type(&self, stress: ViewStressContour, refresh: bool) -> Result<()> {
        let (entity_code, stress_code) = stress.as_codes();
        let res = self.inner.invoke(
            "SetStressType",
            &[
                InvokeArg::In(ComValue::I32(entity_code)),
                InvokeArg::In(ComValue::I32(stress_code)),
                InvokeArg::In(ComValue::Bool(refresh)),
            ],
        )?;
        check_com_bool_return(&res.return_value, "SetStressType")
    }

    /// Sets the post-processing nodal displacement annotation mode.
    #[doc(alias = "SetNodeAnnotationMode")]
    pub fn set_node_annotation_mode(&self, mode: NodeAnnotationMode, refresh: bool) -> Result<()> {
        self.invoke_unit(
            "SetNodeAnnotationMode",
            &[
                InvokeArg::In(ComValue::I32(mode.as_code())),
                InvokeArg::In(ComValue::Bool(refresh)),
            ],
        )
    }

    /// Sets the post-processing support reaction annotation mode.
    #[doc(alias = "SetReactionAnnotationMode")]
    pub fn set_reaction_annotation_mode(
        &self,
        mode: ReactionAnnotationMode,
        refresh: bool,
    ) -> Result<()> {
        self.invoke_unit(
            "SetReactionAnnotationMode",
            &[
                InvokeArg::In(ComValue::I32(mode.as_code())),
                InvokeArg::In(ComValue::Bool(refresh)),
            ],
        )
    }

    /// Sets the beam diagram annotation category and value placement filter.
    #[doc(alias = "SetBeamAnnotationMode")]
    pub fn set_beam_annotation_mode(
        &self,
        annotation: BeamAnnotationType,
        value_filter: BeamAnnotationValue,
        refresh: bool,
    ) -> Result<()> {
        self.invoke_unit(
            "SetBeamAnnotationMode",
            &[
                InvokeArg::In(ComValue::I32(annotation.as_code())),
                InvokeArg::In(ComValue::I32(value_filter.as_code())),
                InvokeArg::In(ComValue::Bool(refresh)),
            ],
        )
    }

    /// Returns the active `STAAD.Pro` visual [`InterfaceMode`] (`GetInterfaceMode`).
    #[doc(alias = "GetInterfaceMode")]
    pub fn interface_mode(&self) -> Result<InterfaceMode> {
        let res = self.inner.invoke("GetInterfaceMode", &[])?;
        let code = Error::check_status(res.return_value.as_i32("GetInterfaceMode")?)?;
        Ok(InterfaceMode::from_code(code))
    }

    /// Switches the active `STAAD.Pro` visual [`InterfaceMode`] (`SetInterfaceMode`).
    #[doc(alias = "SetInterfaceMode")]
    pub fn set_interface_mode(&self, mode: InterfaceMode) -> Result<()> {
        let res = self.inner.invoke(
            "SetInterfaceMode",
            &[InvokeArg::In(ComValue::I32(mode.as_code()))],
        )?;
        check_com_bool_return(&res.return_value, "SetInterfaceMode")
    }

    /// Switches the active interface `mode`, workflow `section`, and sub-`page`.
    #[doc(alias = "SetModeSectionPage")]
    pub fn set_mode_section_page(
        &self,
        mode: InterfaceMode,
        section: ViewSectionPage,
        page: ViewSubPage,
    ) -> Result<()> {
        self.invoke_unit(
            "SetModeSectionPage",
            &[
                InvokeArg::In(ComValue::I32(mode.as_code())),
                InvokeArg::In(ComValue::I32(section.as_code())),
                InvokeArg::In(ComValue::I32(page.as_code())),
            ],
        )
    }

    /// Sets the display unit string (`unit_name`, e.g. `"cm"`, `"kns"`) for `unit_kind` in the active view.
    #[doc(alias = "SetUnits")]
    pub fn set_units(&self, unit_kind: ViewUnitKind, unit_name: &str) -> Result<()> {
        self.invoke_unit(
            "SetUnits",
            &[
                InvokeArg::In(ComValue::I32(unit_kind.as_code())),
                InvokeArg::In(ComValue::String(unit_name.to_string())),
            ],
        )
    }

    /// Configures steel design utilization ratio display on the active view.
    #[doc(alias = "SetDesignResults")]
    pub fn set_design_results(
        &self,
        utilization: DesignResultDisplay,
        detailed_color: bool,
        show_values: bool,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetDesignResults",
            &[
                InvokeArg::In(ComValue::I32(utilization.as_code())),
                InvokeArg::In(ComValue::Bool(detailed_color)),
                InvokeArg::In(ComValue::Bool(show_values)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    // -------------------------------------------------------------------------
    // Selection & View Beam Queries
    // -------------------------------------------------------------------------

    /// Selects members parallel to `axis` (`"X"`, `"Y"`, or `"Z"`).
    #[doc(alias = "SelectMembersParallelTo")]
    pub fn select_members_parallel_to(&self, axis: GlobalAxis) -> Result<()> {
        self.invoke_unit(
            "SelectMembersParallelTo",
            &[InvokeArg::In(ComValue::String(axis.as_str().to_string()))],
        )
    }

    /// Selects all entities belonging to `group_name`.
    #[doc(alias = "SelectGroup")]
    pub fn select_group(&self, group_name: &str) -> Result<()> {
        let res = self.inner.invoke(
            "SelectGroup",
            &[InvokeArg::In(ComValue::String(group_name.to_string()))],
        )?;
        check_com_bool_return(&res.return_value, "SelectGroup")
    }

    /// Inverts the active selection for `entity`.
    #[doc(alias = "SelectInverse")]
    pub fn select_inverse(&self, entity: EntityKind) -> Result<()> {
        self.invoke_unit(
            "SelectInverse",
            &[InvokeArg::In(ComValue::I32(entity.as_code()))],
        )
    }

    /// Selects the entities of `entity` kind listed in `items`.
    #[doc(alias = "SelectByItemList")]
    pub fn select_by_item_list(&self, entity: EntityKind, items: &[i32]) -> Result<()> {
        if items.is_empty() {
            return Ok(());
        }
        let count = checked_i32_len(items.len(), "items")?;
        self.invoke_unit(
            "SelectByItemList",
            &[
                InvokeArg::In(ComValue::I32(entity.as_code())),
                InvokeArg::In(ComValue::I32(count)),
                InvokeArg::InByRef(ComValue::I32Array(items.to_vec())),
            ],
        )
    }

    /// Selects entities missing the specified `attribute`.
    #[doc(alias = "SelectByMissingAttribute")]
    pub fn select_by_missing_attribute(&self, attribute: MissingAttribute) -> Result<()> {
        self.invoke_unit(
            "SelectByMissingAttribute",
            &[InvokeArg::In(ComValue::I32(attribute.as_code()))],
        )
    }

    /// Selects entities of `entity` kind connected to `node`.
    #[doc(alias = "SelectEntitiesConnectedToNode")]
    pub fn select_entities_connected_to_node(
        &self,
        entity: ConnectedEntityKind,
        node: impl Into<NodeId>,
    ) -> Result<()> {
        self.invoke_connected_selection("SelectEntitiesConnectedToNode", entity, node.into().get())
    }

    /// Selects entities of `entity` kind connected to `beam`.
    #[doc(alias = "SelectEntitiesConnectedToMember")]
    pub fn select_entities_connected_to_member(
        &self,
        entity: ConnectedEntityKind,
        beam: impl Into<BeamId>,
    ) -> Result<()> {
        self.invoke_connected_selection(
            "SelectEntitiesConnectedToMember",
            entity,
            beam.into().get(),
        )
    }

    /// Selects entities of `entity` kind connected to `plate`.
    #[doc(alias = "SelectEntitiesConnectedToPlate")]
    pub fn select_entities_connected_to_plate(
        &self,
        entity: ConnectedEntityKind,
        plate: impl Into<PlateId>,
    ) -> Result<()> {
        self.invoke_connected_selection(
            "SelectEntitiesConnectedToPlate",
            entity,
            plate.into().get(),
        )
    }

    /// Selects entities of `entity` kind connected to `solid`.
    #[doc(alias = "SelectEntitiesConnectedToSolid")]
    pub fn select_entities_connected_to_solid(
        &self,
        entity: ConnectedEntityKind,
        solid: impl Into<SolidId>,
    ) -> Result<()> {
        self.invoke_connected_selection(
            "SelectEntitiesConnectedToSolid",
            entity,
            solid.into().get(),
        )
    }

    /// Returns the number of beams currently visible in the active view.
    #[doc(alias = "GetNoOfBeamsInView")]
    pub fn beam_count_in_view(&self) -> Result<usize> {
        query_count(&*self.inner, "GetNoOfBeamsInView")
    }

    /// Returns the IDs of all beams currently visible in the active view (`GetBeamsInView`).
    #[doc(alias = "GetBeamsInView")]
    pub fn beams_in_view(&self) -> Result<Vec<BeamId>> {
        let count = self.beam_count_in_view()?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetBeamsInView",
            &[InvokeArg::OutArray {
                kind: ArrayOutKind::I32,
                len: count,
            }],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetBeamsInView", 1)?;
        let raw = outs.remove(0).into_i32_array("GetBeamsInView")?;
        Ok(raw.into_iter().map(BeamId).collect())
    }

    // -------------------------------------------------------------------------
    // Saved Views, Selection Windows & Image Export
    // -------------------------------------------------------------------------

    /// Creates a new view window for the currently selected objects (`CreateNewViewForSelections`).
    #[doc(alias = "CreateNewViewForSelections")]
    pub fn create_new_view_for_selections(&self) -> Result<()> {
        self.invoke_unit("CreateNewViewForSelections", &[])
    }

    /// Creates or replaces a view for the currently selected objects according to `target`.
    #[doc(alias = "CreateNewViewForSelectionsEx")]
    pub fn create_new_view_for_selections_ex(&self, target: SelectionViewTarget) -> Result<()> {
        let res = self.inner.invoke(
            "CreateNewViewForSelectionsEx",
            &[InvokeArg::In(ComValue::I32(target.as_code()))],
        )?;
        check_com_bool_return(&res.return_value, "CreateNewViewForSelectionsEx")
    }

    /// Exports the active view window to an image file in `folder` (`file_name` without or with extension).
    #[doc(alias = "ExportView")]
    pub fn export_view(
        &self,
        folder: &str,
        file_name: &str,
        format: ViewExportFormat,
        overwrite: bool,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "ExportView",
            &[
                InvokeArg::In(ComValue::String(folder.to_string())),
                InvokeArg::In(ComValue::String(file_name.to_string())),
                InvokeArg::In(ComValue::I32(format.as_code())),
                InvokeArg::In(ComValue::Bool(overwrite)),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Copies the active graphic view to the Windows clipboard and returns its pixel dimensions.
    #[doc(alias = "CopyPicture")]
    pub fn copy_picture(&self) -> Result<PixelSize> {
        let res = self.inner.invoke(
            "CopyPicture",
            &[
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_com_bool_return(&res.return_value, "CopyPicture")?;
        let (_, outs) = res.into_out_values("CopyPicture", 2)?;
        Ok(PixelSize::new(
            outs[0].as_i32("CopyPicture")?,
            outs[1].as_i32("CopyPicture")?,
        ))
    }

    /// Removes the active saved view from the saved views collection (`DetachView`).
    #[doc(alias = "DetachView")]
    pub fn detach_view(&self) -> Result<()> {
        let res = self.inner.invoke("DetachView", &[])?;
        check_truthy_status(&res.return_value)
    }

    /// Renames the active saved view to `view_name`.
    #[doc(alias = "RenameView")]
    pub fn rename_view(&self, view_name: &str) -> Result<ViewWriteOutcome> {
        let res = self.inner.invoke(
            "RenameView",
            &[InvokeArg::In(ComValue::String(view_name.to_string()))],
        )?;
        parse_view_write_outcome(&res.return_value, "RenameView")
    }

    /// Opens a saved view named `view_name` in the active window or a new window.
    #[doc(alias = "OpenView")]
    pub fn open_view(&self, view_name: &str, in_active_window: bool) -> Result<ViewOpenOutcome> {
        let res = self.inner.invoke(
            "OpenView",
            &[
                InvokeArg::In(ComValue::String(view_name.to_string())),
                InvokeArg::In(ComValue::Bool(in_active_window)),
            ],
        )?;
        let code = Error::check_status(res.return_value.as_i32("OpenView")?)?;
        match code {
            1 => Ok(ViewOpenOutcome::Opened),
            2 => Ok(ViewOpenOutcome::NotFound),
            0 => Err(Error::from_openstaad_code(-1)),
            other => Err(Error::TypeMismatch {
                operation: "OpenView",
                expected: "1 (Opened), 2 (NotFound), or 0 (error)",
                actual: other.to_string(),
            }),
        }
    }

    /// Saves the active graphic view under `view_name`.
    #[doc(alias = "SaveView")]
    pub fn save_view(&self, view_name: &str, overwrite: bool) -> Result<ViewWriteOutcome> {
        let res = self.inner.invoke(
            "SaveView",
            &[
                InvokeArg::In(ComValue::String(view_name.to_string())),
                InvokeArg::In(ComValue::Bool(overwrite)),
            ],
        )?;
        parse_view_write_outcome(&res.return_value, "SaveView")
    }

    // -------------------------------------------------------------------------
    // Diagram Scales
    // -------------------------------------------------------------------------

    /// Returns the number of load and result scale entries (`GetScaleCount`).
    #[doc(alias = "GetScaleCount")]
    pub fn scale_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetScaleCount")
    }

    /// Returns all load and result diagram scale factors (`GetScaleValues`).
    #[doc(alias = "GetScaleValues")]
    pub fn scale_values(&self) -> Result<Vec<f64>> {
        let count = self.scale_count()?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            "GetScaleValues",
            &[InvokeArg::OutArray {
                kind: ArrayOutKind::F64,
                len: count,
            }],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetScaleValues", 1)?;
        outs.remove(0).into_f64_array("GetScaleValues")
    }

    /// Updates the load and result diagram scale factors (`SetScaleValues`).
    #[doc(alias = "SetScaleValues")]
    pub fn set_scale_values(&self, scales: &[f64]) -> Result<()> {
        if scales.is_empty() {
            return Ok(());
        }
        let res = self.inner.invoke(
            "SetScaleValues",
            &[InvokeArg::InByRef(ComValue::F64Array(scales.to_vec()))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Returns the diagram scale factor for `scale_type` in base units.
    #[doc(alias = "GetScaleValueByType")]
    pub fn scale_value_by_type(&self, scale_type: ScaleType) -> Result<f64> {
        let res = self.inner.invoke(
            "GetScaleValueByType",
            &[
                InvokeArg::In(ComValue::I32(scale_type.as_code())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_com_bool_return(&res.return_value, "GetScaleValueByType")?;
        let (_, outs) = res.into_out_values("GetScaleValueByType", 1)?;
        outs[0].as_f64("GetScaleValueByType")
    }

    /// Sets the diagram scale factor `value` for `scale_type`.
    #[doc(alias = "SetScaleValueByType")]
    pub fn set_scale_value_by_type(&self, scale_type: ScaleType, value: f64) -> Result<()> {
        let res = self.inner.invoke(
            "SetScaleValueByType",
            &[
                InvokeArg::In(ComValue::I32(scale_type.as_code())),
                InvokeArg::In(ComValue::F64(value)),
            ],
        )?;
        check_com_bool_return(&res.return_value, "SetScaleValueByType")
    }

    // -------------------------------------------------------------------------
    // Internal Helpers
    // -------------------------------------------------------------------------

    fn invoke_unit(&self, method: &'static str, args: &[InvokeArg]) -> Result<()> {
        let res = self.inner.invoke(method, args)?;
        check_optional_status(&res.return_value)
    }

    fn invoke_beam_slice(&self, method: &'static str, beams: &[BeamId]) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let count = checked_i32_len(beams.len(), "beams")?;
        let raw: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_unit(
            method,
            &[
                InvokeArg::In(ComValue::I32(count)),
                InvokeArg::InByRef(ComValue::I32Array(raw)),
            ],
        )
    }

    fn invoke_connected_selection(
        &self,
        method: &'static str,
        entity: ConnectedEntityKind,
        entity_id: i32,
    ) -> Result<()> {
        self.invoke_unit(
            method,
            &[
                InvokeArg::In(ComValue::I32(entity.as_code())),
                InvokeArg::In(ComValue::I32(entity_id)),
            ],
        )
    }
}

fn parse_view_write_outcome(value: &ComValue, operation: &'static str) -> Result<ViewWriteOutcome> {
    let code = Error::check_status(value.as_i32(operation)?)?;
    match code {
        1 => Ok(ViewWriteOutcome::Applied),
        2 => Ok(ViewWriteOutcome::AlreadyExists),
        0 => Err(Error::from_openstaad_code(-1)),
        other => Err(Error::TypeMismatch {
            operation,
            expected: "1 (Applied), 2 (AlreadyExists), or 0 (error)",
            actual: other.to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;
    use crate::types::{PlateViewStressType, SolidViewStressType};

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

    fn ok_bool(value: bool) -> InvokeResult {
        InvokeResult {
            return_value: ComValue::Bool(value),
            out_values: Vec::new(),
        }
    }

    #[test]
    fn camera_visibility_and_section_calls_are_one_to_one() -> Result<()> {
        let root = MockObject::new("OSRoot");
        let view_obj = MockObject::new("OSView");

        for method in [
            "RefreshView",
            "ShowAllMembers",
            "HideAllMembers",
            "ZoomExtentsMainView",
            "ShowMember",
            "ShowMembers",
            "HideMember",
            "HideMembers",
            "HidePlate",
            "HideSolid",
            "HideSurface",
            "HideEntity",
            "ShowBack",
            "ShowBottom",
            "ShowFront",
            "ShowIsometric",
            "ShowLeft",
            "ShowPlan",
            "ShowRight",
            "SpinLeft",
            "SpinRight",
            "RotateUp",
            "RotateDown",
            "RotateLeft",
            "RotateRight",
            "ZoomAll",
            "SetSectionView",
        ] {
            view_obj.push_response(method, Ok(ok_empty()))?;
        }

        root.set_property("View", Ok(ComValue::Object(Rc::clone(&view_obj) as _)))?;
        let staad = Staadium::connect_with(&MockTransport::with_root(root))?;
        let view = staad.view()?;

        view.refresh_view()?;
        view.show_all_members()?;
        view.hide_all_members()?;
        view.zoom_extents_main_view()?;
        view.show_member(3)?;
        view.show_members(&[BeamId(1), BeamId(2)])?;
        view.show_members(&[])?;
        view.hide_member(4)?;
        view.hide_members(&[BeamId(5), BeamId(6)])?;
        view.hide_members(&[])?;
        view.hide_plate(7)?;
        view.hide_solid(8)?;
        view.hide_surface(ParametricSurfaceId(0))?;
        view.hide_entity(9)?;
        view.show_back()?;
        view.show_bottom()?;
        view.show_front()?;
        view.show_isometric()?;
        view.show_left()?;
        view.show_plan()?;
        view.show_right()?;
        view.spin_left(15.0)?;
        view.spin_right(15.0)?;
        view.rotate_up(10.0)?;
        view.rotate_down(10.0)?;
        view.rotate_left(20.0)?;
        view.rotate_right(20.0)?;
        view.zoom_all()?;
        view.set_section_view(SectionPlane::Yz, 0.4, 0.6)?;

        let recorded = view_obj.calls()?;
        assert_eq!(recorded.len(), 27);
        assert!(matches!(
            recorded[5].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(2)),
                InvokeArg::InByRef(ComValue::I32Array(ids)),
            ]) if ids == &[1, 2]
        ));
        assert!(matches!(
            recorded[26].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::F64(min)),
                InvokeArg::In(ComValue::F64(max)),
            ]) if (*min - 0.4).abs() < f64::EPSILON && (*max - 0.6).abs() < f64::EPSILON
        ));
        Ok(())
    }

    #[test]
    fn modes_annotations_labels_and_design_results() -> Result<()> {
        let view_obj = MockObject::new("OSView");
        view_obj.push_response("SetLabel", Ok(ok_empty()))?;
        view_obj.push_response("SetDiagramMode", Ok(ok_empty()))?;
        view_obj.push_response("SetStressType", Ok(ok_bool(true)))?;
        view_obj.push_response("SetStressType", Ok(ok_i32(-1)))?;
        view_obj.push_response("SetNodeAnnotationMode", Ok(ok_empty()))?;
        view_obj.push_response("SetReactionAnnotationMode", Ok(ok_empty()))?;
        view_obj.push_response("SetBeamAnnotationMode", Ok(ok_empty()))?;
        view_obj.push_response("GetInterfaceMode", Ok(ok_i32(1)))?;
        view_obj.push_response("SetInterfaceMode", Ok(ok_bool(true)))?;
        view_obj.push_response("SetModeSectionPage", Ok(ok_empty()))?;
        view_obj.push_response("SetUnits", Ok(ok_empty()))?;
        view_obj.push_response("SetDesignResults", Ok(ok_i32(1)))?;

        let view = View::new(Rc::clone(&view_obj) as _);
        view.set_label(ViewLabel::NodeNumber, true)?;
        view.set_diagram_mode(DiagramMode::PlateStress, true, false)?;
        view.set_stress_type(
            ViewStressContour::Plate(PlateViewStressType::MaxVonMises),
            true,
        )?;
        view.set_stress_type(ViewStressContour::Solid(SolidViewStressType::Sxx), false)?;
        view.set_node_annotation_mode(NodeAnnotationMode::ResultantDisplacement, true)?;
        view.set_reaction_annotation_mode(ReactionAnnotationMode::YReaction, true)?;
        view.set_beam_annotation_mode(
            BeamAnnotationType::Moment,
            BeamAnnotationValue::MaxAbsolute,
            true,
        )?;
        assert_eq!(view.interface_mode()?, InterfaceMode::PostProcessing);
        view.set_interface_mode(InterfaceMode::PreProcessor)?;
        view.set_mode_section_page(
            InterfaceMode::PostProcessing,
            ViewSectionPage::BeamResults,
            ViewSubPage::Forces,
        )?;
        view.set_units(ViewUnitKind::Dimension, "cm")?;
        view.set_design_results(DesignResultDisplay::ActualRatio, true, true)?;

        let recorded = view_obj.calls()?;
        assert_eq!(recorded.len(), 12);
        assert!(matches!(
            recorded[2].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(20)),
                InvokeArg::In(ComValue::I32(8)),
                InvokeArg::In(ComValue::Bool(true)),
            ])
        ));
        assert!(matches!(
            recorded[3].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(21)),
                InvokeArg::In(ComValue::I32(1)),
                InvokeArg::In(ComValue::Bool(false)),
            ])
        ));
        assert!(matches!(
            recorded[4].args.as_deref(),
            Some([
                InvokeArg::In(ComValue::I32(4)),
                InvokeArg::In(ComValue::Bool(true)),
            ])
        ));
        Ok(())
    }

    #[test]
    fn selection_and_beams_in_view_queries() -> Result<()> {
        let view_obj = MockObject::new("OSView");
        view_obj.push_response("SelectMembersParallelTo", Ok(ok_empty()))?;
        view_obj.push_response("SelectGroup", Ok(ok_bool(true)))?;
        view_obj.push_response("SelectInverse", Ok(ok_empty()))?;
        view_obj.push_response("SelectByItemList", Ok(ok_empty()))?;
        view_obj.push_response("SelectByMissingAttribute", Ok(ok_empty()))?;
        view_obj.push_response("SelectEntitiesConnectedToNode", Ok(ok_empty()))?;
        view_obj.push_response("SelectEntitiesConnectedToMember", Ok(ok_empty()))?;
        view_obj.push_response("SelectEntitiesConnectedToPlate", Ok(ok_empty()))?;
        view_obj.push_response("SelectEntitiesConnectedToSolid", Ok(ok_empty()))?;
        view_obj.push_response("GetNoOfBeamsInView", Ok(ok_i32(0)))?;
        view_obj.push_response("GetNoOfBeamsInView", Ok(ok_i32(3)))?;
        view_obj.push_response(
            "GetBeamsInView",
            Ok(InvokeResult {
                return_value: ComValue::I32(3),
                out_values: vec![ComValue::I32Array(vec![1, 2, 4])],
            }),
        )?;

        let view = View::new(Rc::clone(&view_obj) as _);
        view.select_members_parallel_to(GlobalAxis::Y)?;
        view.select_group("COLS")?;
        view.select_inverse(EntityKind::Beam)?;
        view.select_by_item_list(EntityKind::Node, &[])?;
        view.select_by_item_list(EntityKind::Node, &[1, 2])?;
        view.select_by_missing_attribute(MissingAttribute::Property)?;
        view.select_entities_connected_to_node(ConnectedEntityKind::Beam, 1)?;
        view.select_entities_connected_to_member(ConnectedEntityKind::Geometry, 2)?;
        view.select_entities_connected_to_plate(ConnectedEntityKind::Plate, 3)?;
        view.select_entities_connected_to_solid(ConnectedEntityKind::Solid, 4)?;

        assert_eq!(view.beams_in_view()?, Vec::<BeamId>::new());
        assert_eq!(view.beams_in_view()?, vec![BeamId(1), BeamId(2), BeamId(4)]);
        Ok(())
    }

    #[test]
    fn windows_saved_views_export_and_scales() -> Result<()> {
        let view_obj = MockObject::new("OSView");
        view_obj.push_response(
            "GetApplicationDesktopSize",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32(1920), ComValue::I32(1080)],
            }),
        )?;
        view_obj.push_response("SetWindowPosition", Ok(ok_bool(true)))?;
        view_obj.push_response("GetWindowCount", Ok(ok_i32(2)))?;
        view_obj.push_response(
            "GetWindowTitle",
            Ok(InvokeResult {
                return_value: ComValue::String("Whole Structure".to_string()),
                out_values: Vec::new(),
            }),
        )?;
        view_obj.push_response(
            "GetWindowTitle",
            Ok(InvokeResult {
                return_value: ComValue::String(String::new()),
                out_values: Vec::new(),
            }),
        )?;
        view_obj.push_response("SetActiveWindow", Ok(ok_bool(true)))?;
        view_obj.push_response("CloseActiveWindow", Ok(ok_bool(true)))?;
        view_obj.push_response("CreateNewViewForSelections", Ok(ok_empty()))?;
        view_obj.push_response("CreateNewViewForSelectionsEx", Ok(ok_bool(true)))?;
        view_obj.push_response("ExportView", Ok(ok_i32(1)))?;
        view_obj.push_response(
            "CopyPicture",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32(800), ComValue::I32(600)],
            }),
        )?;
        view_obj.push_response("SaveView", Ok(ok_i32(1)))?;
        view_obj.push_response("SaveView", Ok(ok_i32(2)))?;
        view_obj.push_response("RenameView", Ok(ok_i32(1)))?;
        view_obj.push_response("OpenView", Ok(ok_i32(1)))?;
        view_obj.push_response("OpenView", Ok(ok_i32(2)))?;
        view_obj.push_response("DetachView", Ok(ok_i32(1)))?;
        view_obj.push_response("GetScaleCount", Ok(ok_i32(0)))?;
        view_obj.push_response("GetScaleCount", Ok(ok_i32(2)))?;
        view_obj.push_response(
            "GetScaleValues",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::F64Array(vec![10.0, 20.0])],
            }),
        )?;
        view_obj.push_response("SetScaleValues", Ok(ok_i32(1)))?;
        view_obj.push_response(
            "GetScaleValueByType",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::F64(5.5)],
            }),
        )?;
        view_obj.push_response("SetScaleValueByType", Ok(ok_bool(true)))?;

        let view = View::new(Rc::clone(&view_obj) as _);
        assert_eq!(view.application_desktop_size()?, PixelSize::new(1920, 1080));
        view.set_window_position(10, 20, 800, 600)?;
        assert_eq!(view.window_count()?, 2);
        assert_eq!(view.window_title(1)?, Some("Whole Structure".to_string()));
        assert_eq!(view.window_title(99)?, None);
        view.set_active_window(2)?;
        view.close_active_window()?;
        view.create_new_view_for_selections()?;
        view.create_new_view_for_selections_ex(SelectionViewTarget::ActiveWindow)?;
        view.export_view(r"C:\Temp", "shot", ViewExportFormat::Jpg, true)?;
        assert_eq!(view.copy_picture()?, PixelSize::new(800, 600));
        assert_eq!(view.save_view("v1", false)?, ViewWriteOutcome::Applied);
        assert_eq!(
            view.save_view("v1", false)?,
            ViewWriteOutcome::AlreadyExists
        );
        assert_eq!(view.rename_view("v2")?, ViewWriteOutcome::Applied);
        assert_eq!(view.open_view("v2", true)?, ViewOpenOutcome::Opened);
        assert_eq!(view.open_view("missing", false)?, ViewOpenOutcome::NotFound);
        view.detach_view()?;
        assert_eq!(view.scale_values()?, Vec::<f64>::new());
        assert_eq!(view.scale_values()?, vec![10.0, 20.0]);
        view.set_scale_values(&[])?;
        view.set_scale_values(&[5.0, 8.0])?;
        assert!((view.scale_value_by_type(ScaleType::DistributedForce)? - 5.5).abs() < 1e-9);
        view.set_scale_value_by_type(ScaleType::DistributedForce, 1.25)?;
        Ok(())
    }

    #[test]
    fn rejects_failed_view_statuses() -> Result<()> {
        let view_obj = MockObject::new("OSView");
        view_obj.push_response("SaveView", Ok(ok_i32(0)))?;
        view_obj.push_response("OpenView", Ok(ok_i32(0)))?;
        view_obj.push_response("ExportView", Ok(ok_i32(-100)))?;
        view_obj.push_response("DetachView", Ok(ok_i32(0)))?;
        view_obj.push_response("SetDesignResults", Ok(ok_i32(0)))?;

        let view = View::new(Rc::clone(&view_obj) as _);
        assert!(view.save_view("v1", true).is_err());
        assert!(view.open_view("v1", true).is_err());
        assert!(
            view.export_view("bad", "x", ViewExportFormat::Bmp, true)
                .is_err()
        );
        assert!(view.detach_view().is_err());
        assert!(
            view.set_design_results(DesignResultDisplay::None, false, false)
                .is_err()
        );
        Ok(())
    }
}

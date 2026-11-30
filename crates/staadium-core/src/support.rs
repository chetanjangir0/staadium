//! `OpenSTAAD` `Support` automation wrapper (`staad.Support`).

use std::rc::Rc;

use crate::error::{Error, Result};
use crate::helpers::{
    check_com_bool_return, check_optional_status, check_truthy_status, checked_i32_len, out_usize,
    query_count, query_presized_i32_list, vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComObject, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    ElasticFootingDetail, ElasticMatDetail, InclinedReference, InclinedSupportType, MatSpringType,
    NodeId, PlateId, PlateMatDetail, PlateMatSubgrades, SpringAxes, SpringBehavior,
    SupportDirection, SupportId, SupportInfo, SupportInfoEx, SupportType,
};

/// Wrapper around `OpenSTAAD`'s `Support` COM sub-object (`staad.Support`).
#[derive(Debug, Clone)]
pub struct Support {
    inner: Rc<dyn ComObject>,
}

impl Support {
    /// Creates a [`Support`] wrapper from an acquired `Support` [`ComObject`].
    #[must_use]
    pub fn new(inner: Rc<dyn ComObject>) -> Self {
        Self { inner }
    }

    /// Returns the total number of supported nodes in the active STAAD model.
    #[doc(alias = "GetSupportCount")]
    pub fn support_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetSupportCount")
    }

    /// Returns all supported node identifiers in the active STAAD model.
    #[doc(alias = "GetSupportNodes")]
    pub fn support_nodes(&self) -> Result<Vec<NodeId>> {
        query_presized_i32_list(&*self.inner, "GetSupportCount", "GetSupportNodes")
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Returns the support classification assigned to `node`.
    #[doc(alias = "GetSupportType")]
    pub fn support_type(&self, node: impl Into<NodeId>) -> Result<SupportType> {
        let res = self.inner.invoke(
            "GetSupportType",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )?;
        let code = Error::check_status(res.return_value.as_i32("GetSupportType")?)?;
        Ok(SupportType::from_code(code))
    }

    /// Returns detailed release flags and spring stiffnesses for `node`,
    /// or `None` if `node` has no support (`stype == 0`).
    #[doc(alias = "GetSupportInformation")]
    pub fn support_information(&self, node: impl Into<NodeId>) -> Result<Option<SupportInfo>> {
        let res = self.inner.invoke(
            "GetSupportInformation",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 6,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        let raw_type = Error::check_status(res.return_value.as_i32("GetSupportInformation")?)?;
        if raw_type == 0 {
            return Ok(None);
        }
        let (_, mut outs) = res.into_out_values("GetSupportInformation", 2)?;
        let releases = vec_into_fixed::<i32, 6>(
            outs.remove(0).into_i32_array("GetSupportInformation")?,
            "GetSupportInformation",
        )?;
        let springs = vec_into_fixed::<f64, 6>(
            outs.remove(0).into_f64_array("GetSupportInformation")?,
            "GetSupportInformation",
        )?;
        Ok(Some(SupportInfo {
            kind: SupportType::from_code(raw_type),
            releases,
            springs,
        }))
    }

    fn query_positive_support_id(
        &self,
        method: &'static str,
        args: &[InvokeArg],
    ) -> Result<SupportId> {
        let res = self.inner.invoke(method, args)?;
        let id = Error::check_status(res.return_value.as_i32(method)?)?;
        if id == 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(SupportId(id))
    }

    fn query_optional_string(&self, method: &'static str, id: i32) -> Result<Option<String>> {
        let res = self
            .inner
            .invoke(method, &[InvokeArg::In(ComValue::I32(id))])?;
        match res.return_value {
            ComValue::Empty => Ok(None),
            ComValue::I32(code) => {
                Error::check_status(code)?;
                Ok(None)
            }
            other => {
                let text = other.into_string(method)?;
                if text.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(text))
                }
            }
        }
    }

    fn invoke_bool_status(&self, method: &'static str, args: &[InvokeArg]) -> Result<()> {
        let res = self.inner.invoke(method, args)?;
        check_com_bool_return(&res.return_value, method)
    }

    fn query_support_assigned_i32_list(
        &self,
        method: &'static str,
        support: SupportId,
        count: usize,
    ) -> Result<Vec<i32>> {
        if count == 0 {
            return Ok(Vec::new());
        }
        let res = self.inner.invoke(
            method,
            &[
                InvokeArg::In(ComValue::I32(support.get())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: count,
                },
            ],
        )?;
        check_com_bool_return(&res.return_value, method)?;
        let (_, mut outs) = res.into_out_values(method, 1)?;
        outs.remove(0).into_i32_array(method)
    }

    /// Returns extended nodal support details (including support ID) for `node`,
    /// or `None` if `node` has no support.
    #[doc(alias = "GetSupportInformationEx")]
    pub fn support_information_ex(&self, node: impl Into<NodeId>) -> Result<Option<SupportInfoEx>> {
        let res = self.inner.invoke(
            "GetSupportInformationEx",
            &[
                InvokeArg::In(ComValue::I32(node.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 6,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
            ],
        )?;
        if matches!(res.return_value, ComValue::Bool(false) | ComValue::I32(0)) {
            return Ok(None);
        }
        check_com_bool_return(&res.return_value, "GetSupportInformationEx")?;
        let (_, mut outs) = res.into_out_values("GetSupportInformationEx", 4)?;
        let support_id = outs.remove(0).as_i32("GetSupportInformationEx")?;
        let raw_type = outs.remove(0).as_i32("GetSupportInformationEx")?;
        if raw_type == 0 {
            return Ok(None);
        }
        let releases = vec_into_fixed::<i32, 6>(
            outs.remove(0).into_i32_array("GetSupportInformationEx")?,
            "GetSupportInformationEx",
        )?;
        let springs = vec_into_fixed::<f64, 6>(
            outs.remove(0).into_f64_array("GetSupportInformationEx")?,
            "GetSupportInformationEx",
        )?;
        Ok(Some(SupportInfoEx {
            support_id: SupportId(support_id),
            kind: SupportType::from_code(raw_type),
            releases,
            springs,
        }))
    }

    /// Returns the display name of the support assigned to `node`, or `None` if empty/unassigned.
    #[doc(alias = "GetSupportName")]
    pub fn support_name(&self, node: impl Into<NodeId>) -> Result<Option<String>> {
        self.query_optional_string("GetSupportName", node.into().get())
    }

    /// Returns the unique ID GUID string for `support`, or `None` if unset.
    #[doc(alias = "GetSupportUniqueID")]
    pub fn support_unique_id(&self, support: impl Into<SupportId>) -> Result<Option<String>> {
        self.query_optional_string("GetSupportUniqueID", support.into().get())
    }

    /// Sets the unique ID GUID string for `support`.
    #[doc(alias = "SetSupportUniqueID")]
    pub fn set_support_unique_id(
        &self,
        support: impl Into<SupportId>,
        unique_id: &str,
    ) -> Result<()> {
        let res = self.inner.invoke(
            "SetSupportUniqueID",
            &[
                InvokeArg::In(ComValue::I32(support.into().get())),
                InvokeArg::In(ComValue::String(unique_id.to_string())),
            ],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Creates a fully fixed support definition and returns its [`SupportId`].
    #[doc(alias = "CreateSupportFixed")]
    pub fn create_support_fixed(&self) -> Result<SupportId> {
        self.query_positive_support_id("CreateSupportFixed", &[])
    }

    /// Creates a pinned support definition and returns its [`SupportId`].
    #[doc(alias = "CreateSupportPinned")]
    pub fn create_support_pinned(&self) -> Result<SupportId> {
        self.query_positive_support_id("CreateSupportPinned", &[])
    }

    /// Creates a fixed-but support with `[FX, FY, FZ, MX, MY, MZ]` release flags
    /// and spring stiffnesses, returning its [`SupportId`].
    #[doc(alias = "CreateSupportFixedBut")]
    pub fn create_support_fixed_but(
        &self,
        releases: [f64; 6],
        springs: [f64; 6],
    ) -> Result<SupportId> {
        self.query_positive_support_id(
            "CreateSupportFixedBut",
            &[
                InvokeArg::In(ComValue::F64Array(releases.to_vec())),
                InvokeArg::In(ComValue::F64Array(springs.to_vec())),
            ],
        )
    }

    /// Creates an inclined support oriented toward `reference` and returns its [`SupportId`].
    #[doc(alias = "CreateInclinedSupport")]
    pub fn create_inclined_support(
        &self,
        kind: InclinedSupportType,
        reference: InclinedReference,
        releases: [f64; 6],
        springs: [f64; 6],
    ) -> Result<SupportId> {
        let (ref_type, ref_node, coord) = reference.to_com_parts();
        self.query_positive_support_id(
            "CreateInclinedSupport",
            &[
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::I32(ref_type)),
                InvokeArg::In(ComValue::I32(ref_node)),
                InvokeArg::InByRef(ComValue::F64Array(coord.to_vec())),
                InvokeArg::InByRef(ComValue::F64Array(releases.to_vec())),
                InvokeArg::InByRef(ComValue::F64Array(springs.to_vec())),
            ],
        )
    }

    /// Assigns `support` to one or more `nodes`.
    ///
    /// Note: in `STAAD.Pro 25`, `AssignSupportToNode` with a multi-element `SAFEARRAY`
    /// may only assign the first node; prefer [`Support::assign_support_to_entity_list`]
    /// for batch node assignment.
    #[doc(alias = "AssignSupportToNode")]
    pub fn assign_support_to_nodes(
        &self,
        nodes: &[NodeId],
        support: impl Into<SupportId>,
    ) -> Result<()> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "AssignSupportToNode",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_nodes)),
                InvokeArg::In(ComValue::I32(support.into().get())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Assigns `support` to a list of node/plate entity IDs (`AssignSupportToEntityList`).
    #[doc(alias = "AssignSupportToEntityList")]
    pub fn assign_support_to_entity_list(
        &self,
        support: impl Into<SupportId>,
        entities: &[i32],
    ) -> Result<()> {
        let res = self.inner.invoke(
            "AssignSupportToEntityList",
            &[
                InvokeArg::In(ComValue::I32(support.into().get())),
                InvokeArg::InByRef(ComValue::I32Array(entities.to_vec())),
            ],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Removes support assignments from `nodes`.
    #[doc(alias = "RemoveSupportFromNode")]
    pub fn remove_support_from_nodes(&self, nodes: &[NodeId]) -> Result<()> {
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "RemoveSupportFromNode",
            &[InvokeArg::In(ComValue::I32Array(raw_nodes))],
        )?;
        check_optional_status(&res.return_value)
    }

    /// Deletes support definition `support` from the model.
    #[doc(alias = "DeleteSupport")]
    pub fn delete_support(&self, support: impl Into<SupportId>) -> Result<()> {
        let res = self.inner.invoke(
            "DeleteSupport",
            &[InvokeArg::In(ComValue::I32(support.into().get()))],
        )?;
        check_truthy_status(&res.return_value)
    }

    /// Creates an elastic mat support definition and returns its [`SupportId`].
    #[doc(alias = "CreateElasticMat")]
    pub fn create_elastic_mat(
        &self,
        direction: SupportDirection,
        subgrade: f64,
        print_influence: bool,
        spring_type: MatSpringType,
    ) -> Result<SupportId> {
        self.query_positive_support_id(
            "CreateElasticMat",
            &[
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(subgrade)),
                InvokeArg::In(ComValue::I32(i32::from(print_influence))),
                InvokeArg::In(ComValue::I32(spring_type.as_code())),
            ],
        )
    }

    /// Returns the total number of elastic mat support definitions in the model.
    #[doc(alias = "GetCountOfElasticMat")]
    pub fn elastic_mat_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetCountOfElasticMat")
    }

    /// Returns detailed properties and assigned node count for elastic mat `support`.
    #[doc(alias = "GetElasticMatDetail")]
    pub fn elastic_mat_detail(&self, support: impl Into<SupportId>) -> Result<ElasticMatDetail> {
        let res = self.inner.invoke(
            "GetElasticMatDetail",
            &[
                InvokeArg::In(ComValue::I32(support.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_com_bool_return(&res.return_value, "GetElasticMatDetail")?;
        let (_, outs) = res.into_out_values("GetElasticMatDetail", 5)?;
        let direction = SupportDirection::from_code(outs[0].as_i32("GetElasticMatDetail")?);
        let subgrade = outs[1].as_f64("GetElasticMatDetail")?;
        let print_influence = outs[2].as_i32("GetElasticMatDetail")? != 0;
        let spring_type = MatSpringType::from_code(outs[3].as_i32("GetElasticMatDetail")?);
        let node_count = out_usize(&outs[4], "GetElasticMatDetail")?;
        Ok(ElasticMatDetail {
            direction,
            subgrade,
            print_influence,
            spring_type,
            node_count,
        })
    }

    /// Returns the list of node IDs assigned to elastic mat `support`.
    #[doc(alias = "GetElasticMatAssignmentList")]
    pub fn elastic_mat_assigned_nodes(&self, support: impl Into<SupportId>) -> Result<Vec<NodeId>> {
        let support = support.into();
        let count = self.elastic_mat_detail(support)?.node_count;
        self.query_support_assigned_i32_list("GetElasticMatAssignmentList", support, count)
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Removes elastic mat support definition `support` from the model.
    #[doc(alias = "RemoveElasticMat")]
    pub fn remove_elastic_mat(&self, support: impl Into<SupportId>) -> Result<()> {
        self.invoke_bool_status(
            "RemoveElasticMat",
            &[InvokeArg::In(ComValue::I32(support.into().get()))],
        )
    }

    /// Removes the elastic mat support assignment from `node`.
    #[doc(alias = "RemoveElasticMatFromNode")]
    pub fn remove_elastic_mat_from_node(&self, node: impl Into<NodeId>) -> Result<()> {
        self.invoke_bool_status(
            "RemoveElasticMatFromNode",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )
    }

    /// Creates a plate mat support definition and returns its [`SupportId`].
    #[doc(alias = "CreatePlateMat")]
    pub fn create_plate_mat(
        &self,
        direction: SupportDirection,
        subgrades: PlateMatSubgrades,
        print_influence: bool,
        spring_type: MatSpringType,
    ) -> Result<SupportId> {
        let subgrade_arg = match subgrades {
            PlateMatSubgrades::Uniform(value) => InvokeArg::In(ComValue::F64(value)),
            PlateMatSubgrades::Directional(values) => {
                InvokeArg::In(ComValue::F64Array(values.to_vec()))
            }
        };
        self.query_positive_support_id(
            "CreatePlateMat",
            &[
                InvokeArg::In(ComValue::I32(direction.as_code())),
                subgrade_arg,
                InvokeArg::In(ComValue::I32(i32::from(print_influence))),
                InvokeArg::In(ComValue::I32(spring_type.as_code())),
            ],
        )
    }

    /// Returns the total number of plate mat support definitions in the model.
    #[doc(alias = "GetCountOfPlateMat")]
    pub fn plate_mat_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetCountOfPlateMat")
    }

    /// Returns the [`SupportId`] for the plate mat at 0-based `index`.
    #[doc(alias = "GetPlateMatSupportId")]
    pub fn plate_mat_support_id(&self, index: usize) -> Result<SupportId> {
        let raw_index = checked_i32_len(index, "index")?;
        self.query_positive_support_id(
            "GetPlateMatSupportId",
            &[InvokeArg::In(ComValue::I32(raw_index))],
        )
    }

    /// Returns detailed properties and assigned plate count for plate mat `support`.
    #[doc(alias = "GetPlateMatDetail")]
    pub fn plate_mat_detail(&self, support: impl Into<SupportId>) -> Result<PlateMatDetail> {
        let res = self.inner.invoke(
            "GetPlateMatDetail",
            &[
                InvokeArg::In(ComValue::I32(support.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_com_bool_return(&res.return_value, "GetPlateMatDetail")?;
        let (_, outs) = res.into_out_values("GetPlateMatDetail", 7)?;
        let direction = SupportDirection::from_code(outs[0].as_i32("GetPlateMatDetail")?);
        let s1 = outs[1].as_f64("GetPlateMatDetail")?;
        let s2 = outs[2].as_f64("GetPlateMatDetail")?;
        let s3 = outs[3].as_f64("GetPlateMatDetail")?;
        let print_influence = outs[4].as_i32("GetPlateMatDetail")? != 0;
        let spring_type = MatSpringType::from_code(outs[5].as_i32("GetPlateMatDetail")?);
        let plate_count = out_usize(&outs[6], "GetPlateMatDetail")?;
        Ok(PlateMatDetail {
            direction,
            subgrades: [s1, s2, s3],
            print_influence,
            spring_type,
            plate_count,
        })
    }

    /// Returns the list of plate IDs assigned to plate mat `support`.
    #[doc(alias = "GetPlateMatAssignmentList")]
    pub fn plate_mat_assigned_plates(&self, support: impl Into<SupportId>) -> Result<Vec<PlateId>> {
        let support = support.into();
        let count = self.plate_mat_detail(support)?.plate_count;
        self.query_support_assigned_i32_list("GetPlateMatAssignmentList", support, count)
            .map(|ids| ids.into_iter().map(PlateId).collect())
    }

    /// Removes plate mat support definition `support` from the model.
    #[doc(alias = "RemovePlateMat")]
    pub fn remove_plate_mat(&self, support: impl Into<SupportId>) -> Result<()> {
        self.invoke_bool_status(
            "RemovePlateMat",
            &[InvokeArg::In(ComValue::I32(support.into().get()))],
        )
    }

    /// Removes the plate mat support assignment from `plate`.
    #[doc(alias = "RemovePlateMatFromPlate")]
    pub fn remove_plate_mat_from_plate(&self, plate: impl Into<PlateId>) -> Result<()> {
        self.invoke_bool_status(
            "RemovePlateMatFromPlate",
            &[InvokeArg::In(ComValue::I32(plate.into().get()))],
        )
    }

    /// Creates an elastic footing support definition and returns its [`SupportId`].
    #[doc(alias = "CreateElasticFooting")]
    pub fn create_elastic_footing(
        &self,
        length: f64,
        width: f64,
        direction: SupportDirection,
        subgrade: f64,
    ) -> Result<SupportId> {
        self.query_positive_support_id(
            "CreateElasticFooting",
            &[
                InvokeArg::In(ComValue::F64(length)),
                InvokeArg::In(ComValue::F64(width)),
                InvokeArg::In(ComValue::I32(direction.as_code())),
                InvokeArg::In(ComValue::F64(subgrade)),
            ],
        )
    }

    /// Returns the total number of elastic footing support definitions in the model.
    #[doc(alias = "GetCountOfElasticFooting")]
    pub fn elastic_footing_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetCountOfElasticFooting")
    }

    /// Returns detailed dimensions, direction, subgrade, and node count for elastic footing `support`.
    #[doc(alias = "GetElasticFootingDetail")]
    pub fn elastic_footing_detail(
        &self,
        support: impl Into<SupportId>,
    ) -> Result<ElasticFootingDetail> {
        let res = self.inner.invoke(
            "GetElasticFootingDetail",
            &[
                InvokeArg::In(ComValue::I32(support.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_com_bool_return(&res.return_value, "GetElasticFootingDetail")?;
        let (_, outs) = res.into_out_values("GetElasticFootingDetail", 5)?;
        let length = outs[0].as_f64("GetElasticFootingDetail")?;
        let width = outs[1].as_f64("GetElasticFootingDetail")?;
        let direction = SupportDirection::from_code(outs[2].as_i32("GetElasticFootingDetail")?);
        let subgrade = outs[3].as_f64("GetElasticFootingDetail")?;
        let node_count = out_usize(&outs[4], "GetElasticFootingDetail")?;
        Ok(ElasticFootingDetail {
            length,
            width,
            direction,
            subgrade,
            node_count,
        })
    }

    /// Returns the list of node IDs assigned to elastic footing `support`.
    #[doc(alias = "GetElasticFootingAssignmentList")]
    pub fn elastic_footing_assigned_nodes(
        &self,
        support: impl Into<SupportId>,
    ) -> Result<Vec<NodeId>> {
        let support = support.into();
        let count = self.elastic_footing_detail(support)?.node_count;
        self.query_support_assigned_i32_list("GetElasticFootingAssignmentList", support, count)
            .map(|ids| ids.into_iter().map(NodeId).collect())
    }

    /// Removes elastic footing support definition `support` from the model.
    #[doc(alias = "RemoveElasticFooting")]
    pub fn remove_elastic_footing(&self, support: impl Into<SupportId>) -> Result<()> {
        self.invoke_bool_status(
            "RemoveElasticFooting",
            &[InvokeArg::In(ComValue::I32(support.into().get()))],
        )
    }

    /// Removes the elastic footing support assignment from `node`.
    #[doc(alias = "RemoveElasticFootingFromNode")]
    pub fn remove_elastic_footing_from_node(&self, node: impl Into<NodeId>) -> Result<()> {
        self.invoke_bool_status(
            "RemoveElasticFootingFromNode",
            &[InvokeArg::In(ComValue::I32(node.into().get()))],
        )
    }

    /// Creates a compression-only translational spring support for the active `axes`
    /// and returns its [`SupportId`].
    #[doc(alias = "CreateCompressionOnlySpring")]
    pub fn create_compression_only_spring(&self, axes: SpringAxes) -> Result<SupportId> {
        let [fx, fy, fz] = axes.as_flags();
        self.query_positive_support_id(
            "CreateCompressionOnlySpring",
            &[
                InvokeArg::In(ComValue::I32(fx)),
                InvokeArg::In(ComValue::I32(fy)),
                InvokeArg::In(ComValue::I32(fz)),
            ],
        )
    }

    /// Creates a tension-only translational spring support for the active `axes`
    /// and returns its [`SupportId`].
    #[doc(alias = "CreateTensionOnlySpring")]
    pub fn create_tension_only_spring(&self, axes: SpringAxes) -> Result<SupportId> {
        let [fx, fy, fz] = axes.as_flags();
        self.query_positive_support_id(
            "CreateTensionOnlySpring",
            &[
                InvokeArg::In(ComValue::I32(fx)),
                InvokeArg::In(ComValue::I32(fy)),
                InvokeArg::In(ComValue::I32(fz)),
            ],
        )
    }

    /// Configures compression-only or tension-only spring behavior on `nodes` for `axes`.
    #[doc(alias = "SetSupportSpringBehavior")]
    pub fn set_support_spring_behavior(
        &self,
        behavior: SpringBehavior,
        nodes: &[NodeId],
        axes: SpringAxes,
    ) -> Result<()> {
        if nodes.is_empty() {
            return Ok(());
        }
        let raw_nodes: Vec<i32> = nodes.iter().map(|n| n.get()).collect();
        let res = self.inner.invoke(
            "SetSupportSpringBehavior",
            &[
                InvokeArg::In(ComValue::I32(behavior.as_code())),
                InvokeArg::In(ComValue::I32Array(raw_nodes)),
                InvokeArg::In(ComValue::I32Array(axes.as_flags().to_vec())),
            ],
        )?;
        let code = Error::check_status(res.return_value.as_i32("SetSupportSpringBehavior")?)?;
        if code != 0 {
            return Err(Error::from_openstaad_code(-1));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Staadium;
    use crate::mock::{MockObject, MockTransport};
    use crate::transport::InvokeResult;

    fn setup_staad_with_support(sup_mock: &Rc<MockObject>) -> Result<Staadium> {
        let root = MockObject::new("OSRoot");
        root.set_property(
            "Support",
            Ok(ComValue::Object(Rc::clone(sup_mock) as Rc<dyn ComObject>)),
        )?;
        let transport = MockTransport::with_root(root);
        Staadium::connect_with(&transport)
    }

    #[test]
    fn queries_support_nodes_and_details() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.push_response(
            "GetSupportCount",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        sup_mock.set_handler("GetSupportNodes", |args| {
            assert!(matches!(
                args,
                [InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 2
                }]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![1, 2])],
            })
        })?;
        sup_mock.push_response(
            "GetSupportType",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportInformation",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![
                    ComValue::I32Array(vec![0, 0, 0, 0, 0, 0]),
                    ComValue::F64Array(vec![0.0; 6]),
                ],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportInformation",
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![
                    ComValue::I32Array(vec![0; 6]),
                    ComValue::F64Array(vec![0.0; 6]),
                ],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        assert_eq!(sup.support_nodes()?, vec![NodeId(1), NodeId(2)]);
        assert_eq!(sup.support_type(1)?, SupportType::Fixed);
        let info = sup.support_information(1)?;
        assert_eq!(
            info,
            Some(SupportInfo {
                kind: SupportType::Fixed,
                releases: [0; 6],
                springs: [0.0; 6],
            })
        );
        assert_eq!(sup.support_information(99)?, None);
        Ok(())
    }

    #[test]
    fn creates_and_assigns_supports() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.push_response(
            "CreateSupportFixed",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "CreateSupportFixedBut",
            Ok(InvokeResult {
                return_value: ComValue::I32(2),
                out_values: vec![],
            }),
        )?;
        sup_mock.set_handler("AssignSupportToNode", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::InByRef(ComValue::I32Array(nodes)),
                    InvokeArg::In(ComValue::I32(1)),
                ] if *nodes == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        sup_mock.push_response(
            "DeleteSupport",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        let fixed = sup.create_support_fixed()?;
        assert_eq!(fixed, SupportId(1));
        let spring = sup.create_support_fixed_but(
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            [100.0, 100.0, 100.0, 0.0, 0.0, 0.0],
        )?;
        assert_eq!(spring, SupportId(2));
        sup.assign_support_to_nodes(&[NodeId(1), NodeId(2)], fixed)?;
        sup_mock.set_handler("AssignSupportToEntityList", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::InByRef(ComValue::I32Array(entities)),
                ] if *entities == [1, 2]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            })
        })?;
        sup.assign_support_to_entity_list(fixed, &[1, 2])?;
        sup.delete_support(spring)?;
        Ok(())
    }

    #[test]
    fn handles_support_metadata_and_info_ex() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.push_response(
            "GetSupportUniqueID",
            Ok(InvokeResult {
                return_value: ComValue::String("sup-guid-1".to_string()),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportUniqueID",
            Ok(InvokeResult {
                return_value: ComValue::String(String::new()),
                out_values: vec![],
            }),
        )?;
        sup_mock.set_handler("SetSupportUniqueID", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::In(ComValue::String(uid)),
                ] if uid == "sup-guid-2"
            ));
            Ok(InvokeResult {
                return_value: ComValue::Empty,
                out_values: vec![],
            })
        })?;
        sup_mock.push_response(
            "GetSupportName",
            Ok(InvokeResult {
                return_value: ComValue::String("S1".to_string()),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportName",
            Ok(InvokeResult {
                return_value: ComValue::String(String::new()),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportInformationEx",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::I32(3),
                    ComValue::I32(14),
                    ComValue::I32Array(vec![-1, 0, -1, 0, 0, 0]),
                    ComValue::F64Array(vec![500.0, 0.0, 500.0, 0.0, 0.0, 0.0]),
                ],
            }),
        )?;
        sup_mock.push_response(
            "GetSupportInformationEx",
            Ok(InvokeResult {
                return_value: ComValue::Bool(false),
                out_values: vec![
                    ComValue::I32(0),
                    ComValue::I32(0),
                    ComValue::I32Array(vec![0; 6]),
                    ComValue::F64Array(vec![0.0; 6]),
                ],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        assert_eq!(sup.support_unique_id(1)?, Some("sup-guid-1".to_string()));
        assert_eq!(sup.support_unique_id(99)?, None);
        sup.set_support_unique_id(2, "sup-guid-2")?;
        assert_eq!(sup.support_name(1)?, Some("S1".to_string()));
        assert_eq!(sup.support_name(99)?, None);
        assert_eq!(
            sup.support_information_ex(1)?,
            Some(SupportInfoEx {
                support_id: SupportId(3),
                kind: SupportType::CompressionOnlySpring,
                releases: [-1, 0, -1, 0, 0, 0],
                springs: [500.0, 0.0, 500.0, 0.0, 0.0, 0.0],
            })
        );
        assert_eq!(sup.support_information_ex(99)?, None);
        Ok(())
    }

    #[test]
    fn creates_inclined_supports() -> Result<()> {
        use crate::types::Point3;

        let sup_mock = MockObject::new("OSSupport");
        sup_mock.set_handler("CreateInclinedSupport", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::In(ComValue::I32(5)),
                    InvokeArg::InByRef(ComValue::F64Array(coord)),
                    InvokeArg::InByRef(ComValue::F64Array(releases)),
                    InvokeArg::InByRef(ComValue::F64Array(springs)),
                ] if *coord == [0.0, 0.0, 0.0]
                    && *releases == [0.0, 1.0, 0.0, 0.0, 0.0, 0.0]
                    && *springs == [0.01, 0.02, 0.0, 0.0, 0.0, 0.0]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(4),
                out_values: vec![],
            })
        })?;
        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        let inc = sup.create_inclined_support(
            InclinedSupportType::Fixed,
            InclinedReference::Node(NodeId(5)),
            [0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            [0.01, 0.02, 0.0, 0.0, 0.0, 0.0],
        )?;
        assert_eq!(inc, SupportId(4));

        sup_mock.set_handler("CreateInclinedSupport", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(3)),
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::InByRef(ComValue::F64Array(coord)),
                    InvokeArg::InByRef(ComValue::F64Array(_)),
                    InvokeArg::InByRef(ComValue::F64Array(_)),
                ] if *coord == [10.0, 0.0, 5.0]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(7),
                out_values: vec![],
            })
        })?;
        let inc_pt = sup.create_inclined_support(
            InclinedSupportType::FixedBut,
            InclinedReference::GlobalPoint(Point3::new(10.0, 0.0, 5.0)),
            [0.0; 6],
            [0.0; 6],
        )?;
        assert_eq!(inc_pt, SupportId(7));

        sup_mock.set_handler("CreateInclinedSupport", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::InByRef(ComValue::F64Array(coord)),
                    InvokeArg::InByRef(ComValue::F64Array(_)),
                    InvokeArg::InByRef(ComValue::F64Array(_)),
                ] if *coord == [1.0, 2.0, 3.0]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(10),
                out_values: vec![],
            })
        })?;
        let inc_rel = sup.create_inclined_support(
            InclinedSupportType::Pinned,
            InclinedReference::RelativeOffset(Point3::new(1.0, 2.0, 3.0)),
            [0.0; 6],
            [0.0; 6],
        )?;
        assert_eq!(inc_rel, SupportId(10));
        Ok(())
    }

    #[test]
    fn creates_and_configures_unilateral_springs() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.set_handler("CreateCompressionOnlySpring", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(1)),
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(5),
                out_values: vec![],
            })
        })?;
        sup_mock.set_handler("CreateTensionOnlySpring", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(0)),
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(6),
                out_values: vec![],
            })
        })?;
        sup_mock.set_handler("SetSupportSpringBehavior", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32Array(nodes)),
                    InvokeArg::In(ComValue::I32Array(flags)),
                ] if *nodes == [1, 2, 3] && *flags == [1, 0, 1]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(0),
                out_values: vec![],
            })
        })?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        let comp = sup.create_compression_only_spring(SpringAxes::new(true, false, true))?;
        assert_eq!(comp, SupportId(5));
        let tens = sup.create_tension_only_spring(SpringAxes::new(false, true, false))?;
        assert_eq!(tens, SupportId(6));

        sup.set_support_spring_behavior(
            SpringBehavior::TensionOnly,
            &[NodeId(1), NodeId(2), NodeId(3)],
            SpringAxes::new(true, false, true),
        )?;
        // Empty node slice short-circuits without invoking COM.
        sup.set_support_spring_behavior(
            SpringBehavior::CompressionOnly,
            &[],
            SpringAxes::new(true, true, true),
        )?;
        Ok(())
    }

    #[test]
    fn manages_elastic_mats() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.set_handler("CreateElasticMat", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(5)),
                    InvokeArg::In(ComValue::F64(s)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(1)),
                ] if (*s - 20.0).abs() < f64::EPSILON
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(4),
                out_values: vec![],
            })
        })?;
        sup_mock.push_response(
            "GetCountOfElasticMat",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        let detail_res = InvokeResult {
            return_value: ComValue::I32(1),
            out_values: vec![
                ComValue::I32(5),
                ComValue::F64(20.0),
                ComValue::I32(1),
                ComValue::I32(1),
                ComValue::I32(2),
            ],
        };
        sup_mock.push_response("GetElasticMatDetail", Ok(detail_res.clone()))?;
        sup_mock.push_response("GetElasticMatDetail", Ok(detail_res))?;
        sup_mock.set_handler("GetElasticMatAssignmentList", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(4)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 2,
                    },
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32Array(vec![10, 11])],
            })
        })?;
        sup_mock.push_response(
            "RemoveElasticMatFromNode",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "RemoveElasticMat",
            Ok(InvokeResult {
                return_value: ComValue::I32(-1),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        let em = sup.create_elastic_mat(
            SupportDirection::ZOnly,
            20.0,
            false,
            MatSpringType::CompressionOnly,
        )?;
        assert_eq!(em, SupportId(4));
        assert_eq!(sup.elastic_mat_count()?, 1);
        assert_eq!(
            sup.elastic_mat_detail(em)?,
            ElasticMatDetail {
                direction: SupportDirection::ZOnly,
                subgrade: 20.0,
                print_influence: true,
                spring_type: MatSpringType::CompressionOnly,
                node_count: 2,
            }
        );
        assert_eq!(
            sup.elastic_mat_assigned_nodes(em)?,
            vec![NodeId(10), NodeId(11)]
        );
        sup.remove_elastic_mat_from_node(10)?;
        sup.remove_elastic_mat(em)?;
        Ok(())
    }

    #[test]
    fn manages_plate_mats() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.set_handler("CreatePlateMat", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::In(ComValue::F64Array(subs)),
                    InvokeArg::In(ComValue::I32(0)),
                    InvokeArg::In(ComValue::I32(1)),
                ] if *subs == [20.0, 30.0, 40.0]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(8),
                out_values: vec![],
            })
        })?;
        sup_mock.push_response(
            "GetCountOfPlateMat",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "GetPlateMatSupportId",
            Ok(InvokeResult {
                return_value: ComValue::I32(8),
                out_values: vec![],
            }),
        )?;
        let detail_res = InvokeResult {
            return_value: ComValue::Bool(true),
            out_values: vec![
                ComValue::I32(2),
                ComValue::F64(20.0),
                ComValue::F64(30.0),
                ComValue::F64(40.0),
                ComValue::I32(1),
                ComValue::I32(2),
                ComValue::I32(0),
            ],
        };
        sup_mock.push_response("GetPlateMatDetail", Ok(detail_res.clone()))?;
        sup_mock.push_response("GetPlateMatDetail", Ok(detail_res))?;
        sup_mock.push_response(
            "RemovePlateMatFromPlate",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "RemovePlateMat",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        let pm = sup.create_plate_mat(
            SupportDirection::Z,
            PlateMatSubgrades::Directional([20.0, 30.0, 40.0]),
            false,
            MatSpringType::CompressionOnly,
        )?;
        assert_eq!(pm, SupportId(8));
        assert_eq!(sup.plate_mat_count()?, 1);
        assert_eq!(sup.plate_mat_support_id(0)?, SupportId(8));
        assert_eq!(
            sup.plate_mat_detail(pm)?,
            PlateMatDetail {
                direction: SupportDirection::Z,
                subgrades: [20.0, 30.0, 40.0],
                print_influence: true,
                spring_type: MatSpringType::MultiLinear,
                plate_count: 0,
            }
        );
        // Zero plate count short-circuits without invoking GetPlateMatAssignmentList.
        assert_eq!(sup.plate_mat_assigned_plates(pm)?, Vec::<PlateId>::new());
        sup.remove_plate_mat_from_plate(56)?;
        sup.remove_plate_mat(pm)?;
        Ok(())
    }

    #[test]
    fn creates_uniform_plate_mat_and_queries_assigned_plates() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.set_handler("CreatePlateMat", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(6)),
                    InvokeArg::In(ComValue::F64(s)),
                    InvokeArg::In(ComValue::I32(1)),
                    InvokeArg::In(ComValue::I32(0)),
                ] if (*s - 25.0).abs() < f64::EPSILON
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(11),
                out_values: vec![],
            })
        })?;
        sup_mock.push_response(
            "GetPlateMatDetail",
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![
                    ComValue::I32(6),
                    ComValue::F64(25.0),
                    ComValue::F64(25.0),
                    ComValue::F64(25.0),
                    ComValue::I32(1),
                    ComValue::I32(0),
                    ComValue::I32(2),
                ],
            }),
        )?;
        sup_mock.set_handler("GetPlateMatAssignmentList", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(11)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 2,
                    },
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::Bool(true),
                out_values: vec![ComValue::I32Array(vec![101, 102])],
            })
        })?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;
        let pm_uniform = sup.create_plate_mat(
            SupportDirection::All,
            PlateMatSubgrades::Uniform(25.0),
            true,
            MatSpringType::None,
        )?;
        assert_eq!(pm_uniform, SupportId(11));
        assert_eq!(
            sup.plate_mat_assigned_plates(pm_uniform)?,
            vec![PlateId(101), PlateId(102)]
        );
        Ok(())
    }

    #[test]
    fn manages_elastic_footings() -> Result<()> {
        let sup_mock = MockObject::new("OSSupport");
        sup_mock.set_handler("CreateElasticFooting", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::F64(l)),
                    InvokeArg::In(ComValue::F64(w)),
                    InvokeArg::In(ComValue::I32(2)),
                    InvokeArg::In(ComValue::F64(s)),
                ] if (*l - 5.0).abs() < f64::EPSILON
                    && (*w - 6.0).abs() < f64::EPSILON
                    && (*s - 20.0).abs() < f64::EPSILON
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(9),
                out_values: vec![],
            })
        })?;
        sup_mock.push_response(
            "GetCountOfElasticFooting",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        let detail_res = InvokeResult {
            return_value: ComValue::I32(1),
            out_values: vec![
                ComValue::F64(5.0),
                ComValue::F64(6.0),
                ComValue::I32(2),
                ComValue::F64(20.0),
                ComValue::I32(2),
            ],
        };
        sup_mock.push_response("GetElasticFootingDetail", Ok(detail_res.clone()))?;
        sup_mock.push_response("GetElasticFootingDetail", Ok(detail_res))?;
        sup_mock.set_handler("GetElasticFootingAssignmentList", |args| {
            assert!(matches!(
                args,
                [
                    InvokeArg::In(ComValue::I32(9)),
                    InvokeArg::OutArray {
                        kind: ArrayOutKind::I32,
                        len: 2,
                    },
                ]
            ));
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![ComValue::I32Array(vec![1, 2])],
            })
        })?;
        sup_mock.push_response(
            "RemoveElasticFootingFromNode",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;
        sup_mock.push_response(
            "RemoveElasticFooting",
            Ok(InvokeResult {
                return_value: ComValue::I32(1),
                out_values: vec![],
            }),
        )?;

        let staad = setup_staad_with_support(&sup_mock)?;
        let sup = staad.support()?;

        let ef = sup.create_elastic_footing(5.0, 6.0, SupportDirection::Z, 20.0)?;
        assert_eq!(ef, SupportId(9));
        assert_eq!(sup.elastic_footing_count()?, 1);
        assert_eq!(
            sup.elastic_footing_detail(ef)?,
            ElasticFootingDetail {
                length: 5.0,
                width: 6.0,
                direction: SupportDirection::Z,
                subgrade: 20.0,
                node_count: 2,
            }
        );
        assert_eq!(
            sup.elastic_footing_assigned_nodes(ef)?,
            vec![NodeId(1), NodeId(2)]
        );
        sup.remove_elastic_footing_from_node(2)?;
        sup.remove_elastic_footing(ef)?;
        Ok(())
    }
}

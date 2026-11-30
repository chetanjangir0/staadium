//! Member specifications, releases, offsets, control-dependent relations, and fire-proofing.

use crate::error::{Error, Result};
use crate::helpers::{
    check_optional_status, check_truthy_status, query_count, query_count_with_args,
    query_presized_i32_list, vec_into_fixed,
};
use crate::transport::{ArrayOutKind, ComValue, InvokeArg, ScalarOutKind};
use crate::types::{
    BeamId, CableSpecKind, CableTensionEnd, ControlDependentRigidType, CoordinateSystem,
    FireProofingData, FireProofingSpecDetails, FireProofingSpecId, FireProofingType, MemberEnd,
    MemberReleaseSpec, MemberReleaseSpecEx, MemberSpecCode, MemberSpecId, NodeId, Point3,
};

use super::Property;

impl Property {
    /// Assigns member specification `spec` to one or more `beams`.
    #[doc(alias = "AssignMemberSpecToBeam")]
    pub fn assign_member_spec_to_beams(
        &self,
        beams: &[BeamId],
        spec: impl Into<MemberSpecId>,
    ) -> Result<()> {
        if beams.is_empty() {
            return Ok(());
        }
        let raw_beams: Vec<i32> = beams.iter().map(|b| b.get()).collect();
        self.invoke_truthy(
            "AssignMemberSpecToBeam",
            &[
                InvokeArg::InByRef(ComValue::I32Array(raw_beams)),
                InvokeArg::In(ComValue::I32(spec.into().get())),
            ],
        )
    }

    /// Deletes member specification `spec` from the model.
    #[doc(alias = "DeleteMemberSpec")]
    pub fn delete_member_spec(&self, spec: impl Into<MemberSpecId>) -> Result<()> {
        self.invoke_truthy(
            "DeleteMemberSpec",
            &[InvokeArg::In(ComValue::I32(spec.into().get()))],
        )
    }

    /// Returns the member specification category attached to `beam`.
    #[doc(alias = "GetMemberSpecCode")]
    pub fn member_spec_code(&self, beam: impl Into<BeamId>) -> Result<MemberSpecCode> {
        let res = self.inner.invoke(
            "GetMemberSpecCode",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_optional_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetMemberSpecCode", 1)?;
        Ok(MemberSpecCode::from_code(
            outs[0].as_i32("GetMemberSpecCode")?,
        ))
    }

    /// Creates a member end offset specification (`Global` or `Local`) and returns its [`MemberSpecId`].
    #[doc(alias = "CreateMemberOffsetSpec")]
    pub fn create_member_offset_spec(
        &self,
        end: MemberEnd,
        coords: CoordinateSystem,
        offset: Point3,
    ) -> Result<MemberSpecId> {
        self.query_spec_id(
            "CreateMemberOffsetSpec",
            &[
                InvokeArg::In(ComValue::I32(end.as_code())),
                InvokeArg::In(ComValue::I32(coords.as_code())),
                InvokeArg::In(ComValue::F64(offset.x)),
                InvokeArg::In(ComValue::F64(offset.y)),
                InvokeArg::In(ComValue::F64(offset.z)),
            ],
        )
    }

    /// Returns the global `(x, y, z)` end offset assigned to `beam` at `end`.
    #[doc(alias = "GetMemberGlobalOffSet")]
    pub fn member_global_offset(&self, beam: impl Into<BeamId>, end: MemberEnd) -> Result<Point3> {
        let [x, y, z] = self.query_f64_scalars(
            "GetMemberGlobalOffSet",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
            ],
        )?;
        Ok(Point3::new(x, y, z))
    }

    /// Returns the local `(x, y, z)` end offset assigned to `beam` at `end`.
    #[doc(alias = "GetMemberLocalOffSet")]
    pub fn member_local_offset(&self, beam: impl Into<BeamId>, end: MemberEnd) -> Result<Point3> {
        let [x, y, z] = self.query_f64_scalars(
            "GetMemberLocalOffSet",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
            ],
        )?;
        Ok(Point3::new(x, y, z))
    }

    /// Removes the member offset specification from `beam` at `end`.
    #[doc(alias = "RemoveMemberOffsetSpecFromBeam")]
    pub fn remove_member_offset_spec_from_beam(
        &self,
        beam: impl Into<BeamId>,
        end: MemberEnd,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberOffsetSpecFromBeam",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
            ],
        )
    }

    /// Creates a member release specification for `[FX, FY, FZ, MX, MY, MZ]` at `end`.
    #[doc(alias = "CreateMemberReleaseSpec")]
    pub fn create_member_release_spec(
        &self,
        end: MemberEnd,
        releases: [bool; 6],
        spring_constants: [f64; 6],
    ) -> Result<MemberSpecId> {
        let raw_releases: Vec<i32> = releases.into_iter().map(i32::from).collect();
        self.query_spec_id(
            "CreateMemberReleaseSpec",
            &[
                InvokeArg::In(ComValue::I32(end.as_code())),
                InvokeArg::InByRef(ComValue::I32Array(raw_releases)),
                InvokeArg::InByRef(ComValue::F64Array(spring_constants.to_vec())),
            ],
        )
    }

    /// Creates a partial rotational/translational release specification for `[MX, MY, MZ]` / `[FX, FY, FZ]` at `end`.
    #[doc(alias = "CreateMemberPartialReleaseSpec")]
    pub fn create_member_partial_release_spec(
        &self,
        end: MemberEnd,
        releases: [bool; 3],
        factors: [f64; 3],
    ) -> Result<MemberSpecId> {
        let raw_releases: Vec<i32> = releases.into_iter().map(i32::from).collect();
        self.query_spec_id(
            "CreateMemberPartialReleaseSpec",
            &[
                InvokeArg::In(ComValue::I32(end.as_code())),
                InvokeArg::InByRef(ComValue::I32Array(raw_releases)),
                InvokeArg::InByRef(ComValue::F64Array(factors.to_vec())),
            ],
        )
    }

    /// Returns the release flags and spring constants assigned to `beam` at `end`.
    #[doc(alias = "GetMemberReleaseSpec")]
    pub fn member_release_spec(
        &self,
        beam: impl Into<BeamId>,
        end: MemberEnd,
    ) -> Result<MemberReleaseSpec> {
        let res = self.inner.invoke(
            "GetMemberReleaseSpec",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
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
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetMemberReleaseSpec", 2)?;
        let spring_constants = vec_into_fixed(
            outs.remove(1).into_f64_array("GetMemberReleaseSpec")?,
            "GetMemberReleaseSpec",
        )?;
        let releases = vec_into_fixed(
            outs.remove(0).into_i32_array("GetMemberReleaseSpec")?,
            "GetMemberReleaseSpec",
        )?;
        Ok(MemberReleaseSpec {
            releases,
            spring_constants,
        })
    }

    /// Returns extended release flags, spring constants, and partial moment release factors for `beam` at `end`.
    #[doc(alias = "GetMemberReleaseSpecEx")]
    pub fn member_release_spec_ex(
        &self,
        beam: impl Into<BeamId>,
        end: MemberEnd,
    ) -> Result<MemberReleaseSpecEx> {
        let res = self.inner.invoke(
            "GetMemberReleaseSpecEx",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::I32,
                    len: 6,
                },
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 6,
                },
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutArray {
                    kind: ArrayOutKind::F64,
                    len: 3,
                },
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, mut outs) = res.into_out_values("GetMemberReleaseSpecEx", 4)?;
        let rotational_factors = vec_into_fixed(
            outs.remove(3).into_f64_array("GetMemberReleaseSpecEx")?,
            "GetMemberReleaseSpecEx",
        )?;
        let partial_moment_factor = outs[2].as_f64("GetMemberReleaseSpecEx")?;
        let spring_constants = vec_into_fixed(
            outs.remove(1).into_f64_array("GetMemberReleaseSpecEx")?,
            "GetMemberReleaseSpecEx",
        )?;
        let releases = vec_into_fixed(
            outs.remove(0).into_i32_array("GetMemberReleaseSpecEx")?,
            "GetMemberReleaseSpecEx",
        )?;
        Ok(MemberReleaseSpecEx {
            releases,
            spring_constants,
            partial_moment_factor,
            rotational_factors,
        })
    }

    /// Deletes the member release specification on `beam` at `end`.
    #[doc(alias = "DeleteMemberReleaseSpec")]
    pub fn delete_member_release_spec(
        &self,
        beam: impl Into<BeamId>,
        end: MemberEnd,
    ) -> Result<()> {
        self.invoke_truthy(
            "DeleteMemberReleaseSpec",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
            ],
        )
    }

    /// Removes the member release specification from `beam` at `end`.
    #[doc(alias = "RemoveMemberReleaseSpecFromBeam")]
    pub fn remove_member_release_spec_from_beam(
        &self,
        beam: impl Into<BeamId>,
        end: MemberEnd,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberReleaseSpecFromBeam",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(end.as_code())),
            ],
        )
    }

    /// Creates a `MEMBER TRUSS` specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateMemberTrussSpec")]
    pub fn create_member_truss_spec(&self) -> Result<MemberSpecId> {
        self.query_spec_id("CreateMemberTrussSpec", &[])
    }

    /// Removes the `MEMBER TRUSS` specification from `beam`.
    #[doc(alias = "RemoveMemberTrussSpecFromBeam")]
    pub fn remove_member_truss_spec_from_beam(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberTrussSpecFromBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Creates an `INACTIVE` member specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateMemberInactiveSpec")]
    pub fn create_member_inactive_spec(&self) -> Result<MemberSpecId> {
        self.query_spec_id("CreateMemberInactiveSpec", &[])
    }

    /// Removes the `INACTIVE` specification from `beam`.
    #[doc(alias = "RemoveMemberInactiveSpecFromBeam")]
    pub fn remove_member_inactive_spec_from_beam(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberInactiveSpecFromBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Returns the total number of inactive members in the model.
    #[doc(alias = "GetInactiveMemberCount")]
    pub fn inactive_member_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetInactiveMemberCount")
    }

    /// Returns the IDs of all inactive members in the model.
    #[doc(alias = "GetInactiveMemberList")]
    pub fn inactive_member_ids(&self) -> Result<Vec<BeamId>> {
        query_presized_i32_list(
            &*self.inner,
            "GetInactiveMemberCount",
            "GetInactiveMemberList",
        )
        .map(|ids| ids.into_iter().map(BeamId).collect())
    }

    /// Creates a `MEMBER TENSION` specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateMemberTensionSpec")]
    pub fn create_member_tension_spec(&self) -> Result<MemberSpecId> {
        self.query_spec_id("CreateMemberTensionSpec", &[])
    }

    /// Removes the `MEMBER TENSION` specification from `beam`.
    #[doc(alias = "RemoveMemberTensionSpecFromBeam")]
    pub fn remove_member_tension_spec_from_beam(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberTensionSpecFromBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Creates a `MEMBER COMPRESSION` specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateMemberCompressionSpec")]
    pub fn create_member_compression_spec(&self) -> Result<MemberSpecId> {
        self.query_spec_id("CreateMemberCompressionSpec", &[])
    }

    /// Removes the `MEMBER COMPRESSION` specification from `beam`.
    #[doc(alias = "RemoveMemberCompressionSpecFromBeam")]
    pub fn remove_member_compression_spec_from_beam(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberCompressionSpecFromBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Creates a `MEMBER IGNORE STIFFNESS` specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateMemberIgnoreStiffSpec")]
    pub fn create_member_ignore_stiff_spec(&self) -> Result<MemberSpecId> {
        self.query_spec_id("CreateMemberIgnoreStiffSpec", &[])
    }

    /// Removes the `MEMBER IGNORE STIFFNESS` specification from `beam`.
    #[doc(alias = "RemoveMemberIgnoreStiffSpecFromBeam")]
    pub fn remove_member_ignore_stiff_spec_from_beam(&self, beam: impl Into<BeamId>) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberIgnoreStiffSpecFromBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }

    /// Creates a `MEMBER CABLE` specification and returns its [`MemberSpecId`].
    #[doc(alias = "CreateMemberCableSpec")]
    pub fn create_member_cable_spec(
        &self,
        kind: CableSpecKind,
        value: f64,
    ) -> Result<MemberSpecId> {
        self.query_spec_id(
            "CreateMemberCableSpec",
            &[
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::F64(value)),
            ],
        )
    }

    /// Creates an extended `MEMBER CABLE` specification with tension end and self-weight factors.
    #[doc(alias = "CreateMemberCableSpecEx")]
    pub fn create_member_cable_spec_ex(
        &self,
        kind: CableSpecKind,
        value: f64,
        tension_end: CableTensionEnd,
        self_weight_factors: Point3,
    ) -> Result<MemberSpecId> {
        self.query_spec_id(
            "CreateMemberCableSpecEx",
            &[
                InvokeArg::In(ComValue::I32(kind.as_code())),
                InvokeArg::In(ComValue::F64(value)),
                InvokeArg::In(ComValue::I32(tension_end.as_code())),
                InvokeArg::In(ComValue::F64(self_weight_factors.x)),
                InvokeArg::In(ComValue::F64(self_weight_factors.y)),
                InvokeArg::In(ComValue::F64(self_weight_factors.z)),
            ],
        )
    }

    /// Removes the `MEMBER CABLE` specification from `beam`.
    #[doc(alias = "RemoveMemberCableSpecFromBeam")]
    pub fn remove_member_cable_spec_from_beam(
        &self,
        beam: impl Into<BeamId>,
        kind: CableSpecKind,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberCableSpecFromBeam",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::In(ComValue::I32(kind.as_code())),
            ],
        )
    }

    /// Adds a control/dependent (master/slave) joint relation between `control_node` and `dependent_nodes`.
    #[doc(alias = "AddControlDependentRelation")]
    pub fn add_control_dependent_relation(
        &self,
        control_node: impl Into<NodeId>,
        rigid_type: ControlDependentRigidType,
        dependent_nodes: &[NodeId],
    ) -> Result<()> {
        if dependent_nodes.is_empty() {
            return Err(Error::InvalidArgument {
                parameter: "dependent_nodes",
                reason: "dependent_nodes must not be empty".to_string(),
            });
        }
        let (mode, [fx, fy, fz, mx, my, mz]) = rigid_type.as_codes();
        let raw_nodes: Vec<i32> = dependent_nodes.iter().map(|n| n.get()).collect();
        self.invoke_truthy(
            "AddControlDependentRelation",
            &[
                InvokeArg::In(ComValue::I32(control_node.into().get())),
                InvokeArg::In(ComValue::I32(mode)),
                InvokeArg::In(ComValue::I32(fx)),
                InvokeArg::In(ComValue::I32(fy)),
                InvokeArg::In(ComValue::I32(fz)),
                InvokeArg::In(ComValue::I32(mx)),
                InvokeArg::In(ComValue::I32(my)),
                InvokeArg::In(ComValue::I32(mz)),
                InvokeArg::InByRef(ComValue::I32Array(raw_nodes)),
            ],
        )
    }

    /// Deletes all control/dependent joint specifications from the model.
    #[doc(alias = "DeleteAllControlDependentRelations")]
    pub fn delete_all_control_dependent_relations(&self) -> Result<()> {
        let res = self
            .inner
            .invoke("DeleteAllControlDependentRelations", &[])?;
        crate::helpers::check_com_bool_return(
            &res.return_value,
            "DeleteAllControlDependentRelations",
        )
    }

    /// Returns the number of fire-proofed beams in the model.
    #[doc(alias = "GetFireProofedBeamCount")]
    pub fn fire_proofed_beam_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetFireProofedBeamCount")
    }

    /// Returns the IDs of all fire-proofed beams in the model.
    #[doc(alias = "GetFireProofedBeamList")]
    pub fn fire_proofed_beam_ids(&self) -> Result<Vec<BeamId>> {
        self.query_count_backed_beam_list(
            "GetFireProofedBeamCount",
            "GetFireProofedBeamList",
            &[],
            true,
        )
    }

    /// Returns fire-proofing data assigned to `beam`.
    #[doc(alias = "GetFireProofDataForBeam")]
    pub fn fire_proof_data_for_beam(&self, beam: impl Into<BeamId>) -> Result<FireProofingData> {
        let res = self.inner.invoke(
            "GetFireProofDataForBeam",
            &[
                InvokeArg::In(ComValue::I32(beam.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetFireProofDataForBeam", 3)?;
        Ok(FireProofingData {
            fire_proof_type: FireProofingType::from_code(
                outs[0].as_i32("GetFireProofDataForBeam")?,
            ),
            thickness: outs[1].as_f64("GetFireProofDataForBeam")?,
            density: outs[2].as_f64("GetFireProofDataForBeam")?,
        })
    }

    /// Returns the total number of distinct fire-proofing specifications in the model.
    #[doc(alias = "GetFireProofingSpecCount")]
    pub fn fire_proofing_spec_count(&self) -> Result<usize> {
        query_count(&*self.inner, "GetFireProofingSpecCount")
    }

    /// Returns the details and assigned beam count for fire-proofing specification `spec`.
    #[doc(alias = "GetFireProofingSpecDetails")]
    pub fn fire_proofing_spec_details(
        &self,
        spec: impl Into<FireProofingSpecId>,
    ) -> Result<FireProofingSpecDetails> {
        let res = self.inner.invoke(
            "GetFireProofingSpecDetails",
            &[
                InvokeArg::In(ComValue::I32(spec.into().get())),
                InvokeArg::OutScalar(ScalarOutKind::I32),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::F64),
                InvokeArg::OutScalar(ScalarOutKind::I32),
            ],
        )?;
        check_truthy_status(&res.return_value)?;
        let (_, outs) = res.into_out_values("GetFireProofingSpecDetails", 4)?;
        let raw_count = Error::check_status(outs[3].as_i32("GetFireProofingSpecDetails")?)?;
        let assigned_beam_count =
            usize::try_from(raw_count).map_err(|_| Error::from_openstaad_code(-1))?;
        Ok(FireProofingSpecDetails {
            data: FireProofingData {
                fire_proof_type: FireProofingType::from_code(
                    outs[0].as_i32("GetFireProofingSpecDetails")?,
                ),
                thickness: outs[1].as_f64("GetFireProofingSpecDetails")?,
                density: outs[2].as_f64("GetFireProofingSpecDetails")?,
            },
            assigned_beam_count,
        })
    }

    /// Returns the number of beams assigned to fire-proofing specification `spec`.
    #[doc(alias = "GetFireProofingSpecAssignedBeamCount")]
    pub fn fire_proofing_spec_assigned_beam_count(
        &self,
        spec: impl Into<FireProofingSpecId>,
    ) -> Result<usize> {
        query_count_with_args(
            &*self.inner,
            "GetFireProofingSpecAssignedBeamCount",
            &[InvokeArg::In(ComValue::I32(spec.into().get()))],
        )
    }

    /// Returns the IDs of all beams assigned to fire-proofing specification `spec`.
    #[doc(alias = "GetFireProofingSpecAssignedBeamList")]
    pub fn fire_proofing_spec_assigned_beams(
        &self,
        spec: impl Into<FireProofingSpecId>,
    ) -> Result<Vec<BeamId>> {
        self.query_count_backed_beam_list(
            "GetFireProofingSpecAssignedBeamCount",
            "GetFireProofingSpecAssignedBeamList",
            &[InvokeArg::In(ComValue::I32(spec.into().get()))],
            true,
        )
    }

    /// Creates a member fire-proofing specification and returns its [`FireProofingSpecId`].
    #[doc(alias = "CreateMemberFireProofingSpec")]
    pub fn create_member_fire_proofing_spec(
        &self,
        fire_proof_type: FireProofingType,
        thickness: f64,
        density: f64,
    ) -> Result<FireProofingSpecId> {
        let res = self.inner.invoke(
            "CreateMemberFireProofingSpec",
            &[
                InvokeArg::In(ComValue::I32(fire_proof_type.as_code())),
                InvokeArg::In(ComValue::F64(thickness)),
                InvokeArg::In(ComValue::F64(density)),
            ],
        )?;
        let id = Error::check_status(res.return_value.as_i32("CreateMemberFireProofingSpec")?)?;
        Ok(FireProofingSpecId(id))
    }

    /// Removes the fire-proofing specification from `beam`.
    #[doc(alias = "RemoveMemberFireProofingSpecFromBeam")]
    pub fn remove_member_fire_proofing_spec_from_beam(
        &self,
        beam: impl Into<BeamId>,
    ) -> Result<()> {
        self.invoke_truthy(
            "RemoveMemberFireProofingSpecFromBeam",
            &[InvokeArg::In(ComValue::I32(beam.into().get()))],
        )
    }
}

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReferentRevision {
    pub id: ReferentRevisionId,
    pub referent: ReferentId,
    #[serde(deserialize_with = "required_option")]
    pub parent_revision: Option<ReferentRevisionId>,
    pub label: String,
    pub definition: String,
    pub at: DecisionContext,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContextSnapshot {
    schema_version: String,
    pub input: ContextInput,
    pub referents: Vec<ReferentRevision>,
}
impl ContextSnapshot {
    pub fn context(&self, project: &ProjectId) -> Result<ReferenceContext, FiniteError> {
        if self.schema_version != CONTEXT_SCHEMA {
            return Err(invalid("unsupported reference Context snapshot"));
        }
        ReferenceContext::new(
            project.clone(),
            &self
                .referents
                .iter()
                .map(|r| r.referent.clone())
                .collect::<Vec<_>>(),
            self.input.clone(),
        )
        .map_err(|e| invalid(e.to_string()))
    }
}
impl ReferenceWorkspace {
    pub fn referent(&self, id: &ReferentId) -> Result<&ReferentRevision, FiniteError> {
        if id.project_id() != &self.project_id {
            return Err(invalid("foreign Referent"));
        }
        self.referents
            .iter()
            .rev()
            .find(|r| &r.referent == id)
            .ok_or_else(|| invalid("Referent is not declared in this prefix"))
    }
    pub(in crate::finite) fn declare(
        &self,
        id: ReferentId,
        label: String,
        definition: String,
        at: DecisionContext,
    ) -> Result<Self, FiniteError> {
        if id.project_id() != &self.project_id {
            return Err(invalid("foreign Referent"));
        }
        if self.referents.iter().any(|r| r.referent == id) {
            return Err(invalid("Referent identity already declared"));
        }
        if self
            .referents
            .iter()
            .map(|r| &r.referent)
            .collect::<BTreeSet<_>>()
            .len()
            >= MAX_REFERENTS
        {
            return Err(invalid("Referent capacity"));
        }
        self.append_referent(id, None, label, definition, at)
    }
    pub(in crate::finite) fn update_referent(
        &self,
        id: ReferentId,
        expected: &ReferentRevisionId,
        label: String,
        definition: String,
        at: DecisionContext,
    ) -> Result<Self, FiniteError> {
        let current = self.referent(&id)?;
        if &current.id != expected {
            return Err(invalid("expected Referent revision mismatch"));
        }
        if current.label == label && current.definition == definition {
            return Err(invalid("Referent metadata has not changed"));
        }
        self.append_referent(id, Some(expected.clone()), label, definition, at)
    }
    fn append_referent(
        &self,
        id: ReferentId,
        parent: Option<ReferentRevisionId>,
        label: String,
        definition: String,
        at: DecisionContext,
    ) -> Result<Self, FiniteError> {
        self.check_context(&at)?;
        text(&label, "Referent label", 256)?;
        if definition.len() > 2048 {
            return Err(invalid("Referent definition too long"));
        }
        if self.referents.len() >= MAX_REFERENT_REVISIONS {
            return Err(invalid("Referent revision capacity"));
        }
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            referent: &'a ReferentId,
            parent_revision: &'a Option<ReferentRevisionId>,
            label: &'a str,
            definition: &'a str,
            at: &'a DecisionContext,
        }
        let revision = ReferentRevisionId::calculate(
            "telysta-referent-revision.v1",
            &Body {
                referent: &id,
                parent_revision: &parent,
                label: &label,
                definition: &definition,
                at: &at,
            },
        );
        let mut candidate = self.clone();
        candidate.referents.push(ReferentRevision {
            id: revision,
            referent: id,
            parent_revision: parent,
            label,
            definition,
            at,
        });
        Ok(candidate)
    }
    pub(in crate::finite) fn snapshot_context(
        &self,
        input: ContextInput,
    ) -> Result<ContextSnapshot, FiniteError> {
        let known: Vec<_> = self
            .referents
            .iter()
            .map(|r| r.referent.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let context = ReferenceContext::new(self.project_id.clone(), &known, input)
            .map_err(|e| invalid(e.to_string()))?;
        let input = context.input().clone();
        let refs: BTreeSet<_> = input
            .speaker
            .iter()
            .chain(input.addressee.iter())
            .chain(input.names.iter().map(|p| &p.referent))
            .collect();
        let referents = refs
            .into_iter()
            .map(|id| self.referent(id).cloned())
            .collect::<Result<Vec<_>, FiniteError>>()?;
        Ok(ContextSnapshot {
            schema_version: CONTEXT_SCHEMA.into(),
            input,
            referents,
        })
    }
}

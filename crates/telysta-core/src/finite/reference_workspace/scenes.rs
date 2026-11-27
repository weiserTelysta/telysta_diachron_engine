use super::super::canon::source_hash;
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewSceneSource {
    pub id: String,
    pub input: SampleInput,
    pub annotation: String,
    pub source: SourceBinding,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SceneSource {
    NewSource {
        source: NewSceneSource,
    },
    UseExistingSource {
        source_id: String,
        expected_source_hash: ObjectHash,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SceneLineRequest {
    pub id: LineId,
    pub source: SceneSource,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveScene {
    pub id: SceneId,
    #[serde(deserialize_with = "required_option")]
    pub expected_revision: Option<SceneRevisionId>,
    pub label: String,
    pub annotation: String,
    pub lines: Vec<SceneLineRequest>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SceneLine {
    pub id: LineId,
    pub source_id: String,
    pub source_hash: ObjectHash,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SceneRevision {
    pub id: SceneRevisionId,
    pub scene: SceneId,
    #[serde(deserialize_with = "required_option")]
    pub parent_revision: Option<SceneRevisionId>,
    pub label: String,
    pub annotation: String,
    pub lines: Vec<SceneLine>,
    pub at: DecisionContext,
}
impl ReferenceWorkspace {
    pub fn scene(&self, id: &SceneId) -> Option<&SceneRevision> {
        self.scenes.iter().rev().find(|r| &r.scene == id)
    }
    pub fn source(&self, id: &str) -> Option<&SampleRecord> {
        self.sources.iter().find(|r| r.id == id)
    }
    /// The transaction supplies the sole real source evaluator/resolver and
    /// chronological reservation set. Caller cached SourceRecords are not DTOs.
    pub(in crate::finite) fn save_scene(
        &self,
        request: &SaveScene,
        at: DecisionContext,
        reserved: &BTreeSet<String>,
        mut build: impl FnMut(&NewSceneSource) -> Result<SampleRecord, FiniteError>,
        mut resolve: impl FnMut(&str) -> Result<Option<SampleRecord>, FiniteError>,
    ) -> Result<Self, FiniteError> {
        self.check_context(&at)?;
        if request.id.project_id() != &self.project_id {
            return Err(invalid("foreign Scene"));
        }
        if self.scene(&request.id).map(|r| &r.id) != request.expected_revision.as_ref() {
            return Err(invalid("expected Scene revision mismatch"));
        }
        text(&request.label, "Scene label", 256)?;
        if request.annotation.len() > 2048 {
            return Err(invalid("Scene annotation too long"));
        }
        if request.lines.len() > MAX_SCENE_LINES || self.scenes.len() >= MAX_SCENE_REVISIONS {
            return Err(invalid("Scene line/revision capacity"));
        }
        if self.scene(&request.id).is_none()
            && self
                .scenes
                .iter()
                .map(|r| &r.scene)
                .collect::<BTreeSet<_>>()
                .len()
                >= MAX_SCENES
        {
            return Err(invalid("Scene capacity"));
        }
        let mut owners: BTreeMap<LineId, SceneId> = self
            .scenes
            .iter()
            .flat_map(|r| {
                r.lines
                    .iter()
                    .map(|line| (line.id.clone(), r.scene.clone()))
            })
            .collect();
        let mut seen = BTreeSet::new();
        let mut fresh = BTreeMap::new();
        for row in &request.lines {
            if row.id.project_id() != &self.project_id || !seen.insert(row.id.clone()) {
                return Err(invalid("foreign or duplicate Scene Line"));
            }
            if owners
                .get(&row.id)
                .is_some_and(|owner| owner != &request.id)
            {
                return Err(invalid("Line belongs to another Scene"));
            }
            owners.insert(row.id.clone(), request.id.clone());
            if let SceneSource::NewSource { source } = &row.source {
                text(&source.id, "Scene source id", 128)?;
                if source.annotation.len() > 2048 {
                    return Err(invalid("Scene source annotation too long"));
                }
                if reserved.contains(&source.id)
                    || self.source(&source.id).is_some()
                    || fresh.contains_key(&source.id)
                    || resolve(&source.id)?.is_some()
                {
                    return Err(invalid("Scene source identity cannot be reused"));
                }
                let record = build(source)?;
                if record.id != source.id
                    || record.input != source.input.normalized()?
                    || record.annotation != source.annotation
                {
                    return Err(invalid("source builder disagrees with input"));
                }
                fresh.insert(source.id.clone(), record);
            }
        }
        if owners.len() > MAX_LINES {
            return Err(invalid("Line cumulative capacity"));
        }
        let mut candidate = self.clone();
        let mut lines = vec![];
        for row in &request.lines {
            let (id, expected) = match &row.source {
                SceneSource::NewSource { source } => (&source.id, None),
                SceneSource::UseExistingSource {
                    source_id,
                    expected_source_hash,
                } => (source_id, Some(expected_source_hash)),
            };
            let existing = self.source(id);
            let external = resolve(id)?;
            if existing.zip(external.as_ref()).is_some_and(|(a, b)| a != b) {
                return Err(invalid("conflicting retained Scene and working source"));
            }
            let record = fresh
                .get(id)
                .or(existing)
                .or(external.as_ref())
                .ok_or_else(|| invalid("Scene requires an existing source"))?;
            if &record.id != id {
                return Err(invalid("Scene resolver disagrees with source identity"));
            }
            let hash = source_hash(record);
            if expected.is_some_and(|expected| expected != &hash) {
                return Err(invalid("Scene source hash mismatch"));
            }
            if let Some(prior) = candidate.source(id) {
                if prior != record {
                    return Err(invalid("same source id has different content"));
                }
            } else {
                if candidate.sources.len() >= MAX_SCENE_SOURCES {
                    return Err(invalid("Scene source cumulative capacity"));
                }
                candidate.sources.push(record.clone());
            }
            lines.push(SceneLine {
                id: row.id.clone(),
                source_id: id.clone(),
                source_hash: hash,
            });
        }
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            scene: &'a SceneId,
            parent_revision: &'a Option<SceneRevisionId>,
            label: &'a str,
            annotation: &'a str,
            lines: &'a [SceneLine],
            at: &'a DecisionContext,
        }
        let id = SceneRevisionId::calculate(
            "telysta-scene-revision.v1",
            &Body {
                scene: &request.id,
                parent_revision: &request.expected_revision,
                label: &request.label,
                annotation: &request.annotation,
                lines: &lines,
                at: &at,
            },
        );
        candidate.scenes.push(SceneRevision {
            id,
            scene: request.id.clone(),
            parent_revision: request.expected_revision.clone(),
            label: request.label.clone(),
            annotation: request.annotation.clone(),
            lines,
            at,
        });
        Ok(candidate)
    }
}

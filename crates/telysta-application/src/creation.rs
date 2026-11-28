//! Stateless ADR-016 catalog. Presets are editable author choices, not
//! linguistic claims or an alternative project creation authority.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use telysta_core::{
    preview::{
        phonology::{Features, Segment},
        sound_design::{grammar_requirements, RootShape, SoundDesign, SCHEMA},
        ProfileId,
    },
    CommandResponse,
};

pub const REQUEST_SCHEMA: &str = "telysta-language-creation-options-request.v1";
pub const RESPONSE_SCHEMA: &str = "telysta-language-creation-options-response.v1";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    schema_version: String,
}
#[derive(Debug, Serialize)]
pub struct CreationError {
    pub code: &'static str,
    pub message: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreationOptions {
    pub schema_version: &'static str,
    pub sounds: Vec<SoundOption>,
    pub profiles: Vec<ProfileOption>,
    pub root_shapes: Vec<RootShape>,
    pub min_weight: u16,
    pub max_weight: u16,
    pub default_generation: SoundDesign,
    pub presets: Vec<Preset>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundOption {
    pub id: Segment,
    pub symbol: &'static str,
    pub features: Features,
    pub is_vowel: bool,
    pub description: &'static str,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileOption {
    pub id: ProfileId,
    pub grammar_requirements: BTreeMap<Segment, BTreeSet<String>>,
}
#[derive(Debug, Serialize)]
pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub generation: SoundDesign,
}

fn description(sound: Segment) -> &'static str {
    use Segment::*;
    match sound {
        P => "清双唇塞音",
        T => "清齿龈塞音",
        K => "清软腭塞音",
        M => "浊双唇鼻音",
        N => "浊齿龈鼻音",
        S => "清齿龈擦音",
        A => "低央不圆唇元音（宽式转写 a）",
        I => "高前不圆唇元音",
        U => "高后圆唇元音",
        B => "浊双唇塞音",
        D => "浊齿龈塞音",
        G => "浊软腭塞音（IPA ɡ，转写 g）",
        L => "浊齿龈边近音",
        R => "浊齿龈颤音",
        E => "中高前不圆唇元音",
        O => "中高后圆唇元音",
    }
}
fn presets() -> Vec<Preset> {
    use RootShape::*;
    use Segment::*;
    let design = |phones: &[(Segment, u16)], shapes: &[(RootShape, u16)]| SoundDesign {
        schema_version: SCHEMA.into(),
        phonemes: phones.iter().copied().collect(),
        root_shapes: shapes.iter().copied().collect(),
    };
    vec![
        Preset {
            id: "varied.v1",
            label: "多样词根（推荐）",
            description: "可生成短词根、词尾辅音和词中辅音连缀。16 种音段采用相同权重。",
            generation: SoundDesign::all_sounds([
                (Cv, 2),
                (Cvc, 5),
                (Cvcv, 4),
                (Cvccv, 4),
                (Cvcvc, 4),
            ]),
        },
        Preset {
            id: "elven.v2",
            label: "精灵语 · 流音与多样词根",
            description:
                "保留 l/r 与 e/i 的偏好，并允许词尾辅音和词中连缀。可在高级声音参数中编辑。",
            generation: design(
                &[
                    (P, 2),
                    (T, 2),
                    (K, 2),
                    (M, 3),
                    (N, 3),
                    (S, 3),
                    (L, 4),
                    (R, 3),
                    (A, 4),
                    (I, 4),
                    (U, 3),
                    (E, 5),
                    (O, 4),
                ],
                &[(Cv, 1), (Cvc, 3), (Cvcv, 4), (Cvccv, 2), (Cvcvc, 2)],
            ),
        },
        Preset {
            id: "elven.v1",
            label: "精灵语原版 · 开放词根",
            description:
                "提高 l/r 与 e/i 的相对权重，偏好 CV/CVCV 裸词根。名称是可编辑的创作标签。",
            generation: design(
                &[
                    (P, 1),
                    (T, 1),
                    (K, 1),
                    (M, 3),
                    (N, 3),
                    (S, 3),
                    (L, 8),
                    (R, 6),
                    (A, 4),
                    (I, 6),
                    (U, 2),
                    (E, 8),
                    (O, 5),
                ],
                &[(Cv, 1), (Cvcv, 6)],
            ),
        },
        Preset {
            id: "northern.v1",
            label: "北方语 · 塞音与闭合词根",
            description:
                "提高塞音及 u/o 的相对权重，偏好 CVC 与含辅音连缀的裸词根。名称不代表地域语言定律。",
            generation: design(
                &[
                    (P, 4),
                    (T, 5),
                    (K, 5),
                    (M, 2),
                    (N, 3),
                    (S, 3),
                    (R, 4),
                    (L, 1),
                    (B, 2),
                    (D, 3),
                    (G, 3),
                    (A, 4),
                    (I, 2),
                    (U, 6),
                    (E, 1),
                    (O, 5),
                ],
                &[(Cvc, 5), (Cvccv, 4), (Cvcvc, 4), (Cvcv, 1)],
            ),
        },
    ]
}

/// No paths, seed, language generator, random draw or project store is used.
pub fn language_creation_options(
    raw: &str,
) -> Result<CommandResponse<CreationOptions>, CreationError> {
    if raw.len() > 256 {
        return Err(CreationError {
            code: "input_too_long",
            message: "参数目录请求过长。".into(),
        });
    }
    let request: Request = serde_json::from_str(raw).map_err(|e| CreationError {
        code: "invalid_request",
        message: e.to_string(),
    })?;
    if request.schema_version != REQUEST_SCHEMA {
        return Err(CreationError {
            code: "unsupported_schema",
            message: "不支持的参数目录版本。".into(),
        });
    }
    Ok(CommandResponse::new(
        "language_creation_options",
        CreationOptions {
            schema_version: RESPONSE_SCHEMA,
            sounds: Segment::CONFIGURABLE_ALL
                .into_iter()
                .map(|id| SoundOption {
                    id,
                    symbol: id.symbol(),
                    features: id.features(),
                    is_vowel: id.is_vowel(),
                    description: description(id),
                })
                .collect(),
            profiles: [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1]
                .into_iter()
                .map(|id| ProfileOption {
                    id,
                    grammar_requirements: grammar_requirements(id),
                })
                .collect(),
            root_shapes: RootShape::ALL.to_vec(),
            min_weight: 1,
            max_weight: 16,
            default_generation: SoundDesign::all_sounds([(RootShape::Cvcv, 1)]),
            presets: presets(),
        },
    ))
}

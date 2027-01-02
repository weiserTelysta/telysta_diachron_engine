/**
 * Typologically grounded natural-class series sound-change templates (`UX04` / `14L`).
 *
 * All DSL strings strictly adhere to `telysta-core::sound_change::SoundChangeRule::parse_minimal`
 * (parallel natural-class mappings, many-to-one mergers/deletions, comma-separated context classes,
 * simultaneous single-pass execution, longest-match first).
 */

export type NaturalClassCategory =
  | 'lenition_voicing'
  | 'palatal_assimilation'
  | 'vowel_shifts'
  | 'loss_debuccalization';

export interface NaturalClassRulePreset {
  id: string;
  category: NaturalClassCategory;
  nameZh: string;
  nameEn: string;
  example: string;
  rule: string;
  usesVowelClass: boolean;
  noteZh: string;
  noteEn: string;
}

export const NATURAL_CLASS_RULES: readonly NaturalClassRulePreset[] = [
  {
    id: 'nc_intervocalic_stop_voicing',
    category: 'lenition_voicing',
    nameZh: '元音间清塞音浊化（系列）',
    nameEn: 'Intervocalic stop voicing (series)',
    example: 'p,t,k → b,d,g / V_V',
    rule: 'p,t,k -> b,d,g / V _ V',
    usesVowelClass: true,
    noteZh: '西罗曼语经典弱化：元音间整套清塞音同步浊化（apa → aba, ata → ada, aka → aga）。',
    noteEn: 'Classic Western Romance lenition: voiceless stops voice simultaneously between vowels.',
  },
  {
    id: 'nc_intervocalic_spirantization',
    category: 'lenition_voicing',
    nameZh: '元音间浊塞音擦化（系列）',
    nameEn: 'Intervocalic stop spirantization (series)',
    example: 'b,d,g → β,ð,ɣ / V_V',
    rule: 'b,d,g -> β,ð,ɣ / V _ V',
    usesVowelClass: true,
    noteZh: '西班牙语/凯尔特语常见弱化：双唇/齿龈/软腭浊塞音在元音间先擦化为同部位擦音。',
    noteEn: 'Homorganic spirantization of voiced stops between vowels (e.g. Spanish / Celtic lenition).',
  },
  {
    id: 'nc_voiceless_stop_spirantization',
    category: 'lenition_voicing',
    nameZh: '清塞音擦化（格林式系列）',
    nameEn: 'Voiceless stop spirantization (Grimm-type)',
    example: 'p,t,k → f,θ,x',
    rule: 'p,t,k -> f,θ,x / * _ *',
    usesVowelClass: false,
    noteZh: '原始日耳曼语格林定律核心步骤：无条件清塞音整套转为同部位清擦音。',
    noteEn: 'Core Grimm-style chain shift: voiceless stops shift unconditionally to homorganic fricatives.',
  },
  {
    id: 'nc_word_final_devoicing',
    category: 'lenition_voicing',
    nameZh: '词尾阻塞音清化（系列）',
    nameEn: 'Word-final obstruent devoicing (series)',
    example: 'b,d,g,v,z → p,t,k,f,s / _#',
    rule: 'b,d,g,v,z -> p,t,k,f,s / * _ #',
    usesVowelClass: false,
    noteZh: '德语/俄语/荷兰语跨语言高频规则：词尾浊塞音与浊擦音一律清化。',
    noteEn: 'Cross-linguistically common final devoicing of stops and fricatives (German, Russian, Dutch).',
  },
  {
    id: 'nc_velar_palatalization_series',
    category: 'palatal_assimilation',
    nameZh: '软腭塞音前元音前腭化（系列）',
    nameEn: 'Velar palatalization before front vowels',
    example: 'k,g → t͡ʃ,d͡ʒ / _i,e',
    rule: 'k,g -> t͡ʃ,d͡ʒ / * _ i,e',
    usesVowelClass: false,
    noteZh: '意大利语/古英语典型演变：软腭塞音 /k, g/ 在前元音 /i, e/ 前塞擦化。',
    noteEn: 'Velar stops affricate before front vowels /i, e/ (Italian, Old English, Slavic parallels).',
  },
  {
    id: 'nc_coronal_palatalization',
    category: 'palatal_assimilation',
    nameZh: '齿龈音腭化（系列）',
    nameEn: 'Coronal palatalization before i/j',
    example: 't,d,s,n → t͡ʃ,d͡ʒ,ʃ,ɲ / _i,j',
    rule: 't,d,s,n -> t͡ʃ,d͡ʒ,ʃ,ɲ / * _ i,j',
    usesVowelClass: false,
    noteZh: '高前元音或硬腭滑音前，齿龈塞音、擦音与鼻音整套向龈腭/硬腭部位移动。',
    noteEn: 'Coronal stops, fricatives, and nasals palatalize before /i/ or /j/.',
  },
  {
    id: 'nc_nasal_labial_assimilation',
    category: 'palatal_assimilation',
    nameZh: '鼻音唇化同化',
    nameEn: 'Nasal place assimilation (labial)',
    example: 'n → m / _p,b',
    rule: 'n -> m / * _ p,b',
    usesVowelClass: false,
    noteZh: '齿龈鼻音 /n/ 在双唇塞音 /p, b/ 前同化为双唇鼻音 /m/（in-possible → impossible）。',
    noteEn: 'Alveolar /n/ assimilates in place to bilabial /m/ before /p, b/.',
  },
  {
    id: 'nc_nasal_velar_assimilation',
    category: 'palatal_assimilation',
    nameZh: '鼻音软腭同化',
    nameEn: 'Nasal place assimilation (velar)',
    example: 'n → ŋ / _k,g',
    rule: 'n -> ŋ / * _ k,g',
    usesVowelClass: false,
    noteZh: '齿龈鼻音 /n/ 在软腭塞音 /k, g/ 前同化为软腭鼻音 /ŋ/。',
    noteEn: 'Alveolar /n/ assimilates in place to velar /ŋ/ before /k, g/.',
  },
  {
    id: 'nc_intervocalic_rhotacism',
    category: 'palatal_assimilation',
    nameZh: '元音间 R 化（Rhotacism）',
    nameEn: 'Intervocalic rhotacism',
    example: 's,z → r / V_V',
    rule: 's,z -> r / V _ V',
    usesVowelClass: true,
    noteZh: '古拉丁语经典音变（*flōses → flōres）：元音间齿龈擦音浊化并转为颤音/闪音 /r/。',
    noteEn: 'Classical Latin-style rhotacism of intervocalic /s, z/ to /r/.',
  },
  {
    id: 'nc_diphthong_monophthongization',
    category: 'vowel_shifts',
    nameZh: '双元音单元音化（系列）',
    nameEn: 'Diphthong monophthongization (series)',
    example: 'ai,au → eː,oː',
    rule: 'a i, a u -> eː, oː / * _ *',
    usesVowelClass: false,
    noteZh: '拉丁语/梵语/中古英语高频融合：前向与后向双元音对称合流为长中元音。',
    noteEn: 'Symmetric merger of /ai, au/ into long mid vowels /eː, oː/.',
  },
  {
    id: 'nc_back_vowel_fronting',
    category: 'vowel_shifts',
    nameZh: '后圆唇元音前化',
    nameEn: 'Back rounded vowel fronting',
    example: 'u,o → y,ø',
    rule: 'u,o -> y,ø / * _ *',
    usesVowelClass: false,
    noteZh: '法语/古希腊语阿提卡方言式链移：后圆唇元音保留圆唇特征并整体前移。',
    noteEn: 'French / Attic Greek-style fronting of back rounded vowels preserving rounding.',
  },
  {
    id: 'nc_mid_vowel_raising',
    category: 'vowel_shifts',
    nameZh: '中元音高化（链移）',
    nameEn: 'Mid vowel raising (chain shift)',
    example: 'e,o → i,u',
    rule: 'e,o -> i,u / * _ *',
    usesVowelClass: false,
    noteZh: '典型元音推/拉链步骤：中元音对称抬高为高元音。',
    noteEn: 'Symmetric raising of mid vowels /e, o/ to high vowels /i, u/.',
  },
  {
    id: 'nc_final_stop_deletion_series',
    category: 'loss_debuccalization',
    nameZh: '词尾塞音脱落（系列）',
    nameEn: 'Word-final stop loss (series)',
    example: 'p,t,k → ∅ / _#',
    rule: 'p,t,k -> 0 / * _ #',
    usesVowelClass: false,
    noteZh: '开音节化演变：词尾清塞音整套脱落。',
    noteEn: 'Open-syllable drift: word-final voiceless stops delete as a series.',
  },
  {
    id: 'nc_final_high_vowel_apocope',
    category: 'loss_debuccalization',
    nameZh: '词尾高元音脱落（Apocope）',
    nameEn: 'Word-final high vowel apocope',
    example: 'i,u → ∅ / _#',
    rule: 'i,u -> 0 / * _ #',
    usesVowelClass: false,
    noteZh: '高元音固有音长较短，最易在词尾率先脱落（注意区分单复数历史形成点）。',
    noteEn: 'Inherently shorter high vowels /i, u/ delete word-finally.',
  },
  {
    id: 'nc_intervocalic_debuccalization',
    category: 'loss_debuccalization',
    nameZh: '元音间擦音去口腔化',
    nameEn: 'Intervocalic s-debuccalization',
    example: 's → h / V_V',
    rule: 's -> h / V _ V',
    usesVowelClass: true,
    noteZh: '古希腊语/原始伊朗语经典变化：/s/ 在元音间失去口腔成阻弱化为喉擦音 /h/。',
    noteEn: 'Greek / Iranian-style weakening of intervocalic /s/ to glottal /h/.',
  },
  {
    id: 'nc_coda_l_vocalization',
    category: 'loss_debuccalization',
    nameZh: '词尾 L 元音化',
    nameEn: 'Word-final L-vocalization',
    example: 'l → w / _#',
    rule: 'l -> w / * _ #',
    usesVowelClass: false,
    noteZh: '波兰语/巴西葡语/伦敦英语常见变化：词尾软腭化边音演变为圆唇滑音 /w/。',
    noteEn: 'Vocalization of word-final /l/ to labiovelar glide /w/ (Polish, Brazilian Portuguese, English).',
  },
];

use lindera::{dictionary::load_dictionary, mode::Mode, segmenter::Segmenter};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

mod verb_kana;
use verb_kana::VerbKana;

#[derive(Debug, Deserialize)]
struct SegziMap {
    char_map: BTreeMap<String, String>,
    ambiguous_characters: BTreeMap<String, Vec<Candidate>>,
}

#[derive(Debug, Deserialize)]
struct Candidate {
    target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AmbiguousCharacter {
    pub character: String,
    pub count: usize,
    pub candidates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Report {
    pub unresolved_ambiguous_characters: Vec<AmbiguousCharacter>,
    pub boundary_skipped_compound_replacements: Vec<CompoundReplacement>,
    pub unresolved_bunka_replacements: Vec<CompoundReplacement>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompoundReplacement {
    pub source: String,
    pub target: String,
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BunkaReplacementKind {
    Safe,
    Candidate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BunkaReplacement {
    source: String,
    target: String,
    kind: BunkaReplacementKind,
}

pub struct Converter {
    zh_compounds: Vec<(String, String)>,
    compounds: Vec<(String, String)>,
    bunka_candidates: Vec<BunkaReplacement>,
    zh_chars: BTreeMap<char, String>,
    chars: BTreeMap<char, String>,
    segmentation_chars: BTreeMap<char, char>,
    kana: Vec<(String, String)>,
    patterns: Vec<(Regex, String)>,
    verb_kana: VerbKana,
    ambiguous: BTreeMap<char, Vec<String>>,
    segmenter: Segmenter,
}

fn rows(input: &str) -> Vec<(String, String)> {
    input
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let mut fields = line.split('\t');
            Some((fields.next()?.to_owned(), fields.next()?.to_owned()))
        })
        .collect()
}

fn replacement_rows(input: &str) -> Vec<(String, String)> {
    let mut result = rows(input);
    result.sort_by_key(|(from, _)| std::cmp::Reverse(from.chars().count()));
    result
}

fn bunka_replacement_rows(input: &str) -> Result<Vec<BunkaReplacement>, String> {
    let mut replacements = Vec::new();
    for (line_number, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let source = fields
            .next()
            .ok_or_else(|| format!("文化廳置換表 {} 行目にsourceがありません", line_number + 1))?;
        let target = fields
            .next()
            .ok_or_else(|| format!("文化廳置換表 {} 行目にtargetがありません", line_number + 1))?;
        let kind = match fields.next() {
            Some("safe") => BunkaReplacementKind::Safe,
            Some("candidate") => BunkaReplacementKind::Candidate,
            Some(kind) => {
                return Err(format!(
                    "文化廳置換表 {} 行目のkindが不正です: {kind}",
                    line_number + 1
                ));
            }
            None => {
                return Err(format!(
                    "文化廳置換表 {} 行目にkindがありません",
                    line_number + 1
                ));
            }
        };
        replacements.push(BunkaReplacement {
            source: source.to_owned(),
            target: target.to_owned(),
            kind,
        });
    }
    replacements.sort_by_key(|replacement| std::cmp::Reverse(replacement.source.chars().count()));
    Ok(replacements)
}

fn char_map(rows: Vec<(String, String)>) -> BTreeMap<char, String> {
    rows.into_iter()
        .filter_map(|(from, to)| {
            (from.chars().count() == 1).then(|| (from.chars().next().unwrap(), to))
        })
        .collect()
}

fn segmentation_char_map(rows: Vec<(String, String)>) -> BTreeMap<char, char> {
    rows.into_iter()
        .filter_map(|(from, to)| {
            (from.chars().count() == 1 && to.chars().count() == 1)
                .then(|| (from.chars().next().unwrap(), to.chars().next().unwrap()))
        })
        .collect()
}

impl Converter {
    pub fn embedded() -> Result<Self, String> {
        let segzi: SegziMap = serde_json::from_str(include_str!("../dic/kiuzi_map.json"))
            .map_err(|error| error.to_string())?;
        let mut ambiguous = BTreeMap::new();
        for (source, candidates) in segzi.ambiguous_characters {
            if let Some(character) = source.chars().next() {
                ambiguous.insert(
                    character,
                    candidates
                        .into_iter()
                        .map(|candidate| candidate.target.unwrap_or(source.clone()))
                        .collect(),
                );
            }
        }
        let zh_ambiguous: BTreeMap<String, Vec<Candidate>> =
            serde_json::from_str(include_str!("../dic/zh_ambiguous_characters.json"))
                .map_err(|error| error.to_string())?;
        for (source, candidates) in zh_ambiguous {
            if let Some(character) = source.chars().next() {
                ambiguous.insert(
                    character,
                    candidates
                        .into_iter()
                        .map(|candidate| candidate.target.unwrap_or(source.clone()))
                        .collect(),
                );
            }
        }
        let chars = char_map(segzi.char_map.into_iter().collect());
        let bunka_replacements =
            bunka_replacement_rows(include_str!("../dic/compound_replacements_bunka.tsv"))?;
        let (safe_bunka_replacements, bunka_candidates): (Vec<_>, Vec<_>) = bunka_replacements
            .into_iter()
            .partition(|replacement| replacement.kind == BunkaReplacementKind::Safe);
        let mut compounds = replacement_rows(include_str!("../dic/compound_replacements.tsv"));
        compounds.extend(
            safe_bunka_replacements
                .iter()
                .map(|replacement| (replacement.source.clone(), replacement.target.clone())),
        );
        Ok(Self {
            zh_compounds: replacement_rows(include_str!("../dic/zh_compound_map.tsv")),
            compounds,
            bunka_candidates,
            zh_chars: char_map(rows(include_str!("../dic/zh_char_map.tsv"))),
            segmentation_chars: segmentation_char_map(rows(include_str!(
                "../dic/unidic_normalization.tsv"
            ))),
            chars,
            kana: rows(include_str!("../dic/kana_replacements.tsv")),
            patterns: rows(include_str!("../dic/kana_patterns.tsv"))
                .into_iter()
                .map(|(pattern, replacement)| {
                    Regex::new(&pattern)
                        .map(|regex| (regex, replacement))
                        .map_err(|e| e.to_string())
                })
                .collect::<Result<_, _>>()?,
            verb_kana: VerbKana::parse(include_str!("../dic/verb_kana.tsv"))?,
            ambiguous,
            segmenter: Segmenter::new(
                Mode::Normal,
                load_dictionary("embedded://unidic").map_err(|e| e.to_string())?,
                None,
            ),
        })
    }

    pub fn convert(&self, source: &str) -> (String, Report) {
        let mut text = source.to_owned();
        for (from, to) in &self.zh_compounds {
            text = text.replace(from, to);
        }
        text = translate(&text, &self.zh_chars);
        let unresolved_bunka_replacements = self.bunka_replacement_report(&text);
        let mut skipped = BTreeMap::new();
        for (source, target) in &self.compounds {
            let mut start = text.find(source);
            if start.is_none() {
                continue;
            }
            let boundaries = self.boundaries(&text);
            let mut pieces = Vec::new();
            let mut last = 0;
            while let Some(found) = start {
                let end = found + source.len();
                if boundaries.contains(&found) && boundaries.contains(&end) {
                    pieces.push(&text[last..found]);
                    pieces.push(target);
                    last = end;
                } else if boundaries.range((found + 1)..end).next().is_none() {
                    *skipped
                        .entry((source.clone(), translate(target, &self.chars)))
                        .or_insert(0) += 1;
                }
                start = text[end..].find(source).map(|next| end + next);
            }
            if last != 0 {
                pieces.push(&text[last..]);
                text = pieces.concat();
            }
        }
        text = self.normalize_verb_kana(&text);
        text = translate(&text, &self.chars);
        for (from, to) in &self.kana {
            text = text.replace(from, to);
        }
        for (pattern, replacement) in &self.patterns {
            text = pattern.replace_all(&text, replacement).into_owned();
        }
        let mut unresolved_ambiguous_characters: Vec<_> = self
            .ambiguous
            .iter()
            .filter_map(|(character, candidates)| {
                let count = text.chars().filter(|c| c == character).count();
                (count > 0).then(|| AmbiguousCharacter {
                    character: character.to_string(),
                    count,
                    candidates: candidates.clone(),
                })
            })
            .collect();
        unresolved_ambiguous_characters
            .sort_by(|a, b| b.count.cmp(&a.count).then(a.character.cmp(&b.character)));
        (
            text,
            Report {
                unresolved_ambiguous_characters,
                boundary_skipped_compound_replacements: skipped
                    .into_iter()
                    .map(|((source, target), count)| CompoundReplacement {
                        source,
                        target,
                        count,
                    })
                    .collect(),
                unresolved_bunka_replacements,
            },
        )
    }

    fn bunka_replacement_report(&self, text: &str) -> Vec<CompoundReplacement> {
        let boundaries = self.boundaries(text);
        let mut unresolved = BTreeMap::new();
        for replacement in &self.bunka_candidates {
            let mut start = text.find(&replacement.source);
            while let Some(found) = start {
                let end = found + replacement.source.len();
                if boundaries.contains(&found) && boundaries.contains(&end) {
                    *unresolved
                        .entry((replacement.source.clone(), replacement.target.clone()))
                        .or_insert(0) += 1;
                }
                start = text[end..].find(&replacement.source).map(|next| end + next);
            }
        }
        unresolved
            .into_iter()
            .map(|((source, target), count)| CompoundReplacement {
                source,
                target,
                count,
            })
            .collect()
    }

    fn segmentation_input(&self, text: &str) -> (String, BTreeMap<usize, usize>) {
        let mut segmentation_text = String::with_capacity(text.len());
        let mut source_offsets = BTreeMap::from([(0, 0)]);
        let mut source_offset = 0;
        for character in text.chars() {
            segmentation_text.push(
                self.segmentation_chars
                    .get(&character)
                    .copied()
                    .unwrap_or(character),
            );
            source_offset += character.len_utf8();
            source_offsets.insert(segmentation_text.len(), source_offset);
        }
        (segmentation_text, source_offsets)
    }

    fn normalize_verb_kana(&self, text: &str) -> String {
        let (segmentation_text, source_offsets) = self.segmentation_input(text);
        let Ok(tokens) = self.segmenter.segment(Cow::Borrowed(&segmentation_text)) else {
            return text.to_owned();
        };
        let mut result = String::with_capacity(text.len());
        let mut last = 0;
        for mut token in tokens {
            let surface = token.surface.to_string();
            let details = token.details();
            let edits = if let Some(edit) = self.verb_kana.replacement(&surface, &details) {
                vec![edit]
            } else {
                self.verb_kana.compound_replacements(&surface, &details)
            };
            for (range, replacement) in edits {
                let (Some(&start), Some(&end)) = (
                    source_offsets.get(&(token.byte_start + range.start)),
                    source_offsets.get(&(token.byte_start + range.end)),
                ) else {
                    continue;
                };
                result.push_str(&text[last..start]);
                result.push_str(replacement);
                last = end;
            }
        }
        result.push_str(&text[last..]);
        result
    }

    fn boundaries(&self, text: &str) -> std::collections::BTreeSet<usize> {
        let mut boundaries: std::collections::BTreeSet<usize> =
            [0, text.len()].into_iter().collect();
        let (segmentation_text, source_offsets) = self.segmentation_input(text);
        if let Ok(tokens) = self.segmenter.segment(Cow::Borrowed(&segmentation_text)) {
            for token in tokens {
                if let Some(source_offset) = source_offsets.get(&token.byte_end) {
                    boundaries.insert(*source_offset);
                }
            }
        }
        boundaries
    }
}

fn translate(text: &str, map: &BTreeMap<char, String>) -> String {
    text.chars()
        .map(|character| {
            map.get(&character)
                .cloned()
                .unwrap_or_else(|| character.to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{BunkaReplacementKind, Converter, bunka_replacement_rows};

    #[test]
    fn accepts_only_safe_and_candidate_bunka_replacement_kinds() {
        let replacements = bunka_replacement_rows(
            "案分\t按分\tsafe\t自動置換\n膨大\t厖大\tcandidate\t文脈の確認用\n",
        )
        .unwrap();
        assert_eq!(replacements.len(), 2);
        assert_eq!(replacements[0].kind, BunkaReplacementKind::Safe);
        assert_eq!(replacements[1].kind, BunkaReplacementKind::Candidate);
        for kind in ["pending", "unknown"] {
            let error =
                bunka_replacement_rows(&format!("膨大\t厖大\t{kind}\t文脈の確認用\n")).unwrap_err();
            assert!(error.contains(kind));
        }
    }

    #[test]
    fn converts_embedded_non_boundary_stages() {
        let converter = Converter::embedded().unwrap();
        let (text, report) =
            converter.convert("きょうという日は待っているようです。删除制造干后。");
        assert_eq!(text, "けふといふ日は待ってゐるやうです。削除製造干后。");
        assert_eq!(report.unresolved_ambiguous_characters.len(), 2);
    }

    #[test]
    fn normalizes_requested_verb_spellings() {
        let converter = Converter::embedded().unwrap();
        let source = "謂う。謂わない。謂います。云う。云わない。云います。顕われる。顯われない。顕われた。言う。教える。敎える。";
        let expected = "謂ふ。謂はない。謂ひます。云ふ。云はない。云ひます。顯はれる。顯はれない。顯はれた。言ふ。敎へる。敎へる。";
        let actual = converter.convert(source).0;
        assert_eq!(actual, expected);
        assert_eq!(converter.convert(&actual).0, actual);
    }

    #[test]
    fn normalizes_every_registered_verb_base_without_legacy_replacements() {
        let converter = Converter::embedded().unwrap();
        for line in include_str!("../dic/verb_kana.tsv").lines() {
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let fields: Vec<_> = line.split('\t').collect();
            let source = format!("{}。", fields[3]);
            let expected = format!("{}。", fields[4]);
            assert_eq!(converter.normalize_verb_kana(&source), expected, "{source}");
        }
    }

    #[test]
    fn normalizes_compound_components() {
        let converter = Converter::embedded().unwrap();
        for (source, expected) in [
            (
                "及ぼし合う。話し合わない。協力し合う。",
                "及ぼし合ふ。話し合はない。協力し合ふ。",
            ),
            (
                "思い合う。思い出す。思い合わせる。",
                "思ひ合ふ。思ひ出す。思ひ合はせる。",
            ),
            ("迷い込む。植え替える。", "迷ひ込む。植ゑ替へる。"),
            ("話し合った。話し合って。", "話し合った。話し合って。"),
            ("思い。話し合い。競う。", "思い。話し合い。競う。"),
        ] {
            let actual = converter.normalize_verb_kana(source);
            assert_eq!(actual, expected, "{source}");
            assert_eq!(converter.normalize_verb_kana(&actual), actual, "{source}");
        }
    }

    #[test]
    fn normalizes_godan_forms_and_preserves_onbin() {
        let converter = Converter::embedded().unwrap();
        for (source, expected) in [
            (
                "思う。思わない。思います。思えば。思え。思おう。",
                "思ふ。思はない。思ひます。思へば。思へ。思はう。",
            ),
            (
                "買う。買わない。買います。買えば。買え。買おう。",
                "買ふ。買はない。買ひます。買へば。買へ。買はう。",
            ),
            (
                "思わず。思わぬ。思わん。思われる。思わせる。",
                "思はず。思はぬ。思はん。思はれる。思はせる。",
            ),
            (
                "思える。思えない。思えます。思えれば。思えよう。",
                "思へる。思へない。思へます。思へれば。思へよう。",
            ),
            (
                "思った。思って。買った。問うた。問うて。",
                "思った。思って。買った。問うた。問うて。",
            ),
        ] {
            let actual = converter.normalize_verb_kana(source);
            assert_eq!(actual, expected, "{source}");
            assert_eq!(converter.normalize_verb_kana(&actual), actual, "{source}");
        }
    }

    #[test]
    fn normalizes_ichidan_forms_without_changing_the_grammar() {
        let converter = Converter::embedded().unwrap();
        for (source, expected) in [
            (
                "考える。考えない。考えます。考えれば。考えろ。考えよう。考えた。考えて。",
                "考へる。考へない。考へます。考へれば。考へろ。考へよう。考へた。考へて。",
            ),
            (
                "植える。植えない。植えます。植えれば。植えろ。植えよう。植えた。",
                "植ゑる。植ゑない。植ゑます。植ゑれば。植ゑろ。植ゑよう。植ゑた。",
            ),
            (
                "用いる。用いない。用います。用いれば。用いろ。用いよう。用いた。",
                "用ゐる。用ゐない。用ゐます。用ゐれば。用ゐろ。用ゐよう。用ゐた。",
            ),
            (
                "考えられる。植えられる。用いられる。植えさせる。用いさせる。",
                "考へられる。植ゑられる。用ゐられる。植ゑさせる。用ゐさせる。",
            ),
        ] {
            let actual = converter.normalize_verb_kana(source);
            assert_eq!(actual, expected, "{source}");
            assert_eq!(converter.normalize_verb_kana(&actual), actual, "{source}");
        }
    }

    #[test]
    fn edits_only_kana_in_the_original_text() {
        let mut converter = Converter::embedded().unwrap();
        // Exercise unequal UTF-8 lengths in the analysis copy as well.
        converter.segmentation_chars.insert('成', '成');
        for (source, expected) in [
            (
                "成功を思う。\n  敎える。\t傳える。戰わない。會おう。",
                "成功を思ふ。\n  敎へる。\t傳へる。戰はない。會はう。",
            ),
            (
                "思ふ。思ひ。思はない。考へる。植ゑる。用ゐる。",
                "思ふ。思ひ。思はない。考へる。植ゑる。用ゐる。",
            ),
            (
                "思いを伝える。見える。覚える。燃える。増える。絶える。",
                "思いを伝へる。見える。覚える。燃える。増える。絶える。",
            ),
            (
                "人がいる。弓をいる。豆をいる。おもう。かう。植木。思い出す。",
                "人がいる。弓をいる。豆をいる。おもう。かう。植木。思ひ出す。",
            ),
            ("考えよ。考えさせる。思い。", "考えよ。考えさせる。思い。"),
        ] {
            assert_eq!(converter.normalize_verb_kana(source), expected, "{source}");
        }
        assert_eq!(
            converter.convert("思います。植える。教える。伝える。").0,
            "思ひます。植ゑる。敎へる。傳へる。"
        );
        // The old kana table still handles nominal analyses for compatibility.
        assert_eq!(
            converter.convert("考えよ。考えさせる。").0,
            "考へよ。考へさせる。"
        );
    }

    #[test]
    fn reports_ambiguity_created_by_chinese_character_conversion() {
        let converter = Converter::embedded().unwrap();
        let (text, report) = converter.convert("证");
        assert_eq!(text, "証");
        assert!(
            report
                .unresolved_ambiguous_characters
                .iter()
                .any(|item| item.character == "証" && item.count == 1)
        );
    }

    #[test]
    fn ignores_safe_bunka_replacements_crossing_token_boundaries() {
        let converter = Converter::embedded().unwrap();
        let (text, report) = converter.convert("提案分布。提案分布");
        assert_eq!(text, "提案分布。提案分布");
        assert!(
            !report
                .boundary_skipped_compound_replacements
                .iter()
                .any(|item| item.source == "案分")
        );
    }

    #[test]
    fn converts_safe_bunka_replacements_at_word_boundaries() {
        let converter = Converter::embedded().unwrap();
        let (text, report) = converter.convert("案分をする。提案分布。");
        assert_eq!(text, "按分をする。提案分布。");
        assert!(
            !report
                .boundary_skipped_compound_replacements
                .iter()
                .any(|item| item.source == "案分")
        );
    }

    #[test]
    fn reports_shougai_only_when_contained_in_a_token() {
        let converter = Converter::embedded().unwrap();
        let (text, report) = converter.convert("障害\n障害者\n障害物\n障害時\n");
        assert_eq!(text, "障礙\n障害者\n障害物\n障害時\n");
        assert!(
            report
                .boundary_skipped_compound_replacements
                .iter()
                .any(|item| item.source == "障害" && item.target == "障礙" && item.count == 3)
        );
        assert_eq!(converter.convert("障害時").0, "障礙時");
    }

    #[test]
    fn converts_compounds_at_boundaries_after_old_character_normalization() {
        let converter = Converter::embedded().unwrap();
        assert_eq!(converter.segmentation_chars.get(&'檢'), Some(&'検'));
        assert_eq!(converter.segmentation_chars.get(&'實'), Some(&'実'));
        assert!(!converter.segmentation_chars.contains_key(&'決'));
        assert!(!converter.segmentation_chars.contains_key(&'京'));
        let (text, report) = converter.convert(include_str!(
            "../docs/adr-0002-github-actions-workflow-design.md"
        ));
        assert!(text.contains("檢證"));
        assert!(text.contains("初囘實行"));
        assert!(text.contains("餘裕"));
        assert!(
            !report
                .boundary_skipped_compound_replacements
                .iter()
                .any(|item| ["檢証", "初回", "余裕"].contains(&item.source.as_str()))
        );
    }

    #[test]
    fn reports_candidate_bunka_replacements_without_changing_the_input() {
        let converter = Converter::embedded().unwrap();
        let (text, report) = converter.convert("膨大な資料");
        assert_eq!(text, "膨大な資料");
        assert!(
            report
                .unresolved_bunka_replacements
                .iter()
                .any(|item| item.source == "膨大" && item.target == "厖大" && item.count == 1)
        );
    }

    #[test]
    fn reports_candidate_bunka_replacements_that_were_removed_from_ordinary_rules() {
        let converter = Converter::embedded().unwrap();
        let (_, report) = converter.convert("回復する。回転する。");
        for (source, target) in [("回復", "恢復"), ("回転", "廻転")] {
            assert!(
                report
                    .unresolved_bunka_replacements
                    .iter()
                    .any(|item| item.source == source && item.target == target && item.count == 1)
            );
        }
    }
}

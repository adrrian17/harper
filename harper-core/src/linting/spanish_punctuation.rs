use super::{Lint, LintKind, Linter, Suggestion};
use crate::{Document, Punctuation, Span, Token, TokenKind, TokenStringExt};

#[derive(Debug, Default)]
pub struct SpanishPunctuation;

fn sentence_start_span(tokens: &[Token], up_to_idx: usize) -> Span<char> {
    let mut start_idx = 0;
    for (idx, tok) in tokens[..up_to_idx].iter().enumerate().rev() {
        if tok.kind.is_sentence_terminator() {
            start_idx = idx + 1;
            break;
        }
    }

    tokens[start_idx..=up_to_idx]
        .iter()
        .find(|tok| !tok.kind.is_whitespace())
        .map(|tok| tok.span)
        .unwrap_or(tokens[up_to_idx].span)
}

impl Linter for SpanishPunctuation {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();

        for paragraph in document.iter_paragraphs() {
            let mut open_questions: Vec<Span<char>> = Vec::new();
            let mut open_bangs: Vec<Span<char>> = Vec::new();

            for (idx, token) in paragraph.iter().enumerate() {
                let TokenKind::Punctuation(punct) = token.kind else {
                    continue;
                };

                match punct {
                    Punctuation::InvertedQuestion => {
                        open_questions.push(token.span);
                        if let Some(next) = paragraph.get(idx + 1)
                            && next.kind.is_whitespace()
                        {
                            lints.push(Lint {
                                span: next.span,
                                lint_kind: LintKind::Formatting,
                                suggestions: vec![Suggestion::Remove],
                                message: "No debe haber espacio después de `¿`.".to_owned(),
                                priority: 31,
                            });
                        }
                    }
                    Punctuation::Question => {
                        if open_questions.pop().is_none() {
                            let target_span = sentence_start_span(paragraph, idx);
                            let mut replacement = vec!['¿'];
                            replacement.extend_from_slice(document.get_span_content(&target_span));
                            lints.push(Lint {
                                span: target_span,
                                lint_kind: LintKind::Punctuation,
                                suggestions: vec![Suggestion::ReplaceWith(replacement)],
                                message: "Falta el signo de apertura `¿`.".to_owned(),
                                priority: 63,
                            });
                        }
                    }
                    Punctuation::InvertedBang => {
                        open_bangs.push(token.span);
                        if let Some(next) = paragraph.get(idx + 1)
                            && next.kind.is_whitespace()
                        {
                            lints.push(Lint {
                                span: next.span,
                                lint_kind: LintKind::Formatting,
                                suggestions: vec![Suggestion::Remove],
                                message: "No debe haber espacio después de `¡`.".to_owned(),
                                priority: 31,
                            });
                        }
                    }
                    Punctuation::Bang => {
                        if open_bangs.pop().is_none() {
                            let target_span = sentence_start_span(paragraph, idx);
                            let mut replacement = vec!['¡'];
                            replacement.extend_from_slice(document.get_span_content(&target_span));
                            lints.push(Lint {
                                span: target_span,
                                lint_kind: LintKind::Punctuation,
                                suggestions: vec![Suggestion::ReplaceWith(replacement)],
                                message: "Falta el signo de apertura `¡`.".to_owned(),
                                priority: 63,
                            });
                        }
                    }
                    _ => {}
                }
            }

            for span in open_questions {
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![],
                    message: "Falta el signo de cierre `?`.".to_owned(),
                    priority: 63,
                });
            }

            for span in open_bangs {
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![],
                    message: "Falta el signo de cierre `!`.".to_owned(),
                    priority: 63,
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Ensures Spanish inverted question (`¿...?`) and exclamation (`¡...!`) marks are properly paired and spaced."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPunctuation;
    use crate::Document;
    use crate::linting::Linter;
    use crate::spell::FstDictionary;

    fn lint_es(text: &str) -> usize {
        let doc = Document::new_plain_english(text, &FstDictionary::curated_es());
        SpanishPunctuation.lint(&doc).len()
    }

    fn apply_first(text: &str) -> String {
        let doc = Document::new_plain_english(text, &FstDictionary::curated_es());
        let lints = SpanishPunctuation.lint(&doc);
        let mut chars: Vec<char> = text.chars().collect();
        if let Some(lint) = lints.first() {
            lint.suggestions[0].apply(lint.span, &mut chars);
        }
        chars.into_iter().collect()
    }

    #[test]
    fn allows_paired_question() {
        assert_eq!(lint_es("¿Cómo estás?"), 0);
    }

    #[test]
    fn allows_paired_exclamation() {
        assert_eq!(lint_es("¡Qué buen día!"), 0);
    }

    #[test]
    fn allows_mid_sentence_question() {
        assert_eq!(lint_es("Hola, ¿cómo estás?"), 0);
    }

    #[test]
    fn allows_combined_question_and_exclamation() {
        assert_eq!(lint_es("¿¡Qué dijiste?!"), 0);
        assert_eq!(lint_es("¡¿Cómo es posible?!"), 0);
    }

    #[test]
    fn flags_and_fixes_missing_opening_question() {
        assert_eq!(lint_es("Cómo estás?"), 1);
        assert_eq!(apply_first("Cómo estás?"), "¿Cómo estás?");
    }

    #[test]
    fn flags_missing_closing_question() {
        assert_eq!(lint_es("¿Cómo estás."), 1);
    }

    #[test]
    fn flags_and_fixes_missing_opening_exclamation() {
        assert_eq!(lint_es("Qué sorpresa!"), 1);
        assert_eq!(apply_first("Qué sorpresa!"), "¡Qué sorpresa!");
    }

    #[test]
    fn flags_missing_closing_exclamation() {
        assert_eq!(lint_es("¡Qué sorpresa."), 1);
    }

    #[test]
    fn flags_and_fixes_space_after_inverted_marks() {
        assert_eq!(apply_first("¿ Cómo estás?"), "¿Cómo estás?");
        assert_eq!(apply_first("¡ Hola!"), "¡Hola!");
    }

    #[test]
    fn flags_multiple_unmatched_across_sentences() {
        assert_eq!(lint_es("Cómo estás? Qué bien!"), 2);
    }

    #[test]
    fn allows_plain_declarative_sentence() {
        assert_eq!(lint_es("El gato duerme en la cama."), 0);
    }
}

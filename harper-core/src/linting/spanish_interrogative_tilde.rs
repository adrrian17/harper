use super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Punctuation, TokenKind};

#[derive(Debug, Default)]
pub struct SpanishInterrogativeTilde;

const SINGLE_INTERROGATIVES: &[(&str, &str)] = &[
    ("que", "qué"),
    ("como", "cómo"),
    ("donde", "dónde"),
    ("cuando", "cuándo"),
    ("quien", "quién"),
    ("quienes", "quiénes"),
    ("cual", "cuál"),
    ("cuales", "cuáles"),
    ("cuanto", "cuánto"),
    ("cuanta", "cuánta"),
    ("cuantos", "cuántos"),
    ("cuantas", "cuántas"),
    ("adonde", "adónde"),
];

const PREPOSITION_INTERROGATIVES: &[(&str, &str, &str)] = &[
    ("por", "que", "qué"),
    ("para", "que", "qué"),
    ("de", "donde", "dónde"),
    ("a", "donde", "dónde"),
    ("con", "quien", "quién"),
    ("de", "quien", "quién"),
    ("con", "quienes", "quiénes"),
    ("de", "quienes", "quiénes"),
];

fn lookup_single(word: &[char]) -> Option<&'static str> {
    SINGLE_INTERROGATIVES
        .iter()
        .find(|(plain, _)| word.eq_str(plain))
        .map(|(_, accented)| *accented)
}

fn lookup_after_preposition(prep: &[char], word: &[char]) -> Option<&'static str> {
    PREPOSITION_INTERROGATIVES
        .iter()
        .find(|(p, w, _)| prep.eq_str(p) && word.eq_str(w))
        .map(|(_, _, accented)| *accented)
}

impl Linter for SpanishInterrogativeTilde {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let tokens = document.get_tokens();
        let source = document.get_source();

        for (idx, token) in tokens.iter().enumerate() {
            if !matches!(
                token.kind,
                TokenKind::Punctuation(Punctuation::InvertedQuestion | Punctuation::InvertedBang)
            ) {
                continue;
            }

            let mut cursor = idx + 1;
            while cursor < tokens.len()
                && (tokens[cursor].kind.is_whitespace()
                    || matches!(
                        tokens[cursor].kind,
                        TokenKind::Punctuation(
                            Punctuation::InvertedQuestion | Punctuation::InvertedBang
                        )
                    ))
            {
                cursor += 1;
            }

            let Some(first_word) = tokens.get(cursor) else {
                continue;
            };
            if !first_word.kind.is_word() {
                continue;
            }

            let first_chars = first_word.get_ch(source);
            if let Some(accented) = lookup_single(first_chars) {
                let replacement: Vec<char> = accented.chars().collect();
                lints.push(Lint {
                    span: first_word.span,
                    lint_kind: LintKind::Spelling,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement,
                        first_chars,
                    )],
                    message: format!(
                        "En oraciones interrogativas o exclamativas, `{}` lleva tilde.",
                        accented
                    ),
                    priority: 31,
                });
                continue;
            }

            if let (Some(space), Some(second_word)) =
                (tokens.get(cursor + 1), tokens.get(cursor + 2))
                && space.kind.is_whitespace()
                && second_word.kind.is_word()
            {
                let second_chars = second_word.get_ch(source);
                if let Some(accented) = lookup_after_preposition(first_chars, second_chars) {
                    let replacement: Vec<char> = accented.chars().collect();
                    lints.push(Lint {
                        span: second_word.span,
                        lint_kind: LintKind::Spelling,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement,
                            second_chars,
                        )],
                        message: format!(
                            "En oraciones interrogativas o exclamativas, `{}` lleva tilde.",
                            accented
                        ),
                        priority: 31,
                    });
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Checks for missing diacritical tildes on Spanish interrogative and exclamative words after `¿` or `¡`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishInterrogativeTilde;
    use crate::Document;
    use crate::linting::Linter;
    use crate::spell::FstDictionary;

    fn apply_all(text: &str) -> String {
        let doc = Document::new_plain_english(text, &FstDictionary::curated_es());
        let lints = SpanishInterrogativeTilde.lint(&doc);
        let mut chars: Vec<char> = text.chars().collect();
        for lint in lints.into_iter().rev() {
            lint.suggestions[0].apply(lint.span, &mut chars);
        }
        chars.into_iter().collect()
    }

    fn lint_count(text: &str) -> usize {
        let doc = Document::new_plain_english(text, &FstDictionary::curated_es());
        SpanishInterrogativeTilde.lint(&doc).len()
    }

    #[test]
    fn fixes_que_in_question() {
        assert_eq!(apply_all("¿Que haces hoy?"), "¿Qué haces hoy?");
    }

    #[test]
    fn fixes_como_in_question() {
        assert_eq!(apply_all("¿Como estás?"), "¿Cómo estás?");
    }

    #[test]
    fn fixes_donde_in_question() {
        assert_eq!(apply_all("¿Donde vives?"), "¿Dónde vives?");
    }

    #[test]
    fn fixes_cuando_in_question() {
        assert_eq!(apply_all("¿Cuando llegas?"), "¿Cuándo llegas?");
    }

    #[test]
    fn fixes_quien_and_quienes() {
        assert_eq!(apply_all("¿Quien vino?"), "¿Quién vino?");
        assert_eq!(apply_all("¿Quienes vienen?"), "¿Quiénes vienen?");
    }

    #[test]
    fn fixes_cual_and_cuales() {
        assert_eq!(apply_all("¿Cual prefieres?"), "¿Cuál prefieres?");
        assert_eq!(apply_all("¿Cuales son?"), "¿Cuáles son?");
    }

    #[test]
    fn fixes_cuanto_variants() {
        assert_eq!(apply_all("¿Cuanto cuesta?"), "¿Cuánto cuesta?");
        assert_eq!(
            apply_all("¿Cuantas personas hay?"),
            "¿Cuántas personas hay?"
        );
    }

    #[test]
    fn fixes_exclamation_que() {
        assert_eq!(apply_all("¡Que alegría verte!"), "¡Qué alegría verte!");
    }

    #[test]
    fn fixes_combined_marks() {
        assert_eq!(apply_all("¿¡Que dijiste?!"), "¿¡Qué dijiste?!");
    }

    #[test]
    fn fixes_por_que_and_para_que() {
        assert_eq!(apply_all("¿Por que lo hiciste?"), "¿Por qué lo hiciste?");
        assert_eq!(apply_all("¿Para que sirve esto?"), "¿Para qué sirve esto?");
    }

    #[test]
    fn fixes_de_donde_and_con_quien() {
        assert_eq!(apply_all("¿De donde eres?"), "¿De dónde eres?");
        assert_eq!(apply_all("¿Con quien hablas?"), "¿Con quién hablas?");
    }

    #[test]
    fn fixes_mid_sentence_lowercase() {
        assert_eq!(apply_all("Hola, ¿como estás?"), "Hola, ¿cómo estás?");
    }

    #[test]
    fn allows_already_accented() {
        assert_eq!(lint_count("¿Qué haces? ¿Cómo estás? ¿Por qué?"), 0);
        assert_eq!(lint_count("¡Qué buen día!"), 0);
    }

    #[test]
    fn allows_declarative_relatives() {
        assert_eq!(
            lint_count("El libro que leí como regalo donde nací cuando era niño."),
            0
        );
    }

    #[test]
    fn allows_non_interrogative_questions() {
        assert_eq!(lint_count("¿Tienes tiempo mañana?"), 0);
    }
}

use super::{Lint, LintKind, Linter, Suggestion};
use crate::document::Document;
use crate::spell::Dictionary;
use crate::{Punctuation, Token, TokenKind, TokenStringExt};

pub struct SpanishSentenceCapitalization<T>
where
    T: Dictionary,
{
    dictionary: T,
}

impl<T: Dictionary> SpanishSentenceCapitalization<T> {
    pub fn new(dictionary: T) -> Self {
        Self { dictionary }
    }
}

fn is_opening_punctuation(token: &Token) -> bool {
    matches!(
        token.kind,
        TokenKind::Punctuation(
            Punctuation::InvertedQuestion
                | Punctuation::InvertedBang
                | Punctuation::Quote(_)
                | Punctuation::OpenRound
                | Punctuation::OpenSquare
                | Punctuation::EmDash
        )
    )
}

fn has_sentence_terminator(sentence: &[Token]) -> bool {
    sentence
        .last()
        .is_some_and(|tok| tok.kind.is_sentence_terminator())
}

impl<T: Dictionary> Linter for SpanishSentenceCapitalization<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();

        for paragraph in document.iter_paragraphs() {
            let sentence_count = paragraph.iter_sentences().count();

            'sentence: for sentence in paragraph.iter_sentences() {
                if sentence_count == 1
                    && !has_sentence_terminator(sentence)
                    && sentence.iter_words().count() <= 5
                {
                    continue;
                }

                let first_token = sentence
                    .iter()
                    .find(|tok| !tok.kind.is_whitespace() && !is_opening_punctuation(tok));

                let Some(first_word) = first_token else {
                    continue;
                };

                if !first_word.kind.is_word() {
                    continue;
                }

                let word_chars = document.get_span_content(&first_word.span);
                let Some(&first_char) = word_chars.first() else {
                    continue;
                };

                if !first_char.is_alphabetic() || first_char.is_uppercase() {
                    continue;
                }

                for canonical_spelling in self.dictionary.get_correct_capitalizations_of(word_chars)
                {
                    if canonical_spelling
                        .iter()
                        .skip(1)
                        .take_while(|&c| !c.is_whitespace() && *c != '-' && *c != '\'')
                        .any(|&c| c.is_uppercase())
                    {
                        continue 'sentence;
                    }
                }

                let mut replacement_chars: Vec<char> = first_char.to_uppercase().collect();
                replacement_chars.extend_from_slice(&word_chars[1..]);

                lints.push(Lint {
                    span: first_word.span,
                    lint_kind: LintKind::Capitalization,
                    suggestions: vec![Suggestion::ReplaceWith(replacement_chars)],
                    priority: 31,
                    message: "Esta oración no comienza con mayúscula.".to_owned(),
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "The opening word of a Spanish sentence should be capitalized."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSentenceCapitalization;
    use crate::Document;
    use crate::linting::Linter;
    use crate::spell::FstDictionary;

    fn apply_first(text: &str) -> String {
        let dict = FstDictionary::curated_es();
        let doc = Document::new_plain_english(text, &dict);
        let mut linter = SpanishSentenceCapitalization::new(dict);
        let lints = linter.lint(&doc);
        let mut chars: Vec<char> = text.chars().collect();
        if let Some(lint) = lints.first() {
            lint.suggestions[0].apply(lint.span, &mut chars);
        }
        chars.into_iter().collect()
    }

    #[test]
    fn capitalizes_basic_sentence() {
        assert_eq!(apply_first("hola mundo."), "Hola mundo.");
    }

    #[test]
    fn capitalizes_after_inverted_question() {
        assert_eq!(apply_first("¿cómo estás?"), "¿Cómo estás?");
    }

    #[test]
    fn capitalizes_after_inverted_bang() {
        assert_eq!(apply_first("¡qué alegría!"), "¡Qué alegría!");
    }

    #[test]
    fn capitalizes_accented_initial_letter() {
        assert_eq!(apply_first("árbol grande."), "Árbol grande.");
    }

    #[test]
    fn allows_already_capitalized() {
        let dict = FstDictionary::curated_es();
        let doc = Document::new_plain_english("¿Cómo estás? ¡Qué bien!", &dict);
        let mut linter = SpanishSentenceCapitalization::new(dict);
        assert!(linter.lint(&doc).is_empty());
    }
}

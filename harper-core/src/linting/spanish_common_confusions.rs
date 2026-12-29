use super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Span, Token};

#[derive(Debug, Default)]
pub struct SpanishCommonConfusions;

const SINGLE_WORD_CONFUSIONS: &[(&str, &str, &str)] = &[
    ("osea", "o sea", "Usa `o sea` en dos palabras."),
    ("talvez", "tal vez", "Usa `tal vez` en dos palabras."),
    (
        "derrepente",
        "de repente",
        "Usa `de repente` en dos palabras.",
    ),
    (
        "deacuerdo",
        "de acuerdo",
        "Usa `de acuerdo` en dos palabras.",
    ),
    ("envez", "en vez", "Usa `en vez` en dos palabras."),
    (
        "atraves",
        "a través",
        "Usa `a través` en dos palabras y con tilde.",
    ),
];

const TWO_WORD_CONFUSIONS: &[(&str, &str, &str, &str)] = &[
    (
        "haber",
        "si",
        "a ver si",
        "Usa `a ver si` en lugar de `haber si`.",
    ),
    ("en", "ves", "en vez", "Usa `en vez` en lugar de `en ves`."),
    ("a", "traves", "a través", "Usa `a través` con tilde."),
    (
        "va",
        "haber",
        "va a haber",
        "Falta la preposición `a`: usa `va a haber`.",
    ),
    (
        "van",
        "haber",
        "van a haber",
        "Falta la preposición `a`: usa `van a haber`.",
    ),
    (
        "iba",
        "haber",
        "iba a haber",
        "Falta la preposición `a`: usa `iba a haber`.",
    ),
    (
        "iban",
        "haber",
        "iban a haber",
        "Falta la preposición `a`: usa `iban a haber`.",
    ),
    (
        "a",
        "habido",
        "ha habido",
        "Usa el auxiliar `ha` del verbo haber: `ha habido`.",
    ),
    (
        "a",
        "hecho",
        "ha hecho",
        "Usa el auxiliar `ha` del verbo haber: `ha hecho`.",
    ),
    (
        "a",
        "dicho",
        "ha dicho",
        "Usa el auxiliar `ha` del verbo haber: `ha dicho`.",
    ),
    (
        "a",
        "sido",
        "ha sido",
        "Usa el auxiliar `ha` del verbo haber: `ha sido`.",
    ),
    (
        "a",
        "estado",
        "ha estado",
        "Usa el auxiliar `ha` del verbo haber: `ha estado`.",
    ),
    (
        "a",
        "visto",
        "ha visto",
        "Usa el auxiliar `ha` del verbo haber: `ha visto`.",
    ),
    (
        "a",
        "ido",
        "ha ido",
        "Usa el auxiliar `ha` del verbo haber: `ha ido`.",
    ),
    (
        "a",
        "tenido",
        "ha tenido",
        "Usa el auxiliar `ha` del verbo haber: `ha tenido`.",
    ),
    (
        "a",
        "podido",
        "ha podido",
        "Usa el auxiliar `ha` del verbo haber: `ha podido`.",
    ),
    (
        "a",
        "puesto",
        "ha puesto",
        "Usa el auxiliar `ha` del verbo haber: `ha puesto`.",
    ),
    (
        "a",
        "vuelto",
        "ha vuelto",
        "Usa el auxiliar `ha` del verbo haber: `ha vuelto`.",
    ),
];

fn match_three_word_redundancy(
    t1: &Token,
    t2: &Token,
    t3: &Token,
    source: &[char],
) -> Option<(&'static str, &'static str)> {
    let w1 = t1.get_ch(source);
    let w2 = t2.get_ch(source);
    let w3 = t3.get_ch(source);

    if (w1.eq_str("mas") || w1.to_lower().as_ref() == ['m', 'á', 's'])
        && w2.eq_str("sin")
        && w3.eq_str("embargo")
    {
        return Some((
            "sin embargo",
            "Evita la redundancia `mas sin embargo`; usa solo `sin embargo`.",
        ));
    }

    None
}

impl Linter for SpanishCommonConfusions {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let tokens = document.get_tokens();
        let source = document.get_source();

        let mut i = 0;
        while i < tokens.len() {
            let tok = &tokens[i];
            if !tok.kind.is_word() {
                i += 1;
                continue;
            }

            if i + 4 < tokens.len()
                && tokens[i + 1].kind.is_whitespace()
                && tokens[i + 2].kind.is_word()
                && tokens[i + 3].kind.is_whitespace()
                && tokens[i + 4].kind.is_word()
                && let Some((replacement, message)) =
                    match_three_word_redundancy(tok, &tokens[i + 2], &tokens[i + 4], source)
            {
                let span = Span::new(tok.span.start, tokens[i + 4].span.end);
                let orig = span.get_content(source);
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::WordChoice,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        orig,
                    )],
                    message: message.to_owned(),
                    priority: 31,
                });
                i += 5;
                continue;
            }

            if i + 2 < tokens.len()
                && tokens[i + 1].kind.is_whitespace()
                && tokens[i + 2].kind.is_word()
            {
                let w1 = tok.get_ch(source);
                let w2 = tokens[i + 2].get_ch(source);

                if let Some((_, _, replacement, message)) = TWO_WORD_CONFUSIONS
                    .iter()
                    .find(|(a, b, _, _)| w1.eq_str(a) && w2.eq_str(b))
                {
                    let span = Span::new(tok.span.start, tokens[i + 2].span.end);
                    let orig = span.get_content(source);
                    lints.push(Lint {
                        span,
                        lint_kind: LintKind::WordChoice,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            orig,
                        )],
                        message: (*message).to_owned(),
                        priority: 31,
                    });
                    i += 3;
                    continue;
                }
            }

            let w1 = tok.get_ch(source);
            if let Some((_, replacement, message)) = SINGLE_WORD_CONFUSIONS
                .iter()
                .find(|(wrong, _, _)| w1.eq_str(wrong))
            {
                lints.push(Lint {
                    span: tok.span,
                    lint_kind: LintKind::Spelling,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        w1,
                    )],
                    message: (*message).to_owned(),
                    priority: 31,
                });
            }

            i += 1;
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Catches frequent Spanish lexical and grammatical confusions such as `haber si`, `a hecho`, `osea`, and `mas sin embargo`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishCommonConfusions;
    use crate::Document;
    use crate::linting::Linter;
    use crate::spell::FstDictionary;

    fn apply_all(text: &str) -> String {
        let doc = Document::new_plain_english(text, &FstDictionary::curated_es());
        let lints = SpanishCommonConfusions.lint(&doc);
        let mut chars: Vec<char> = text.chars().collect();
        for lint in lints.into_iter().rev() {
            lint.suggestions[0].apply(lint.span, &mut chars);
        }
        chars.into_iter().collect()
    }

    fn lint_count(text: &str) -> usize {
        let doc = Document::new_plain_english(text, &FstDictionary::curated_es());
        SpanishCommonConfusions.lint(&doc).len()
    }

    #[test]
    fn fixes_haber_si() {
        assert_eq!(
            apply_all("Haber si vienes mañana."),
            "A ver si vienes mañana."
        );
    }

    #[test]
    fn fixes_va_haber() {
        assert_eq!(apply_all("Hoy va haber lluvia."), "Hoy va a haber lluvia.");
    }

    #[test]
    fn fixes_a_hecho() {
        assert_eq!(
            apply_all("Ella a hecho todo bien."),
            "Ella ha hecho todo bien."
        );
    }

    #[test]
    fn fixes_a_sido_and_a_dicho() {
        assert_eq!(apply_all("Esto a sido genial."), "Esto ha sido genial.");
        assert_eq!(apply_all("Él a dicho la verdad."), "Él ha dicho la verdad.");
    }

    #[test]
    fn fixes_mas_sin_embargo() {
        assert_eq!(
            apply_all("Quise ir, mas sin embargo no pude."),
            "Quise ir, sin embargo no pude."
        );
        assert_eq!(
            apply_all("Quise ir, más sin embargo no pude."),
            "Quise ir, sin embargo no pude."
        );
    }

    #[test]
    fn fixes_en_ves() {
        assert_eq!(
            apply_all("En ves de correr, caminó."),
            "En vez de correr, caminó."
        );
    }

    #[test]
    fn fixes_a_traves() {
        assert_eq!(
            apply_all("Miró a traves del vidrio."),
            "Miró a través del vidrio."
        );
    }

    #[test]
    fn fixes_osea() {
        assert_eq!(
            apply_all("Osea que ya terminamos."),
            "O sea que ya terminamos."
        );
    }

    #[test]
    fn fixes_talvez() {
        assert_eq!(apply_all("Talvez mañana llueva."), "Tal vez mañana llueva.");
    }

    #[test]
    fn fixes_derrepente() {
        assert_eq!(
            apply_all("Derrepente empezó a nevar."),
            "De repente empezó a nevar."
        );
    }

    #[test]
    fn fixes_deacuerdo() {
        assert_eq!(
            apply_all("Estoy deacuerdo contigo."),
            "Estoy de acuerdo contigo."
        );
    }

    #[test]
    fn fixes_envez_and_atraves() {
        assert_eq!(
            apply_all("Envez de eso, pasó atraves."),
            "En vez de eso, pasó a través."
        );
    }

    #[test]
    fn allows_correct_forms() {
        assert_eq!(lint_count("A ver si vienes mañana."), 0);
        assert_eq!(lint_count("Ella ha hecho un buen trabajo."), 0);
        assert_eq!(lint_count("Sin embargo, llegó a tiempo."), 0);
        assert_eq!(lint_count("En vez de salir, se quedó."), 0);
        assert_eq!(lint_count("Pasó a través del puente."), 0);
        assert_eq!(lint_count("Hoy va a haber sol."), 0);
    }
}

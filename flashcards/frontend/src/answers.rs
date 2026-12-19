use crate::model::{Flashcard, StudyDirection};

fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn matches_phrase(input: &str, phrase: &str) -> bool {
    let phrase = phrase.trim();
    let short = phrase
        .strip_suffix(')')
        .and_then(|s| s.split_once(" ("))
        .filter(|(_, note)| !note.contains(['(', ')']))
        .map_or(phrase, |(base, _)| base);
    [phrase, short].into_iter().any(|form| {
        input == form
            || ["to ", "a ", "an ", "the "]
                .iter()
                .any(|prefix| form.strip_prefix(prefix) == Some(input))
    })
}

fn matches_translation(input: &str, translation: &str) -> bool {
    let translation = normalize(translation);
    input == translation
        || translation.split(';').any(|sense| {
            if matches_phrase(input, sense) {
                return true;
            }
            // Avoid fragments of lists like "to live in, at, or near (a place)".
            if sense.contains(['(', ')']) || sense.contains(", or ") || sense.contains(", and ") {
                return false;
            }
            let Some((left, right)) = sense.split_once(", ") else {
                return false;
            };
            let left = left.trim();
            let paired_verbs = left.starts_with("to ") && right.starts_with("to ");
            let short_pair = !left.contains(' ') || !right.contains(' ');
            (paired_verbs || short_pair)
                && !right.contains(',')
                && (matches_phrase(input, left) || matches_phrase(input, right))
        })
}

pub fn is_correct(card: &Flashcard, answer: &str, direction: StudyDirection) -> bool {
    if direction == StudyDirection::Reverse {
        return answer.trim() == card.word.trim();
    }
    let input = normalize(answer);
    !input.is_empty()
        && (matches_translation(&input, &card.translation)
            || alternative_index(card, answer).is_some())
}

pub fn alternative_index(card: &Flashcard, answer: &str) -> Option<usize> {
    let input = normalize(answer);
    card.alternatives.iter().position(|a| normalize(a) == input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_variants() {
        for (translation, answer) in [
            ("university; college", "college"),
            ("to like, to be fond of", "be fond of"),
            ("to work; job, work", "job"),
            ("Chinese (language)", "chinese"),
            ("a dream", "dream"),
            ("to travel (for pleasure)", "travel"),
            ("to work; job, work", "to work; job, work"),
        ] {
            assert!(matches_translation(answer, translation), "{answer}");
        }
        assert!(!matches_translation(
            "at",
            "to live in, at, or near (a place)"
        ));
        assert!(!matches_translation("when ready", "when ready, come home"));
        assert!(!matches_translation("school", "high school"));
    }

    #[test]
    fn alternatives_are_local_and_directional() {
        let mut card: Flashcard =
            serde_json::from_str(r#"{"word":"男","translation":"male"}"#).unwrap();
        let other = card.clone();
        card.alternatives.push("man".into());
        assert!(is_correct(&card, " MAN ", StudyDirection::Normal));
        assert!(!is_correct(&other, "man", StudyDirection::Normal));
        assert!(!is_correct(&card, "man", StudyDirection::Reverse));
        assert!(is_correct(&card, " 男 ", StudyDirection::Reverse));
        assert!(!is_correct(&card, "  ", StudyDirection::Normal));
    }
}

use crate::import_io::ImportFormat;
use crate::model::{Dataset, PersistedState};

pub const NAME: &str = "Self-introduction (demo)";
pub const WORKBOOK: &str = "selfintroduction.xlsx";
const WORKBOOK_BYTES: &[u8] = include_bytes!("../assets/selfintroduction.xlsx");

pub fn initial_library(
    persisted: Option<PersistedState>,
    datasets: Option<Vec<Dataset>>,
) -> (PersistedState, Vec<Dataset>) {
    if persisted.is_some() || datasets.is_some() {
        return (persisted.unwrap_or_default(), datasets.unwrap_or_default());
    }

    let Ok(flashcards) = ImportFormat::Xlsx.parse(WORKBOOK_BYTES) else {
        return Default::default();
    };
    let dataset = Dataset {
        name: NAME.to_owned(),
        flashcards,
        known_cards: Vec::new(),
    };
    let state = PersistedState {
        current_dataset: dataset.name.clone(),
        flashcards: dataset.flashcards.clone(),
        ..Default::default()
    };
    (state, vec![dataset])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{export_io::ExportFormat, formatting::RgbColor};

    #[test]
    fn new_library_opens_the_importable_demo_and_preserves_highlights_on_export() {
        let (state, datasets) = initial_library(None, None);
        assert_eq!(datasets.len(), 1);
        assert_eq!(state.current_dataset, NAME);
        assert_eq!(state.flashcards, datasets[0].flashcards);
        assert_eq!(state.flashcards.len(), 57);
        assert_eq!(state.flashcards[0].word, "自我介绍");
        let highlight = RgbColor::from_hex("1A5DB4").unwrap();
        for card in &state.flashcards {
            assert!(!card.known);
            let example = card.example_sentence.as_deref().unwrap();
            let formatting = &card.formatting.example_sentence;
            assert!(formatting.valid_runs(example), "{}", card.word);
            assert!(
                formatting
                    .runs
                    .iter()
                    .any(|run| { run.text == card.word && run.color == Some(highlight) }),
                "{}",
                card.word
            );
        }
        let exported = ExportFormat::Xlsx.export(state.flashcards.iter()).unwrap();
        assert_eq!(
            ImportFormat::Xlsx.parse(&exported).unwrap(),
            state.flashcards
        );
    }

    #[test]
    fn existing_or_deliberately_empty_libraries_keep_their_saved_state() {
        let existing = PersistedState {
            current_dataset: "My vocabulary".to_owned(),
            ..Default::default()
        };
        let datasets = vec![Dataset {
            name: existing.current_dataset.clone(),
            flashcards: Vec::new(),
            known_cards: Vec::new(),
        }];
        assert_eq!(
            initial_library(Some(existing.clone()), Some(datasets.clone())),
            (existing, datasets.clone())
        );
        assert_eq!(
            initial_library(None, Some(datasets.clone())),
            (PersistedState::default(), datasets)
        );
        assert_eq!(
            initial_library(Some(PersistedState::default()), None),
            Default::default()
        );
        assert_eq!(initial_library(None, Some(Vec::new())), Default::default());
    }
}

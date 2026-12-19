use web_sys::{InputEvent, KeyboardEvent, MouseEvent};
use yew::prelude::*;

use super::colored_text::colored_text;
use crate::formatting::CellFormatting;
use crate::model::StudyMode;

#[derive(Properties, PartialEq)]
pub struct FlashcardViewProps {
    pub mode: StudyMode,
    pub card_text: Option<String>,
    pub word: Option<String>,
    pub example_sentence: Option<String>,
    pub card_formatting: CellFormatting,
    pub example_formatting: CellFormatting,
    pub card_state_class: Option<&'static str>,
    pub on_card_click: Callback<MouseEvent>,
    pub exercise_answer: String,
    pub on_exercise_input: Callback<InputEvent>,
    pub on_exercise_keydown: Callback<KeyboardEvent>,
    pub on_check_answer: Callback<()>,
    pub alternative_action: Option<(String, Callback<MouseEvent>)>,
    pub exercise_feedback: Option<String>,
    pub exercise_feedback_class: Option<&'static str>,
    pub exercise_pinyin: Option<String>,
    pub on_prev: Callback<MouseEvent>,
    pub on_mark_known: Callback<MouseEvent>,
    pub on_delete: Callback<MouseEvent>,
    pub on_next: Callback<MouseEvent>,
}

#[function_component(FlashcardView)]
pub fn flashcard_view(props: &FlashcardViewProps) -> Html {
    let Some(card_text) = props.card_text.clone() else {
        return html! { <p class="empty-note">{"No unknown flashcards remaining."}</p> };
    };

    let card_classes = classes!("flashcard", props.card_state_class);
    let card_style = props.card_formatting.css_variables();
    let card_content = html! { <span class="flashcard-text">{colored_text(&card_text, &props.card_formatting)}</span> };
    let feedback_classes = classes!("exercise-feedback", props.exercise_feedback_class);
    let write_hanzi_url =
        option_env!("WORDCARDS_WRITE_HANZI_URL").unwrap_or("https://hanzi.chinesewithbaiba.eu/");

    let exercise_section = if props.mode == StudyMode::Exercise {
        html! {
            <div class="exercise-controls">
                <input
                    class="text-input exercise-answer-input"
                    placeholder="Type your answer"
                    value={props.exercise_answer.clone()}
                    oninput={props.on_exercise_input.clone()}
                    onkeydown={props.on_exercise_keydown.clone()}
                />
                <button class="btn btn-primary" onclick={props.on_check_answer.reform(|_: MouseEvent| ())}>
                    {"Check"}
                </button>
                if let Some(feedback) = props.exercise_feedback.clone() {
                    <p class={feedback_classes}>{feedback}</p>
                }
                if let Some((label, action)) = &props.alternative_action {
                    <button class="btn btn-secondary" onclick={action.clone()}>{label.clone()}</button>
                }
                if let Some(pinyin) = props.exercise_pinyin.clone() {
                    <p class="exercise-pinyin">{format!("Pinyin: {}", pinyin)}</p>
                }
            </div>
        }
    } else {
        html! {}
    };

    html! {
        <>
            if props.mode == StudyMode::Reveal {
                <div
                    onclick={props.on_card_click.clone()}
                    class={card_classes.clone()}
                    style={card_style.clone()}
                >
                    { card_content.clone() }
                </div>
            } else {
                <div class={card_classes} style={card_style}>
                    { card_content }
                </div>
            }

            if let Some(word) = props.word.as_deref().map(str::trim).filter(|word| !word.is_empty()) {
                <div class="flashcard-actions">
                    <a class="btn btn-secondary practice-writing"
                        href={format!("{write_hanzi_url}?word={}", js_sys::encode_uri_component(word))}
                        target="_blank" rel="noopener noreferrer" aria-label="Practice writing (opens in a new tab)">
                        {"Practice writing"}
                    </a>
                </div>
            }

            if let Some(sentence) = props.example_sentence.as_ref().filter(|sentence| !sentence.trim().is_empty()) {
                <details class="example-sentence" style={props.example_formatting.css_variables()}>
                    <summary>{"Example sentence"}</summary>
                    <p class="example-sentence-text">{colored_text(sentence, &props.example_formatting)}</p>
                </details>
            }

            {exercise_section}

            <div class="flashcard-actions">
                <div class="flashcard-navigation" role="group" aria-label="Flashcard navigation">
                    <button class="btn btn-secondary" onclick={props.on_prev.clone()}>{"<- Prev"}</button>
                    <button class="btn btn-secondary" onclick={props.on_next.clone()}>{"Next ->"}</button>
                </div>
                <button class="btn btn-primary" onclick={props.on_mark_known.clone()}>{"Mark as Known"}</button>
                <button class="btn btn-danger" onclick={props.on_delete.clone()}>{"Delete"}</button>
            </div>
        </>
    }
}

use web_sys::MouseEvent;
use yew::prelude::*;

use crate::model::{StudyDirection, StudyMode};

#[derive(Properties, PartialEq)]
pub struct StudyToolbarProps {
    pub direction: StudyDirection,
    pub mode: StudyMode,
    pub show_pinyin: bool,
    pub on_toggle_pinyin: Callback<MouseEvent>,
    pub on_select_mode: Callback<StudyMode>,
    pub on_toggle_direction: Callback<MouseEvent>,
    pub on_randomize: Callback<MouseEvent>,
    pub on_open_add: Callback<MouseEvent>,
}

#[function_component(StudyToolbar)]
pub fn study_toolbar(props: &StudyToolbarProps) -> Html {
    html! {
        <section class="toolbar panel" aria-label="Study controls">
            <div class="mode-picker" role="group" aria-label="Study mode">
                {for [StudyMode::Reveal, StudyMode::Exercise, StudyMode::Matching].into_iter().map(|mode| {
                    let active = mode == props.mode;
                    html! {
                        <button type="button" class={classes!("btn", active.then_some("btn-primary"))}
                            aria-pressed={active.to_string()} disabled={active}
                            onclick={props.on_select_mode.reform(move |_| mode)}>
                            {mode.label()}
                        </button>
                    }
                })}
            </div>
            if props.mode != StudyMode::Matching {
                <div class="toolbar-actions">
                    <button class="btn btn-secondary" onclick={props.on_toggle_direction.clone()}>
                        {
                            match (props.direction, props.show_pinyin) {
                                (StudyDirection::Normal, true) => "Switch to Translation -> Pinyin -> Character",
                                (StudyDirection::Reverse, true) => "Switch to Character -> Pinyin -> Translation",
                                (StudyDirection::Normal, false) => "Switch to Translation -> Character",
                                (StudyDirection::Reverse, false) => "Switch to Character -> Translation",
                            }
                        }
                    </button>
                    <button type="button" class="btn btn-secondary"
                        onclick={props.on_toggle_pinyin.clone()}
                        aria-pressed={props.show_pinyin.to_string()}>
                        {if props.show_pinyin { "Pinyin: On" } else { "Pinyin: Off" }}
                    </button>
                    <button class="btn btn-primary" onclick={props.on_randomize.clone()}>
                        {"Randomize"}
                    </button>
                    <button class="btn btn-primary" onclick={props.on_open_add.clone()}>{"Add New Flashcard"}</button>
                </div>
            }
        </section>
    }
}

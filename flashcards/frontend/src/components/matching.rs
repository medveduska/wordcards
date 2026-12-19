use crate::model::Flashcard;
use rand::{seq::SliceRandom, thread_rng};
use yew::prelude::*;

const HEADINGS: [&str; 3] = ["Hanzi", "Pinyin", "Translation"];

#[derive(Properties, PartialEq)]
pub struct Props {
    pub cards: Vec<Flashcard>,
}

pub enum Action {
    Pick(usize, usize),
    Replay,
}

#[derive(Default)]
pub struct Matching {
    remaining: Vec<[String; 3]>,
    columns: [Vec<Option<String>>; 3],
    picks: [Option<usize>; 3],
    mistakes: usize,
    started_ms: f64,
    elapsed_seconds: u64,
    incorrect: bool,
}

impl Matching {
    fn start(cards: &[Flashcard]) -> Self {
        let mut game = Self::deal(cards);
        game.started_ms = js_sys::Date::now();
        game
    }

    fn deal(cards: &[Flashcard]) -> Self {
        let mut rng = thread_rng();
        let mut pool: Vec<_> = cards
            .iter()
            .filter(|card| !card.known)
            .filter_map(|card| {
                let triple = [
                    card.word.trim(),
                    card.pinyin.as_deref()?.trim(),
                    card.translation.trim(),
                ];
                triple.iter().all(|text| !text.is_empty()).then_some(triple)
            })
            .collect();
        pool.shuffle(&mut rng);
        let mut game = Self::default();
        for triple in pool {
            let triple = triple.map(str::to_owned);
            if !game.remaining.contains(&triple) {
                for (column, label) in game.columns.iter_mut().zip(&triple) {
                    column.push(Some(label.clone()));
                }
                game.remaining.push(triple);
                if game.remaining.len() == 10 {
                    break;
                }
            }
        }
        for column in &mut game.columns {
            column.shuffle(&mut rng);
        }
        game
    }

    fn pick(&mut self, column: usize, row: usize) {
        if self.columns[column][row].is_none() {
            return;
        }
        if self.incorrect {
            self.picks = [None; 3];
            self.incorrect = false;
        }
        let pick = &mut self.picks[column];
        *pick = (*pick != Some(row)).then_some(row);
        let [Some(a), Some(b), Some(c)] = self.picks else {
            return;
        };
        let rows = [a, b, c];
        // Identical labels (e.g. homophones) are interchangeable.
        let matched = self.remaining.iter().position(|triple| {
            triple
                .iter()
                .enumerate()
                .all(|(i, label)| self.columns[i][rows[i]].as_ref() == Some(label))
        });
        if let Some(index) = matched {
            self.remaining.swap_remove(index);
            for (column, row) in self.columns.iter_mut().zip(rows) {
                column[row] = None;
            }
            self.picks = [None; 3];
        } else {
            self.incorrect = true;
            self.mistakes += 1;
        }
    }

    fn tile(&self, ctx: &Context<Self>, col: usize, row: usize) -> Html {
        let label = &self.columns[col][row];
        let selected = self.picks[col] == Some(row);
        html! {
            <button type="button" class={classes!("btn", "match-tile", (selected && self.incorrect).then_some("incorrect"))}
                disabled={label.is_none()} aria-pressed={selected.to_string()}
                aria-label={format!("{} {}", HEADINGS[col], label.as_deref().unwrap_or("matched"))}
                onclick={ctx.link().callback(move |_| Action::Pick(col, row))}>
                {label.as_deref().unwrap_or("✓")}
            </button>
        }
    }
}

impl Component for Matching {
    type Properties = Props;
    type Message = Action;

    fn create(ctx: &Context<Self>) -> Self {
        Self::start(&ctx.props().cards)
    }

    fn changed(&mut self, ctx: &Context<Self>, _: &Props) -> bool {
        *self = Self::start(&ctx.props().cards);
        true
    }

    fn update(&mut self, ctx: &Context<Self>, action: Action) -> bool {
        match action {
            Action::Pick(col, row) => {
                self.pick(col, row);
                if self.remaining.is_empty() {
                    self.elapsed_seconds =
                        ((js_sys::Date::now() - self.started_ms) / 1000.0) as u64;
                }
            }
            Action::Replay => *self = Self::start(&ctx.props().cards),
        }
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let total = self.columns[0].len();
        let matched = total - self.remaining.len();
        html! {
            <div class="matching">
                if total == 0 {
                    <p role="status">{"Choose a wordset or add unknown words with Hanzi, pinyin, and a translation to play."}</p>
                } else if matched == total {
                    <div class="match-result">
                        <div role="status">
                            <h3>{"Round complete!"}</h3>
                            <dl>
                                <div><dt>{"Matched"}</dt><dd>{format!("{total}/{total}")}</dd></div>
                                <div><dt>{"Time"}</dt><dd>{format!("{}:{:02}", self.elapsed_seconds / 60, self.elapsed_seconds % 60)}</dd></div>
                                <div><dt>{"Mistakes"}</dt><dd>{self.mistakes}</dd></div>
                            </dl>
                        </div>
                        <button class="btn btn-primary" onclick={ctx.link().callback(|_| Action::Replay)}>{"Play again"}</button>
                    </div>
                } else {
                    <div class="match-status" role="status">
                        if self.incorrect {
                            <strong>{"Those don’t match. Pick again."}</strong>
                        } else {
                            <span>{"Pick one tile from each column in any order."}</span>
                        }
                        <b>{format!("{matched} / {total} matched")}</b>
                    </div>
                    <div class="match-grid">
                        {for HEADINGS.map(|heading| html!{<span>{heading}</span>})}
                        {for (0..total).flat_map(|row| (0..3).map(move |col| self.tile(ctx, col, row)))}
                    </div>
                }
            </div>
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(word: &str, translation: &str) -> Flashcard {
        Flashcard {
            word: word.into(),
            pinyin: Some("shì".into()),
            translation: translation.into(),
            alternatives: vec![],
            example_sentence: None,
            formatting: Default::default(),
            known: false,
        }
    }

    fn row(game: &Matching, column: usize, label: &str) -> usize {
        game.columns[column]
            .iter()
            .position(|v| v.as_deref() == Some(label))
            .unwrap()
    }

    #[test]
    fn only_distinct_complete_unknown_cards_are_dealt() {
        let eligible = card("是", "be");
        let known = Flashcard {
            known: true,
            ..card("市", "city")
        };
        let missing = Flashcard {
            pinyin: None,
            ..card("事", "matter")
        };
        assert!(Matching::deal(&[known, missing, card("试", " ")])
            .remaining
            .is_empty());
        assert_eq!(
            Matching::deal(&[eligible.clone(), eligible])
                .remaining
                .len(),
            1
        );
        let cards: Vec<_> = (0..20).map(|i| card(&i.to_string(), "word")).collect();
        assert_eq!(Matching::deal(&cards).remaining.len(), 10);
    }

    #[test]
    fn unlimited_retries_and_interchangeable_homophones() {
        let mut game = Matching::deal(&[card("是", "be"), card("市", "city")]);
        let first = row(&game, 0, "是");
        let second = row(&game, 0, "市");
        let city = row(&game, 2, "city");
        game.pick(0, first);
        game.pick(0, first);
        assert_eq!(game.picks, [None; 3]);
        for _ in 0..12 {
            game.pick(0, first);
            game.pick(2, city);
            game.pick(1, 0);
        }
        assert_eq!(game.mistakes, 12);
        game.pick(2, city);
        game.pick(1, 0);
        game.pick(0, second);
        assert_eq!(game.remaining.len(), 1);
        game.pick(1, 1);
        game.pick(0, first);
        game.pick(2, row(&game, 2, "be"));
        assert!(game.remaining.is_empty());
        assert_eq!(game.mistakes, 12);
    }
}

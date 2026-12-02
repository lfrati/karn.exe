//! Learn (701.48): "'Learn' means 'You may discard a card. If you do, draw a card. If you didn't
//! discard a card, you may reveal a Lesson card you own from outside the game and put it into
//! your hand.'" (701.48a). The keyword action is those instructions, read by the grammar and
//! lowered as any other text is: the discard and the draw, and the card brought into the game
//! from its owner's sideboard (400.11b).
//!
//! Only a sentence that is the action alone ("Learn.", "Then learn.") is read so; learning
//! inside a larger sentence is left as it is, and refused where it is lowered.
use std::borrow::Cow;
use std::sync::OnceLock;
use grammar::kernel::Outcome;
use ir::effect::{Act, Body, Clause, Effect, Lead, Sentence};
use ir::{Action, KeywordAction};

/// The effect, each lone learn sentence in it said as what it means.
pub(crate) fn expand(effect: &Effect) -> Cow<'_, Effect> {
    if !effect.0.iter().any(|s| alone(s).is_some()) { return Cow::Borrowed(effect); }
    let Some(steps) = steps() else { return Cow::Borrowed(effect) };
    let mut said = Vec::new();
    for sentence in &effect.0 {
        let Some(then) = alone(sentence) else { said.push(sentence.clone()); continue };
        let mut steps = steps.clone();
        // "Then learn.": the first of them is what follows "then"
        if then { steps[0] = Sentence::Led { lead: Lead::Then, rest: Box::new(steps[0].clone()) }; }
        said.extend(steps);
    }
    Cow::Owned(Effect(said))
}

/// "[Then] learn.", done by the ability's controller.
fn alone(sentence: &Sentence) -> Option<bool> {
    let (then, body) = match sentence {
        Sentence::Do(body) => (false, body),
        Sentence::Led { lead: Lead::Then, rest } => match rest.as_ref() { Sentence::Do(body) => (true, body), _ => return None },
        _ => return None,
    };
    let Body { first: Clause { subject: None, may: false, also: false, first: Act { action: Action::Keyword(KeywordAction::Learn), mods, may: false }, rest }, rest: more } = body else { return None };
    (mods.is_empty() && rest.is_empty() && more.is_empty()).then_some(then)
}

/// What 701.48a says learning is, read once. "If you didn't discard a card" is said as "If you
/// don't": the same outcome of the same optional discard (608.2c), in the words the grammar
/// reads it in.
fn steps() -> Option<Vec<Sentence>> {
    static STEPS: OnceLock<Option<Vec<Sentence>>> = OnceLock::new();
    STEPS.get_or_init(|| {
        let text = "You may discard a card. If you do, draw a card. If you don't, \
            you may reveal a Lesson card you own from outside the game and put it into your hand.";
        match grammar::ability::effect().parse_all(&oracle::token::tokenize(text)) {
            Outcome::Accepted { value: Effect(sentences), .. } => Some(sentences),
            _ => None,
        }
    }).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r701_48a_learn_reads_as_its_three_instructions() {
        let effect = |text: &str| match grammar::ability::effect().parse_all(&oracle::token::tokenize(text)) {
            Outcome::Accepted { value, .. } => value,
            other => panic!("{text}: {other:?}"),
        };
        assert!(steps().is_some(), "701.48a is read");
        let learned = effect("Draw a card. Then learn.");
        let expanded = expand(&learned);
        assert_eq!(expanded.0.len(), 4, "the draw, then the three instructions");
        assert!(matches!(&expanded.0[1], Sentence::Led { lead: Lead::Then, .. }));
        assert_eq!(expand(&effect("Learn.")).0.len(), 3);
        // inside a larger sentence: left as it is, to be refused where it is lowered
        let within = effect("You gain 4 life and learn.");
        assert!(matches!(expand(&within), Cow::Borrowed(_)));
    }
}

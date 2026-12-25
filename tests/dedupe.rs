use app::core::cards::{answer_key, question_key, tag_key};
use app::core::dedupe::{CardIndex, PossibleDuplicate, SIMILARITY_THRESHOLD, similarity};

#[test]
fn question_keys_ignore_case_punctuation_and_spacing() {
    let key = question_key("Mi a „Holdon” hagyott tárgy?");

    assert_eq!(key, "mi a holdon hagyott tárgy");
    assert_eq!(key, question_key("  MI A HOLDON\n hagyott  tárgy ?!"));
    assert_eq!(key, question_key("Mi a Holdon hagyott ta\u{301}rgy"));
}

#[test]
fn question_keys_keep_accents() {
    let mut index = CardIndex::default();

    for question in ["Mi a kor?", "Mi a kór?", "Mi a kör?"] {
        assert_eq!(index.find_exact(question), None);
        index.insert(question, question);
    }

    assert_eq!(index.find_exact("mi a KÓR"), Some(1));
}

#[test]
fn answer_keys_drop_one_leading_article() {
    assert_eq!(answer_key("A Hold."), "hold");
    assert_eq!(answer_key("az alma"), "alma");
    assert_eq!(answer_key("Egy kacsa"), "kacsa");
    assert_eq!(answer_key("Egy"), "egy");
    assert_eq!(answer_key("Azték"), "azték");
}

#[test]
fn tag_keys_keep_punctuation() {
    assert_eq!(tag_key(" Állatok "), tag_key("állatok"));
    assert_ne!(tag_key("C"), tag_key("C++"));
}

#[test]
fn rephrased_questions_are_possible_duplicates() {
    let question = "Melyik állat alszik állva a legtöbbet?";

    assert!(similarity(question, "Melyik allat alszik allva a legtobbet") > 0.99);
    assert!(similarity(question, "Melyik állat alszik állva a legtöbbet naponta?") >= SIMILARITY_THRESHOLD);
    assert!(similarity(question, "Mit találtak a fáraó sírjában?") < SIMILARITY_THRESHOLD);
}

#[test]
fn matching_answers_name_only_the_other_question() {
    let mut index = CardIndex::default();
    index.insert("Mi hullott az égből 1876-ban?", "A hús");

    let duplicates = index.possible_duplicates("Mit adtak fizetségként a katonáknak?", "hús!", None);

    assert_eq!(
        duplicates,
        [PossibleDuplicate {
            question: "Mi hullott az égből 1876-ban?".into(),
            same_answer: true,
        }]
    );
    assert_eq!(
        duplicates[0].message(),
        "azonos válasz ezen a kártyán: „Mi hullott az égből 1876-ban?”"
    );
}

#[test]
fn a_card_is_not_its_own_duplicate() {
    let mut index = CardIndex::default();
    let slot = index.insert("Mi a kérdés?", "Válasz");

    assert!(
        index
            .possible_duplicates("Mi a kérdés?", "Válasz", Some(slot))
            .is_empty()
    );
}

#[test]
fn a_replaced_card_is_found_only_by_its_new_text() {
    let mut index = CardIndex::default();
    let slot = index.insert("Melyik állat alszik állva?", "A ló");
    index.replace(slot, "Hol található a legnagyobb jégbarlang?", "Ausztriában");

    assert_eq!(index.find_exact("Melyik állat alszik állva?"), None);
    assert!(
        index
            .possible_duplicates("Melyik állat alszik állva?!", "Zebra", None)
            .is_empty()
    );
    assert_eq!(
        index
            .possible_duplicates("Hol található a legnagyobb jégbarlang", "Itt", None)
            .len(),
        1
    );
}

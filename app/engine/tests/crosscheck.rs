//! C1–C3 (Claude's own source checks), exact cases. The generators are in `crosscheck_gen.rs`.
use superapp_engine::crosscheck::*;
use superapp_engine::trust::{check_cites, CiteState};

const ARTICLE: &str = "Liebherr has delivered a new LTM 1100-4.2 mobile crane to a rental company in Alexandria. The crane offers a maximum lifting capacity of 100 tonnes and a telescopic boom of 60 metres. The company says the crane will be used for wind turbine maintenance and for bridge work along the Nile. The machine is the first of its type in the region and was handed over at the factory in Ehingen last month.";

#[test]
fn copies_are_one_voice() {
    let copy = format!("Crane news: {ARTICLE} Read more crane news on our site.");
    assert!(same_origin(ARTICLE, &copy));
    let own_words = "A rental firm in Alexandria now runs an LTM 1100-4.2 from Liebherr. According to the dealer it lifts 100 tonnes, its boom reaches 60 metres and it will work on wind turbines and bridges near the Nile river, the first such machine in Egypt, delivered from Ehingen.";
    assert!(!same_origin(ARTICLE, own_words), "the same fact in other words is real agreement");
    assert!(!same_origin("LTM 1100-4.2 100 t", "LTM 1100-4.2 100 t"), "too short to call a copy");
    let pages = vec![(1, "https://www.cranenews.com/a".to_string(), ARTICLE.to_string()), (2, "https://heavyliftnews.net/b".to_string(), copy.clone()), (3, "https://www.dealer.eg/c".to_string(), own_words.to_string())];
    assert_eq!(independent_sites(&[1, 2], &pages), 1);
    assert_eq!(independent_sites(&[1, 3], &pages), 2);
    assert_eq!(independent_sites(&[1, 2, 3], &pages), 2);
    // U9 on screen: "[2] is a copy of [1]"; own words are no copy; an empty page is never one
    assert_eq!(copies(&pages), vec![(2, 1)]);
    let more = vec![(1, "a".to_string(), String::new()), (2, "b".into(), ARTICLE.into()), (3, "c".into(), String::new()), (4, "d".into(), copy.clone()), (5, "e".into(), ARTICLE.into())];
    assert_eq!(copies(&more), vec![(4, 2), (5, 2)], "named once, as a copy of the first page it copies");
}

#[test]
fn model_names() {
    let k: Vec<String> = codes("The LTM 1100-4.2 and GMK5250L beat the QY25K, AC 100-4L too. In May 2024 we paid EUR 410,000 up to 100 t.").into_iter().map(|c| c.key).collect();
    assert_eq!(k, vec!["LTM1100-4.2", "GMK5250L", "QY25K", "AC100-4L"]);
    let k: Vec<String> = codes("عايز سعر ونش ltm1100-5.2 مستعمل").into_iter().map(|c| c.key).collect();
    assert_eq!(k, vec!["LTM1100-5.2"]);
}

#[test]
fn the_exact_model() {
    let page = "Technical data\nLTM 1100-4.2: max. lifting capacity 100 t, boom 60 m.\nLTM 1100-5.2: max. lifting capacity 100 t, boom 52 m.";
    assert_eq!(other_thing("The LTM 1100-4.2 has a 52 m boom [1].", "", &[page]), Some(("52".into(), "LTM1100-5.2".into())));
    assert_eq!(other_thing("The LTM 1100-4.2 has a 60 m boom [1].", "", &[page]), None);
    // the question names the model, the sentence doesn't
    assert_eq!(other_thing("Its boom is 52 m long [1].", "how long is the LTM 1100-4.2 boom", &[page]), Some(("52".into(), "LTM1100-5.2".into())));
    // no model near the number: can't tell, so no flag
    assert_eq!(other_thing("The LTM 1100-4.2 weighs 48 t [1].", "", &["Weight on the road: 48 t."]), None);
    // another family nearby (an engine) is not "another model"
    assert_eq!(other_thing("The LTM 1100-4.2 has 400 kW [1].", "", &["Engine: OM 471, 400 kW."]), None);
}

#[test]
fn up_to_about_from_kept() {
    let p = "The crane lifts up to 100 t. Used units are offered from €395,000. It weighs about 48 t.";
    assert_eq!(dropped_qualifier("It lifts 100 t [1].", &[p]).map(|x| x.1), Some(Qual::UpTo));
    assert_eq!(dropped_qualifier("It lifts up to 100 t [1].", &[p]), None);
    assert_eq!(dropped_qualifier("It lifts at most 100 t [1].", &[p]), None);
    assert_eq!(dropped_qualifier("It lifts 100 t max [1].", &[p]), None);
    assert_eq!(dropped_qualifier("A used one costs €395,000 [1].", &[p]).map(|x| x.1), Some(Qual::From));
    assert_eq!(dropped_qualifier("A used one starts at €395,000 [1].", &[p]), None);
    assert_eq!(dropped_qualifier("It weighs 48 t [1].", &[p]).map(|x| x.1), Some(Qual::About));
    assert_eq!(dropped_qualifier("بيرفع لحد ١٠٠ طن [1].", &[p]), None);
    assert_eq!(dropped_qualifier("بيرفع ١٠٠ طن [1].", &[p]).map(|x| x.1), Some(Qual::UpTo));
    assert_eq!(dropped_qualifier("وزنه حوالي 48 طن [1].", &[p]), None);
    // one page gives it plain: fine
    assert_eq!(dropped_qualifier("It lifts 100 t [1][2].", &[p, "Capacity: 100 t."]), None);
}

#[test]
fn wired_into_every_cite() {
    let pages = vec![(1, "LTM 1100-5.2: boom 52 m.\nAll versions lift up to 100 t.".to_string())];
    let c = check_cites("The LTM 1100-4.2 has a 52 m boom [1]. It lifts 100 t [1].", &pages, &["LTM 1100-4.2 specs?"]);
    assert_eq!(c[0].state, CiteState::OtherThing("52".into(), "LTM1100-5.2".into()));
    assert_eq!(c[1].state, CiteState::QualifierDropped("100".into(), Qual::UpTo));
}

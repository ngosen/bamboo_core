use bamboo_core::{Engine, InputMethod, Mode, OutputOptions};

/// Types `keys` on `engine`, `<` deleting the last character.
fn type_on(engine: &mut Engine, keys: &str) {
    for key in keys.chars() {
        if key == '<' {
            engine.remove_last_output_char();
        } else {
            engine.process_key(key, Mode::Vietnamese);
        }
    }
}

fn typed(im: &InputMethod, keys: &str) -> Engine {
    let mut engine = Engine::new(im.clone());
    type_on(&mut engine, keys);
    engine
}

/// What a caller can read back: the preedit and the whole text with its keys.
fn state(engine: &Engine) -> (String, String, String) {
    (
        engine.output().into_owned(),
        engine.get_processed_str(OutputOptions::FULL_TEXT),
        engine.get_processed_str(OutputOptions::RAW | OutputOptions::FULL_TEXT),
    )
}

#[test]
fn a_clone_types_on_as_the_engine_would() {
    let telex = InputMethod::telex();
    for start in ["tieeng", "tesst<", "vieejt ", "thuowng", "eete<", "issue", "dd"] {
        for more in ["s", "f", "j", "a", "w", "o", "<", "<e", " ", "ng"] {
            let mut clone = typed(&telex, start).clone();
            type_on(&mut clone, more);
            let straight = typed(&telex, &format!("{start}{more}"));
            assert_eq!(state(&clone), state(&straight), "{start} + {more}");
        }
    }
    let vni = InputMethod::vni();
    let mut clone = typed(&vni, "duo7").clone();
    type_on(&mut clone, "c5");
    assert_eq!(state(&clone), state(&typed(&vni, "duo7c5")));
}

#[test]
fn typing_on_a_clone_leaves_the_engine_alone() {
    let telex = InputMethod::telex();
    let mut engine = typed(&telex, "vieejt nam");
    let before = state(&engine);
    let mut clone = engine.clone();
    type_on(&mut clone, "<<<s ");
    assert_eq!(state(&engine), before);
    type_on(&mut engine, "w");
    assert_eq!(state(&engine), state(&typed(&telex, "vieejt namw")));
}

#[test]
fn a_clone_shares_the_cache_and_writes_nothing_to_it() {
    let telex = InputMethod::telex();
    let mut engine = typed(&telex, "vieejt nam ");
    let cached = engine.dfa_state_count();
    let mut clone = engine.clone();
    type_on(&mut clone, "nguoiwf thuowng ");
    assert_eq!(clone.output(), "");
    assert_eq!(clone.dfa_state_count(), cached);
    // The engine types right while the clone lives, and caches again once it is gone.
    type_on(&mut engine, "xuaan");
    assert_eq!(engine.output(), "xuân");
    assert_eq!(engine.dfa_state_count(), cached);
    drop(clone);
    type_on(&mut engine, " hoaf");
    assert_eq!(engine.output(), "hòa");
    assert!(engine.dfa_state_count() > cached);
}

#[test]
fn keys_type_the_same_the_second_time() {
    // A key whose rule types a capital the key does not carry (Telex 2 `}` is `Ư`, Microsoft
    // layout `!` is `Ă`) must not lose it once cached; a clone, which never caches, shows it.
    let methods = [
        InputMethod::telex(),
        InputMethod::vni(),
        InputMethod::viqr(),
        InputMethod::microsoft_layout(),
        InputMethod::telex_2(),
        InputMethod::telex_vni(),
        InputMethod::telex_vni_viqr(),
        InputMethod::vni_french_layout(),
        InputMethod::telex_w(),
    ];
    for im in &methods {
        for key in (b'!'..=b'~').map(char::from) {
            for keys in [format!("{key}"), format!("t{key}"), format!("tu{key}"), format!("{key}a")]
            {
                let first = state(&typed(im, &keys));
                let mut engine = typed(im, &keys);
                engine.reset();
                type_on(&mut engine, &keys);
                assert_eq!(state(&engine), first, "{keys:?} typed again");
            }
        }
    }
    let telex_2 = InputMethod::telex_2();
    let engine = Engine::new(telex_2.clone());
    let mut clone = engine.clone();
    type_on(&mut clone, "} { }");
    drop(clone);
    let mut engine = engine;
    type_on(&mut engine, "} { }");
    assert_eq!(engine.get_processed_str(OutputOptions::FULL_TEXT), "Ư Ơ Ư");
}

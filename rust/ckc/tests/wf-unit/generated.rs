use super::{
    EAsk,
    checker::{open, refused},
    exercise, harness, oracle, reference as r,
    scenes::{self, Generated, generated},
};
use proptest::prelude::*;
fn generated_strategy() -> impl Strategy<Value = Generated> {
    (any::<u8>(), 0_u8..6, -8_i16..9, 1_u8..6)
}

#[test]
fn p1_generated_grid() {
    harness::check(1, Just(()), |()| {
        scenes::grid().map_err(proptest::test_runner::TestCaseError::fail)
    });
}

#[test]
fn p1_generated_patient_programs() {
    harness::check(96, (generated_strategy(), any::<bool>()), |(mut g, q)| {
        g.0 |= 1;
        for shape in 0..6 {
            g.1 = shape;
            prop_assert_eq!(scenes::compare(g, q), Ok(()), "shape {}", shape);
        }
        Ok(())
    });
}

#[test]
fn p1_generated_arbitrary_byte_splices() {
    harness::check(
        128,
        (
            generated_strategy(),
            any::<u16>(),
            0usize..100,
            proptest::collection::vec(any::<u8>(), 1..40),
        ),
        |(g, at, remove, patch)| {
            let p = generated(g);
            let m = oracle::evaluate(&p).truth;
            let correct = r::lines(&m, &r::doc(&p)).concat().into_bytes();
            let offset = usize::from(at) % (correct.len() + 1);
            let mut changed = correct.clone();
            changed.splice(offset..(offset + remove).min(correct.len()), patch);
            if changed == correct {
                changed.push(0);
            }
            let want = refused(&format!(
                "model(line({}))",
                exercise::first_difference(&correct, &changed)
            ));
            let mut warm = open(&vec![r::document(&p)]).unwrap();
            prop_assert_eq!(warm(&vec![], &vec![], &EAsk::Model(changed)), want);
            Ok(())
        },
    );
}

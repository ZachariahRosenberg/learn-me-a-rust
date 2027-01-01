use crate::ch2;

#[test]
fn test_generate_number() {
    let secret_number = ch2::generate_secret_number();
    assert!(1 <= secret_number && secret_number < 101);
}

#[test]
fn test_compare_input_against_target() {
    let target = 5;

    assert!(ch2::compare_input_against_target(&5, &target));
    assert!(!ch2::compare_input_against_target(&4, &target));
    assert!(!ch2::compare_input_against_target(&6, &target));
}

#[test]
fn test_parse_user_input() {
    // test good inputs
    let targets = vec![50, 25, 75, 333, 0];
    let inputs = vec!["50", "25", "75", "333", "0"];

    let mut parsed_result: u32;
    for (target, input) in targets.iter().zip(inputs.iter()) {
        parsed_result = ch2::parse_user_input(input).unwrap();
        assert_eq!(parsed_result, *target);
    }
}

#[test]
#[should_panic]
fn test_bad_parse_user_input() {
    // test poor inputs
    let inputs = vec!["nope", "", "0.a", "32.5"];

    for input in inputs {
        ch2::parse_user_input(input).unwrap();
    }
}

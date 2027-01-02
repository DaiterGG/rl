use bevy::prelude::*;

use super::close_after_one_second;
use super::gun_front_layering;
use super::player_wall_collision;
use super::screenshots;

const AVAILABLE_TESTS: &[&str] = &[
    "close-after-one-second",
    "gun-front-layering",
    "player-wall-collision",
];

pub fn requested_test() -> Result<Option<String>, String> {
    parse_test_args(std::env::args_os().skip(1))
}

fn parse_test_args(
    arguments: impl IntoIterator<Item = std::ffi::OsString>,
) -> Result<Option<String>, String> {
    let mut args = arguments.into_iter();
    let mut test_name = None;

    while let Some(argument) = args.next() {
        if argument == "--int-test" {
            if test_name.is_some() {
                return Err("Only one --int-test may be specified.".to_owned());
            }

            let Some(name) = args.next() else {
                return Err("Expected a test name after --int-test.".to_owned());
            };
            let name = name
                .into_string()
                .map_err(|_| "The --int-test name must be valid UTF-8.".to_owned())?;
            test_name = Some(name);
        } else if argument.to_string_lossy().starts_with("--int-test=") {
            return Err("Use --int-test <test_name>.".to_owned());
        }
    }

    Ok(test_name)
}

pub fn install(app: &mut App, test_name: &str) -> Result<(), String> {
    match test_name {
        "close-after-one-second" => {
            screenshots::install(app)?;
            close_after_one_second::install(app);
            Ok(())
        }
        "player-wall-collision" => {
            player_wall_collision::install(app);
            Ok(())
        }
        "gun-front-layering" => {
            screenshots::install(app)?;
            gun_front_layering::install(app);
            Ok(())
        }
        _ => Err(format!(
            "Unknown integration test '{test_name}'. Available tests: {}.",
            AVAILABLE_TESTS.join(", ")
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<std::ffi::OsString> {
        values.iter().map(std::ffi::OsString::from).collect()
    }

    #[test]
    fn integration_test_is_opt_in_and_requires_a_name() {
        assert_eq!(parse_test_args(args(&[])), Ok(None));
        assert_eq!(
            parse_test_args(args(&["--int-test", "close-after-one-second"])),
            Ok(Some("close-after-one-second".to_owned()))
        );
        assert!(parse_test_args(args(&["--int-test"])).is_err());
    }

    #[test]
    fn integration_test_flag_cannot_be_repeated_or_combined_with_equals() {
        assert!(parse_test_args(args(&["--int-test", "first", "--int-test", "second"])).is_err());
        assert!(parse_test_args(args(&["--int-test=close-after-one-second"])).is_err());
    }
}

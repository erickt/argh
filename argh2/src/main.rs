#![allow(unused_variables, dead_code)]

use crate::parser::*;

mod from_args;
mod parser;

#[derive(Debug)]
struct GoUp {
    jump: bool,
    height: usize,
    pilot_name: Option<String>,
    optionals: Vec<String>,
    fooey: String,
    args: Vec<String>,
}

impl GoUp {
    fn from_args(args: &[&str]) -> Result<Self, Error> {
        let mut parser = Parser::new(args.iter().map(|s| *s));

        let mut jump = false;
        let mut height = None;
        let mut pilot_name = None;
        let mut optionals = vec![];
        let mut fooey = None;
        let mut args = vec![];

        parser.parse(ParseFlags {
            options: &mut [
                ParseFlag {
                    description: "whether or not to jump",
                    short: Some('j'),
                    long: "jump",
                    kind: FlagKind::Switch(&mut jump),
                },
                ParseFlag {
                    description: "how high to go",
                    short: None,
                    long: "height",
                    kind: FlagKind::Option(&mut height),
                },
                ParseFlag {
                    description: "an optional nickname for the pilot",
                    short: None,
                    long: "pilot-name",
                    kind: FlagKind::Option(&mut pilot_name),
                },
                ParseFlag {
                    description: "repeating optionals",
                    short: Some('o'),
                    long: "optionals",
                    kind: FlagKind::Repeating(&mut optionals),
                },
            ],
            positionals: (&mut [&mut fooey as _]).into_iter(),
            positional_repeating: Some(&mut args),
        })?;

        let mut missing_requirements = MissingRequirements::default();
        if height.is_none() {
            missing_requirements.missing_option("--height");
        }

        if fooey.is_none() {
            missing_requirements.missing_positional("fooey");
        }

        missing_requirements.err_on_any()?;

        let height = height.unwrap();
        let fooey = fooey.unwrap();

        Ok(GoUp { jump, height, pilot_name, optionals, fooey, args })
    }
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let args_str = args.iter().map(|s| s.as_str()).collect::<Vec<_>>();

    match GoUp::from_args(&args_str[1..]) {
        Ok(go_up) => {
            println!("{:#?}", go_up);
        }
        Err(err) => {
            println!("{}", err.0);
        }
    }
}

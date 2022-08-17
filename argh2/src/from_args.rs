/*
trait FromArgs: Sized {
    /*
    fn description() -> &'static str;

    fn flags() -> &'static [Flag];
    */

    fn from_args(args: &[&str]) -> Result<T, Error>;
}

trait FromArg {
    fn from_arg(value: &str) -> Result<Self, String>;
}

struct Error;

#[derive(Debug)]
struct Flag {
    short: Option<char>,
    long: &'static str,
    description: &'static str,
    optionality: Optionality,
    kind: FlagKind,
}

#[derive(Debug)]
enum Optionality {
    None,
    Optional,
    Repeating,
}

#[derive(Debug)]
enum FlagKind {
    Switch,
    Option {
        arg_name: &'static str,
    }
}

struct Cmd {
    foo: u32,
    bar: String,
}

impl<T> FromArg for T
where T: FromStr,
      T::Err: std::fmt::Display,
{
    fn from_arg(value: &str) -> Result<Self, String> {
        T::from_str(value).map_err(|err| err.to_string())
    }
}

impl FromArgs for Cmd {
    /*
    fn description() -> &'static str { "hello world" }

    fn flags() -> &'static [Flag] {
        &[Flag {
            short: None,
            long: "foo",
            description: "description",
            optionality: Optionality::None,
            kind: FlagKind::Switch,
        }]
    }
    */

    fn from_args(_command_name: &[&str], args: &[&str]) -> Result<Self, Error> {


        let flags = Self::flags();
        println!("{:#?}", flags);
        panic!()
    }
}
*/

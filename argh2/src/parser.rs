const NEWLINE_INDENT: &str = "\n    ";

#[derive(Debug)]
pub struct Error(pub String);

pub struct Parser<'a, T>
where
    T: Iterator<Item = &'a str>,
{
    args: T,
    state: ParserState,
}

fn unrecognized_argument(arg: &str) -> Error {
    Error(format!("Unrecognized argument: {arg}"))
}

enum ParserState {
    Flags,
    Positionals,
}

impl<'it, T> Parser<'it, T>
where
    T: Iterator<Item = &'it str>,
{
    pub fn new(args: T) -> Self {
        Self { args, state: ParserState::Flags }
    }

    pub fn parse<'a, 'b>(&mut self, mut flags: ParseFlags<'a, 'b>) -> Result<(), Error> {
        while let Some(arg) = self.next()? {
            match arg {
                Arg::Short(short) => {
                    let flag = flags.find_short(short)?;
                    self.parse_flag(arg, flag)?;
                }
                Arg::Long(long) => {
                    let flag = flags.find_long(long)?;
                    self.parse_flag(arg, flag)?;
                }
                Arg::Free(free) => {
                    if let Some(slot) = flags.positionals.next() {
                        slot.parse_flag(free)?;
                    } else if let Some(ref mut slot) = flags.positional_repeating {
                        slot.parse_flag(free)?;
                    } else {
                        return Err(unrecognized_argument(free));
                    }
                }
            }
        }

        Ok(())
    }

    fn parse_flag<'a>(&mut self, arg: Arg<'it>, flag: &mut ParseFlag<'a>) -> Result<(), Error> {
        match flag.kind {
            FlagKind::Switch(ref mut slot) => {
                **slot = true;
            }
            FlagKind::Option(ref mut slot) | FlagKind::Required(ref mut slot) => {
                let arg = self
                    .next_free()
                    .ok_or_else(|| Error(format!("No value provided for option '{arg:?}'")))?;

                slot.parse_flag(arg)?;
            }
            FlagKind::Repeating(ref mut slot) => {
                let arg = self
                    .next_free()
                    .ok_or_else(|| Error(format!("No value provided for option '{arg:?}'")))?;

                slot.parse_flag(arg)?;
            }
        }

        Ok(())
    }

    fn next(&mut self) -> Result<Option<Arg<'it>>, Error> {
        loop {
            let arg = if let Some(arg) = self.args.next() {
                arg
            } else {
                return Ok(None);
            };

            match self.state {
                ParserState::Flags => {
                    if arg == "--" {
                        self.state = ParserState::Positionals;
                        continue;
                    }

                    if let Some(arg) = arg.strip_prefix("--") {
                        return Ok(Some(Arg::Long(arg)));
                    } else if let Some(arg) = arg.strip_prefix('-') {
                        let mut chars = arg.chars();
                        let short = chars.next().ok_or_else(|| unrecognized_argument(arg))?;
                        if chars.next().is_some() {
                            return Err(unrecognized_argument(arg));
                        }
                        return Ok(Some(Arg::Short(short)));
                    } else {
                        return Ok(Some(Arg::Free(arg)));
                    }
                }
                ParserState::Positionals => {
                    return Ok(Some(Arg::Free(arg)));
                }
            }
        }
    }

    pub fn next_free(&mut self) -> Option<&'it str> {
        self.args.next()
    }
}

#[derive(Debug)]
enum Arg<'a> {
    Short(char),
    Long(&'a str),
    Free(&'a str),
}

pub struct ParseFlags<'a, 'b: 'a> {
    pub options: &'b mut [ParseFlag<'a>],
    pub positionals: std::slice::IterMut<'b, &'a mut dyn ParseOption>,
    pub positional_repeating: Option<&'a mut dyn ParseRepeating>,
}

impl<'a, 'b> ParseFlags<'a, 'b> {
    fn find_short(&mut self, arg: char) -> Result<&mut ParseFlag<'a>, Error> {
        for flag in self.options.iter_mut() {
            if let Some(short) = flag.short {
                if short == arg {
                    return Ok(flag);
                }
            }
        }

        Err(unrecognized_argument(&format!("-{arg}")))
    }

    fn find_long(&mut self, arg: &str) -> Result<&mut ParseFlag<'a>, Error> {
        for flag in self.options.iter_mut() {
            if flag.long == arg {
                return Ok(flag);
            }
        }

        Err(unrecognized_argument(&format!("--{arg}")))
    }
}

#[derive(Default)]
pub struct MissingRequirements {
    options: Vec<&'static str>,
    positionals: Vec<&'static str>,
}

impl MissingRequirements {
    pub fn missing_option(&mut self, name: &'static str) {
        self.options.push(name);
    }

    pub fn missing_positional(&mut self, arg: &'static str) {
        self.positionals.push(arg);
    }

    pub fn err_on_any(self) -> Result<(), Error> {
        if self.options.is_empty() && self.positionals.is_empty() {
            return Ok(());
        }

        let mut output = String::new();

        if !self.options.is_empty() {
            output.push_str("Required options not provided:");
            for option in &self.options {
                output.push_str(NEWLINE_INDENT);
                output.push_str(option);
            }
        }

        if !self.positionals.is_empty() {
            if !self.options.is_empty() {
                output.push_str("\n\n");
            }

            output.push_str("Required positional arguments not provided:");
            for arg in &self.positionals {
                output.push_str(NEWLINE_INDENT);
                output.push_str(arg);
            }
        }

        output.push('\n');

        Err(Error(output))
    }
}
pub struct ParseFlag<'a> {
    pub description: &'a str,
    pub short: Option<char>,
    pub long: &'static str,
    pub kind: FlagKind<'a>,
}

pub enum FlagKind<'a> {
    Switch(&'a mut bool),
    Option(&'a mut dyn ParseOption),
    Required(&'a mut dyn ParseOption),
    Repeating(&'a mut dyn ParseRepeating),
}

pub trait ParseOption {
    fn parse_flag(&mut self, arg: &str) -> Result<(), Error>;
}

impl<T> ParseOption for Option<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    fn parse_flag(&mut self, arg: &str) -> Result<(), Error> {
        if self.is_some() {
            return Err(Error("duplicate values provided".to_string()));
        }

        let value = arg.parse::<T>().map_err(|err| Error(err.to_string()))?;
        *self = Some(value);
        Ok(())
    }
}

pub trait ParseRepeating {
    fn parse_flag(&mut self, arg: &str) -> Result<(), Error>;
}

impl<T> ParseRepeating for Vec<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    fn parse_flag(&mut self, arg: &str) -> Result<(), Error> {
        let value = arg.parse::<T>().map_err(|err| Error(err.to_string()))?;
        self.push(value);
        Ok(())
    }
}

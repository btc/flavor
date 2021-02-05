// nom docs: https://docs.rs/nom/6.1.0/nom/
// nom impl details: https://github.com/Geal/nom/tree/master/doc
// nom combinators: https://github.com/Geal/nom/blob/master/doc/choosing_a_combinator.md

use nom::bytes::complete::tag;
use nom::bytes::complete::take_while;
use nom::character::complete::multispace1;
use nom::sequence::{tuple, separated_pair};
use nom::IResult;
use std::cmp::Eq;
use std::collections::HashSet;
use std::convert::From;
use nom::combinator::recognize;
use nom::branch::alt;

#[derive(Default, Debug)]
struct ParseResult {
    names: HashSet<String>,
}

impl From<&str> for ParseResult {
    fn from(s: &str) -> Self {
        let mut p = ParseResult::default();
        p.insert_str(s);
        p
    }
}

impl From<String> for ParseResult {
    fn from(s: String) -> Self {
        let mut p = ParseResult::default();
        p.insert(s);
        p
    }
}

impl ParseResult {
    fn insert_str(&mut self, s: &str) {
        self.insert(s.to_owned());
    }

    fn insert(&mut self, s: String) {
        self.names.insert(s);
    }

    fn names_as_refs(&self) -> HashSet<&str> {
        self.names.iter().map(|s| s.as_ref()).collect()
    }
}

fn example1_basic(input: &str) -> IResult<&str, ParseResult> {
    let (input, _) = eg(input)?;
    let (input, _) = multispace1(input)?;
    let (input, out) = word(input)?;
    return Ok((input, ParseResult::from(out)));
}

// recognizes ingredients in format "pepper, bell" or "palm, hearts of"
fn qualified(input: &str) -> IResult<&str, ParseResult> {
    let (input, (base, _, _, qualifier)) = alt((
        tuple((word, tag(","), multispace1, word2)),
        tuple((word, tag(","), multispace1, word)),
    ))(input)?;
    let mut r = ParseResult::from(format!("{} {}", qualifier, base));
    r.insert(format!("{}, {}", base, qualifier));
    Ok((input, r))
}

fn word(input: &str) -> IResult<&str, &str> {
    fn is_valid(c: char) -> bool {
        c.is_alphabetic() || c == '’' || c == '-'
    }
    let (input, out) = take_while(is_valid)(input)?;
    Ok((input, out.into()))
}

fn word2(input: &str) -> IResult<&str, &str> {
    recognize(separated_pair(word, multispace1, word))(input)
}


fn eg(input: &str) -> IResult<&str, &str> {
    tag("e.g.")(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;
    use literal::{set, SetLiteral};
    use std::collections::HashSet;
    use std::fmt::Debug;

    type TestCase = (&'static str, HashSet<&'static str>);
    type TestCasePrimitive = (&'static str, &'static str);
    type Combinator = fn(&str) -> IResult<&str, ParseResult>;
    type CombinatorStr = fn(&str) -> IResult<&str, &str>;

    #[test]
    fn test_qualified() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("pepper, bell", set! {"bell pepper", "pepper, bell"}),
            (
                "palm, hearts of",
                set! {"hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(qualified, cases.as_slice());
    }

    #[test]
    fn test_example1basic() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("e.g. curry", set! {"curry"}),
            ("e.g.    curry", set! {"curry"}),
        ];
        return run_test_cases_on_combinator(example1_basic, cases.as_slice());
    }

    #[test]
    fn test_word() -> anyhow::Result<()> {
        let cases: Vec<TestCasePrimitive> =
            vec![("pepper", "pepper"), ("LAMB’S-QUARTER", "LAMB’S-QUARTER")];
        return run_test_cases_on_str_combinator(word, cases.as_slice());
    }

    fn run_test_cases_on_combinator(f: Combinator, cases: &[TestCase]) -> anyhow::Result<()> {
        for test_case in cases {
            let (_, result) = f(&test_case.0)?;
            assert_eq!(test_case.1, result.names_as_refs());
        }
        Ok(())
    }

    fn run_test_cases_on_str_combinator(
        f: CombinatorStr,
        cases: &[TestCasePrimitive],
    ) -> anyhow::Result<()> {
        for test_case in cases {
            let (_, result) = f(&test_case.0)?;
            assert_eq!(test_case.1, result);
        }
        Ok(())
    }
}
// TODO let top-level combinator use complete( to transform incomplete to err
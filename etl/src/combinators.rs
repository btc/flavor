// nom docs: https://docs.rs/nom/6.1.0/nom/
// nom impl details: https://github.com/Geal/nom/tree/master/doc
// nom combinators: https://github.com/Geal/nom/blob/master/doc/choosing_a_combinator.md

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::bytes::complete::take_while;
use nom::character::complete::{multispace0, multispace1};
use nom::combinator::{map, recognize};
use nom::error::{context, ErrorKind, ParseError};
use nom::sequence::{separated_pair, tuple, preceded};
use nom::IResult;
use std::cmp::Eq;
use std::collections::HashSet;
use std::convert::From;
use std::ops::Add;
use nom::Err::Error;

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

impl Add for ParseResult {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let mut ret = ParseResult::default();
        for x in self.names {
            ret.insert(x);
        }
        for x in other.names {
            ret.insert(x);
        }
        return ret;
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

fn aka(i: &str) -> IResult<&str, ParseResult> {
    let (i, result) = context(
        "aka",
        alt((
                preceded(tag("aka "), conjunction),
                preceded(tag("aka "), ingredient),
            )))(i)?;
    Ok((i, result))
}

fn conjunction(i: &str) -> IResult<&str, ParseResult> {
    let (i, (fst, _, snd)) = context(
        "conjunction",
        alt((tuple((ingredient, multispace1, and_ing)), tuple((ingredient, multispace1, or_ing)))),
    )(i)?;
    let combined = fst + snd;
    Ok((i, combined))
}

fn and_ing(i: &str) -> IResult<&str, ParseResult> {
    let (i, (_, _, ing)) = context(
        "and ingredient",
        tuple((tag("and"), multispace1, ingredient)),
    )(i)?;
    Ok((i, ing))
}

fn or_ing(i: &str) -> IResult<&str, ParseResult> {
    let (i, (_, _, ing)) =
        context("or ingredient", tuple((tag("or"), multispace1, ingredient)))(i)?;
    Ok((i, ing))
}

fn ingredient(i: &str) -> IResult<&str, ParseResult> {
    let (i, out) = alt((
        map(
            recognize(tuple((word, multispace1, word, multispace1, word))),
            ParseResult::from,
        ),
        map(
            recognize(tuple((word, multispace1, word))),
            ParseResult::from,
        ),
        qualified,
        map(word, ParseResult::from),
    ))(i)?;
    Ok((i, out))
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
    if input.starts_with("or ") || input.starts_with("and ") {
        let e = nom::error::Error{input, code: nom::error::ErrorKind::ParseTo};
        let r = nom::Err::Error(e);
        return Err(r);
    }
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
    use nom::error::VerboseError;

    type TestCase = (&'static str, HashSet<&'static str>);
    type TestCasePrimitive = (&'static str, &'static str);
    type Combinator = fn(&str) -> IResult<&str, ParseResult>;
    type CombinatorStr = fn(&str) -> IResult<&str, &str>;

    #[test]
    fn test_aka() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            (
                "aka nice green eggs or light blue cheese",
                set! {"nice green eggs", "light blue cheese"},
            ),
            (
                "aka green eggs or blue cheese",
                set! {"green eggs", "blue cheese"},
            ),
            ("aka eggs or cheese", set! {"eggs", "cheese"}),
            (
                "aka eggs, green or pepper, bell",
                set! {"eggs, green", "green eggs", "bell pepper", "pepper, bell"},
            ),
            (
                "aka eggs, nice green or palm, hearts of",
                set! {"nice green eggs", "eggs, nice green", "hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(aka, cases.as_slice());
    }

    #[test]
    fn test_conjunction() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            (
                "nice green eggs or light blue cheese",
                set! {"nice green eggs", "light blue cheese"},
            ),
            (
                "green eggs or blue cheese",
                set! {"green eggs", "blue cheese"},
            ),
            ("eggs or cheese", set! {"eggs", "cheese"}),
            (
                "eggs, green or pepper, bell",
                set! {"eggs, green", "green eggs", "bell pepper", "pepper, bell"},
            ),
            (
                "eggs, nice green or palm, hearts of",
                set! {"nice green eggs", "eggs, nice green", "hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(conjunction, cases.as_slice());
    }

    #[test]
    fn test_or_ing() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("or light blue cheese", set! {"light blue cheese"}),
            ("or blue cheese", set! {"blue cheese"}),
            ("or cheese", set! {"cheese"}),
            ("or pepper, bell", set! {"bell pepper", "pepper, bell"}),
            (
                "or palm, hearts of",
                set! {"hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(or_ing, cases.as_slice());
    }

    #[test]
    fn test_and_ing() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("and light blue cheese", set! {"light blue cheese"}),
            ("and blue cheese", set! {"blue cheese"}),
            ("and cheese", set! {"cheese"}),
            ("and pepper, bell", set! {"bell pepper", "pepper, bell"}),
            (
                "and palm, hearts of",
                set! {"hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(and_ing, cases.as_slice());
    }

    #[test]
    fn test_ingredient() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("light blue cheese", set! {"light blue cheese"}),
            ("blue cheese", set! {"blue cheese"}),
            ("cheese", set! {"cheese"}),
            ("pepper, bell", set! {"bell pepper", "pepper, bell"}),
            (
                "palm, hearts of",
                set! {"hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(ingredient, cases.as_slice());
    }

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
            match f(&test_case.0) {
                Err(e) => {
                    println!("test case: {:#?}", test_case);
                    println!("parsed verbose: {:#?}", e);
                    return Err(anyhow!(e))
                },
                _ => {
                    let (_, result) = f(&test_case.0)?;
                    assert_eq!(test_case.1, result.names_as_refs());
                }
            }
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
// nom docs: https://docs.rs/nom/6.1.0/nom/
// nom impl details: https://github.com/Geal/nom/tree/master/doc
// nom combinators: https://github.com/Geal/nom/blob/master/doc/choosing_a_combinator.md

use nom::bytes::complete::tag;
use nom::bytes::complete::take_while;
use nom::character::complete::multispace1;
use nom::sequence::tuple;
use nom::IResult;
use std::collections::HashSet;

#[derive(Default)]
struct ParseResult {
    names: HashSet<String>,
}

impl ParseResult {
    fn from(s: &str) -> Self {
        let mut p = ParseResult::default();
        p.insert(s);
        p
    }

    fn insert(&mut self, s: &str) -> &mut ParseResult {
        self.names.insert(s.to_owned());
        self
    }
}

type Combinator = fn(&str) -> IResult<&str, ParseResult>;

fn ingredient_title(input: &str) -> IResult<&str, &str> {
    take_while(is_alphabetic)(input)
}

fn example1_basic(input: &str) -> IResult<&str, ParseResult> {
    let (input, _) = eg(input)?;
    let (input, _) = multispace1(input)?;
    let (input, out) = take_while(is_alphabetic)(input)?;
    return Ok((input, ParseResult::from(out)));
}

fn example1_basic2(input: &str) -> IResult<&str, &str> {
    let (input, (_, _, token)) = tuple((eg, multispace1, take_while(is_alphabetic)))(input)?;
    Ok((input, token))
}

fn post_qualified(input: &str) -> IResult<&str, ParseResult> {
    Ok((input, ParseResult::default()))
}

fn eg(input: &str) -> IResult<&str, &str> {
    tag("e.g.")(input)
}

fn is_alphabetic(c: char) -> bool {
    c.is_alphabetic()
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::get_some_titles;
    use anyhow::anyhow;
    use literal::{set, SetLiteral};
    use std::collections::HashSet;

    type TestCase = (&'static str, HashSet<&'static str>);

    fn as_strings(hash: &HashSet<&str>) -> HashSet<String> {
        hash.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_post_qualified() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![("pepper, bell", set! {"bell pepper", "pepper, bell"})];
        return run_test_cases_on_combinator(post_qualified, &cases);
    }

    #[test]
    fn test_combinator_example1basic() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("e.g. curry", set! {"curry"}),
            ("e.g.    curry", set! {"curry"}),
        ];
        return run_test_cases_on_combinator(example1_basic, &cases);
    }

    // a helper function
    fn run_test_cases_on_combinator(f: Combinator, cases: &[TestCase]) -> anyhow::Result<()> {
        for test_case in cases {
            let (_, result) = f(&test_case.0)?;
            assert_eq!(as_strings(&test_case.1), result.names);
        }
        Ok(())
    }
}
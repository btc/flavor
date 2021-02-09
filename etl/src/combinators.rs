// nom docs: https://docs.rs/nom/6.1.0/nom/
// nom impl details: https://github.com/Geal/nom/tree/master/doc
// nom combinators: https://github.com/Geal/nom/blob/master/doc/choosing_a_combinator.md

use crate::food_data::new_trie;
use lazy_static::lazy_static;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::bytes::complete::take_while;
use nom::character::complete::{multispace0, multispace1};
use nom::combinator::{complete, map, recognize};
use nom::error::{context, ErrorKind, ParseError};
use nom::multi::{many0, separated_list1};
use nom::sequence::{delimited, pair, preceded, separated_pair, terminated, tuple};
use nom::Err::Error;
use nom::IResult;
use std::cmp::Eq;
use std::collections::HashSet;
use std::convert::From;
use std::fmt;
use std::fmt::Debug;
use std::iter::FromIterator;
use std::ops::Add;

#[derive(Default, Debug)]
struct ParseResult {
    names: HashSet<String>,
}

impl fmt::Display for ParseResult {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.names.fmt(f)
    }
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

impl From<(ParseResult, ParseResult)> for ParseResult {
    fn from((a, b): (ParseResult, ParseResult)) -> Self {
        a + b
    }
}

impl FromIterator<ParseResult> for ParseResult {
    fn from_iter<I: IntoIterator<Item = ParseResult>>(iter: I) -> Self {
        let mut p = ParseResult::default();
        for other in iter {
            for elem in other.names {
                p.insert(elem);
            }
        }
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

fn complete_title(i: &str) -> IResult<&str, ParseResult> {
    let (remainder, output) = alt((
        map(
            separated_pair(
                leftside,
                multispace1,
                delimited(tag("("), parenthesized, tag(")")),
            ),
            ParseResult::from,
        ),
        leftside,
    ))(i)?;
    if remainder.is_empty() || true {
        return Ok((remainder, output));
    }

    // TODO extract
    let e = nom::error::Error {
        input: i,
        code: nom::error::ErrorKind::Complete,
    };
    let r = nom::Err::Error(e);
    return Err(r);
}

fn leftside(i: &str) -> IResult<&str, ParseResult> {
    alt((
        conjunction,
        map(
            separated_pair(ing_in_general, tag(", "), or_ing),
            ParseResult::from,
        ),
        ing_in_general,
        map(
            // TODO: this is duplicated in see also. consider refactoring
            separated_pair(ingredient_list, tag(", "), and_ing),
            ParseResult::from,
        ),
        ingredient,
    ))(i)
}

fn parenthesized(i: &str) -> IResult<&str, ParseResult> {
    alt((
        map(
            separated_pair(see_also, tag(", e.g., "), ingredient_list),
            ParseResult::from,
        ),
        map(
            separated_pair(see_also, tag("; "), ingredient),
            ParseResult::from,
        ),
        map(
            separated_pair(alt((aka, and_ing)), tag("; "), see_also),
            ParseResult::from,
        ),
        see_also,
        aka,
    ))(i)
}

fn see_also(i: &str) -> IResult<&str, ParseResult> {
    // NB: some of these can be combined into alts
    // but maybe it's clearer this way at the cost of a little more backtracking
    alt((
        //  "see also eggs, peppers, etc.",
        // "eggs, nice green; palm, hearts of",
        preceded(tag("see also similar "), ingredient),
        preceded(
            tag("see also "),
            alt((
                terminated(ingredient_list, tag(", etc.")),
                conjunction,
                map(
                    separated_pair(ingredient_list, tag(", "), and_ing),
                    ParseResult::from,
                ),
                ingredient_list,
                ingredient,
            )),
        ),
        preceded(tag("see "), alt((ingredient_list, ingredient))),
    ))(i)
}

fn ingredient_list(i: &str) -> IResult<&str, ParseResult> {
    // "eggs, green; pepper, bell",
    let (i, vec) = alt((
        separated_list1(tag("; "), qualified),
        separated_list1(tag(", "), ingredient),
    ))(i)?;
    // we can unwrap because list1 matches at least one?
    let r = ParseResult::from_iter(vec);
    Ok((i, r))
}

fn aka(i: &str) -> IResult<&str, ParseResult> {
    alt((
        preceded(tag("aka "), conjunction),
        preceded(tag("aka "), ingredient),
    ))(i)
}

fn conjunction(i: &str) -> IResult<&str, ParseResult> {
    let (i, (fst, _, snd)) = alt((
        tuple((ingredient, multispace1, and_ing)),
        tuple((ingredient, multispace1, or_ing)),
    ))(i)?;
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

fn ing_in_general(i: &str) -> IResult<&str, ParseResult> {
    terminated(ingredient, alt((tag("—in general"), tag(", in general"))))(i)
}

fn ingredient(i: &str) -> IResult<&str, ParseResult> {
    let (i, out) = alt((
        map(word3, ParseResult::from),
        map(word2, ParseResult::from),
        qualified,
        map(word, ParseResult::from),
    ))(i)?;
    Ok((i, out))
}

// recognizes ingredients in format "pepper, bell" or "palm, hearts of"
fn qualified(input: &str) -> IResult<&str, ParseResult> {
    lazy_static! {
        static ref TRIE: trie_rs::Trie<u8> = new_trie();
    }
    let (input, (base, _, _, qualifier)) = alt((
        tuple((word, tag(","), multispace1, word2)),
        tuple((word, tag(","), multispace1, word)),
    ))(input)?;
    let qualified_form = format!("{}, {}", base, qualifier);

    if TRIE.predictive_search(&qualified_form).is_empty() {
        let e = nom::error::Error {
            input,
            code: nom::error::ErrorKind::ParseTo,
        };
        let r = nom::Err::Error(e);
        return Err(r);
    }

    let mut r = ParseResult::from(format!("{} {}", qualifier, base));
    r.insert(qualified_form);
    Ok((input, r))
}

fn word(input: &str) -> IResult<&str, &str> {
    if input.starts_with("or ")
        || input.starts_with("and ")
        || input.starts_with("e.g.")
        || input.starts_with("etc.")
    {
        let e = nom::error::Error {
            input,
            code: nom::error::ErrorKind::ParseTo,
        };
        let r = nom::Err::Error(e);
        return Err(r);
    }
    fn is_valid(c: char) -> bool {
        c.is_alphabetic() || c == '’' || c == '-'
    }
    let (input, out) = take_while(is_valid)(input)?;
    Ok((input, out.into()))
}

fn word3(i: &str) -> IResult<&str, &str> {
    let (j, fst) = word2(i)?;
    let (k, ws) = multispace1(j)?;
    let (m, snd) = word(k)?;
    if !snd.is_empty() {
        let start = 0;
        let end = fst.len() + ws.len() + snd.len();
        let joined = &i[start..end]; // a slice of i which is fst.len + space.len + snd.len chars long
        return Ok((m, joined));
    }
    let e = nom::error::Error {
        input: i,
        code: nom::error::ErrorKind::Tag,
    };
    let r = nom::Err::Error(e);
    return Err(r);
}

fn word2(i: &str) -> IResult<&str, &str> {
    let (j, fst) = word(i)?;
    let (k, ws) = multispace1(j)?;
    let (m, snd) = word(k)?;
    if !snd.is_empty() {
        let start = 0;
        let end = fst.len() + ws.len() + snd.len();
        let joined = &i[start..end]; // a slice of i which is fst.len + space.len + snd.len chars long
        return Ok((m, joined));
    }
    let e = nom::error::Error {
        input: i,
        code: nom::error::ErrorKind::Tag,
    };
    let r = nom::Err::Error(e);
    return Err(r);
}

fn eg(input: &str) -> IResult<&str, &str> {
    tag("e.g.")(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::get_some_titles;
    use anyhow::anyhow;
    use literal::{set, SetLiteral};
    use nom::error::ErrorKind::ParseTo;
    use nom::error::VerboseError;
    use nom::multi::separated_list0;
    use std::collections::HashSet;
    use std::fmt::Debug;

    type TestCase = (&'static str, HashSet<&'static str>);
    type TestCasePrimitive = (&'static str, &'static str);
    type Combinator = fn(&str) -> IResult<&str, ParseResult>;
    type CombinatorStr = fn(&str) -> IResult<&str, &str>;

    #[test]
    #[ignore]
    fn test_complete_title_on_real_data() -> anyhow::Result<()> {
        let titles = get_some_titles()?;
        for input in titles {
            let lower = input.to_lowercase();
            match complete_title(&lower) {
                Err(e) => {
                    return Err(anyhow!("error: {}", e));
                }
                Ok((remainder, result)) => {
                    assert_eq!(
                        "", remainder,
                        "remainder is expected to be empty. NB, input was '{}' and result is: '{}'",
                        input, result,
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_complete_title() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("apple (aka applepear)", set! {"apple", "applepear"}),
            ("ACHIOTE SEEDS", set! {"achiote seeds"}),
            (
                "ACHIOTE SEEDS (aka ANNATO SEEDS)",
                set! {"achiote seeds", "annato seeds"},
            ),
            (
                "nice green eggs and light blue cheese (see also carrots)",
                set! {"nice green eggs", "light blue cheese", "carrots"},
            ),
            (
                "garlic, onions, chives, and oil",
                set! {"garlic", "onions", "chives", "oil"},
            ),
            ("lemon", set! {"lemon"}),
            ("eggs—in general", set! {"eggs"}),
            ("garlic, in general", set! {"garlic"}),
            (
                "garlic, in general (aka black garlic)",
                set! {"black garlic", "garlic"},
            ),
            // TODO add valid qualifiers ("beans, black", set! {"beans, black", "black, beans"}),
        ];
        return run_test_cases_on_combinator(complete_title, cases.as_slice());
    }

    #[test]
    fn test_leftside() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            (
                "nice green eggs and light blue cheese",
                set! {"nice green eggs", "light blue cheese"},
            ),
            (
                "garlic, onions, chives, and oil",
                set! {"garlic", "onions", "chives", "oil"},
            ),
            ("lemon", set! {"lemon"}),
            ("eggs—in general", set! {"eggs"}),
            ("garlic, in general", set! {"garlic"}),
            // TODO add valid qualifiers ("beans, black", set! {"beans, black", "black, beans"}),
        ];
        return run_test_cases_on_combinator(leftside, cases.as_slice());
    }

    #[test]
    fn test_parenthesized() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("AKA ANNATO SEEDS", set! {"annato seeds"}),
            ("see also carrots", set! {"carrots"}),
            (
                "see also carrots, e.g., eggs, ham",
                set! {"eggs", "ham", "carrots"},
            ),
            ("see also carrots; eggs", set! {"eggs", "carrots"}),
            (
                "see also carrots, apples, and sticks",
                set! {"carrots", "apples", "sticks"},
            ),
            ("aka apples", set! {"apples"}),
            ("aka apples; see also sticks", set! {"apples", "sticks"}),
            ("and apples; see also sticks", set! {"apples", "sticks"}),
        ];
        return run_test_cases_on_combinator(parenthesized, cases.as_slice());
    }

    #[test]
    fn test_ing_in_general() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("eggs—in general", set! {"eggs"}),
            ("garlic, in general", set! {"garlic"}),
        ];
        return run_test_cases_on_combinator(ing_in_general, cases.as_slice());
    }

    #[test]
    fn test_see_also() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            (
                "see also nice green eggs and light blue cheese",
                set! {"nice green eggs", "light blue cheese"},
            ),
            ("see also similar green eggs", set! {"green eggs"}),
            ("see also eggs", set! {"eggs"}),
            (
                // NB it tries to match ingredients before ingredient lists. i would like it to try to match the comma as a list before matching the comma as a qualifier for the ingredient
                "see also eggs, peppers, etc.",
                set! {"eggs", "peppers"},
            ),
            (
                "see also eggs, nice green; palm, hearts of",
                set! {"nice green eggs", "eggs, nice green", "hearts of palm", "palm, hearts of"},
            ),
            ("see eggplant, bokchoy", set! {"eggplant", "bokchoy"}),
        ];
        return run_test_cases_on_combinator(see_also, cases.as_slice());
    }

    #[test]
    fn test_ingredient_list() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            (
                "nice green eggs, light blue cheese",
                set! {"nice green eggs", "light blue cheese"},
            ),
            (
                "green eggs, blue cheese",
                set! {"green eggs", "blue cheese"},
            ),
            // NB: if semi-colon, then treat comma-separated as qualified. otherwise, comma denotes ingredient list
            ("eggs, cheese", set! {"eggs", "cheese"}),
            (
                "eggs, green; pepper, bell",
                set! {"eggs, green", "green eggs", "bell pepper", "pepper, bell"},
            ),
            (
                "eggs, nice green; palm, hearts of",
                set! {"nice green eggs", "eggs, nice green", "hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(ingredient_list, cases.as_slice());
    }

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
            ("apple", set! {"apple"}),
        ];
        return run_test_cases_on_combinator(ingredient, cases.as_slice());
    }

    #[test]
    fn test_qualified() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("eggs, green", set! {"eggs, green", "green eggs"}),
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
        let cases: Vec<TestCasePrimitive> = vec![
            ("pepper", "pepper"),
            ("apple ", "apple"),
            ("LAMB’S-QUARTER", "LAMB’S-QUARTER"),
        ];
        return run_test_cases_on_str_combinator(word, cases.as_slice());
    }

    #[test]
    fn test_word2() -> anyhow::Result<()> {
        let cases: Vec<TestCasePrimitive> = vec![("red pepper", "red pepper"), ("a b c", "a b")];
        run_test_cases_on_str_combinator(word2, cases.as_slice())?;

        /*
        let expected_failures = vec![
            "apple ",
        ];
        for input in expected_failures {
            match word2(input) {
                Err(_) => {} // ok
                Ok((rem, got)) => panic!("expected Err but got '{}' for '{}'", got, input),
            }
        }

         */

        Ok(())
    }

    fn run_test_cases_on_combinator(f: Combinator, cases: &[TestCase]) -> anyhow::Result<()> {
        for test_case in cases {
            let input = test_case.0.to_lowercase();
            match f(&input) {
                Err(e) => {
                    return Err(anyhow!("input was: '{}'; err: {}", input, e));
                }
                Ok((remainder, result)) => {
                    assert_eq!(
                        "", remainder,
                        "remainder is expected to be empty. NB, input was '{}' and result is: '{}'",
                        test_case.0, result,
                    );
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
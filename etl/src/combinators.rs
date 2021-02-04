// nom docs: https://docs.rs/nom/6.1.0/nom/
// nom impl details: https://github.com/Geal/nom/tree/master/doc
// nom combinators: https://github.com/Geal/nom/blob/master/doc/choosing_a_combinator.md

use anyhow::Result;
use nom::bytes::complete::tag;
use nom::bytes::complete::take_while;
use nom::character::complete::multispace1;
use nom::sequence::tuple;
use nom::take_while1;
use nom::IResult;

fn example1_basic(input: &str) -> IResult<&str, String> {
    let (input, _) = eg(input)?;
    let (input, _) = multispace1(input)?;
    let (input, token) = take_while(is_alphabetic)(input)?;

    Ok((input, token.to_string()))
}

fn example1_basic2(input: &str) -> IResult<&str, String> {
    let (input, (_, _, token)) = tuple((eg, multispace1, take_while(is_alphabetic)))(input)?;

    Ok((input, token.to_string()))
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

    #[test]
    fn test_combinator_example1basic() {
        let cases = [("e.g. curry", "curry"), ("e.g.    curry", "curry")];
        for test_case in cases.iter() {
            // let titles = get_some_titles();
            let expected = Ok(("", test_case.1.to_string()));
            let got = example1_basic(test_case.0);
            assert_eq!(expected, got);

            assert_eq!(example1_basic(test_case.0), example1_basic2(test_case.0));
        }
    }
}
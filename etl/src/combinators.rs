// nom docs: https://docs.rs/nom/6.1.0/nom/
// nom impl details: https://github.com/Geal/nom/tree/master/doc
// nom combinators: https://github.com/Geal/nom/blob/master/doc/choosing_a_combinator.md

use nom::bytes::complete::tag;
use nom::bytes::complete::take_while;
use nom::character::complete::multispace1;
use nom::sequence::tuple;
use nom::IResult;

fn ingredient_title(input: &str) -> IResult<&str, String> {
    example1_basic(input)
}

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
    use anyhow::anyhow;

    #[test]
    fn test_combinator_example1basic() {
        let cases = [("e.g. curry", "curry"), ("e.g.    curry", "curry")];
        for test_case in cases.iter() {
            let expected = Ok(("", test_case.1.to_string()));
            let got = example1_basic(test_case.0);
            assert_eq!(expected, got);

            assert_eq!(example1_basic(test_case.0), example1_basic2(test_case.0));
        }
    }

    #[test]
    fn test_some_titles() -> anyhow::Result<()>{
        let titles = get_some_titles()?;
        for t in titles {
            let t = t.to_owned();
            let (_, got) = ingredient_title(&t)
                .map_err(|e|
                    anyhow!(e.to_string())
                )?;
            println!("{:?}", got);
            assert!(!got.is_empty());
            assert_eq!("foo", got);
        }
        Ok(())
    }
}
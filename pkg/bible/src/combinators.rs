// nom docs: https://docs.rs/nom/6.1.0/nom/
// nom impl details: https://github.com/Geal/nom/tree/master/doc
// nom combinators: https://github.com/Geal/nom/blob/master/doc/choosing_a_combinator.md

use std::collections::HashSet;
use std::convert::From;
use std::fmt;
use std::fmt::Debug;
use std::iter::FromIterator;
use std::ops::Add;

use anyhow::anyhow;
use lazy_static::lazy_static;
use nom::branch::alt;
use nom::bytes::complete::{tag, take_till, take_while};
use nom::character::complete::multispace1;
use nom::combinator::{all_consuming, map, opt, recognize, rest};
use nom::error::{ErrorKind, ParseError};
use nom::multi::separated_list1;
use nom::sequence::{
    delimited, preceded, separated_pair, terminated, tuple,
};
use nom::Finish;
use nom::IResult;

use scraper;

use crate::food_data::new_trie;

#[derive(Default, Debug)]
pub struct Parse {
    names: HashSet<String>,
}

impl fmt::Display for Parse {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.names.fmt(f)
    }
}

impl From<&str> for Parse {
    fn from(s: &str) -> Self {
        let mut p = Parse::default();
        p.insert_str(s);
        p
    }
}

impl From<String> for Parse {
    fn from(s: String) -> Self {
        let mut p = Parse::default();
        p.insert(s);
        p
    }
}

impl From<(Parse, Parse)> for Parse {
    fn from((a, b): (Parse, Parse)) -> Self {
        a + b
    }
}

impl FromIterator<Parse> for Parse {
    fn from_iter<I: IntoIterator<Item = Parse>>(iter: I) -> Self {
        let mut p = Parse::default();
        for other in iter {
            for elem in other.names {
                p.insert(elem);
            }
        }
        p
    }
}

impl Add for Parse {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let mut ret = Parse::default();
        for x in self.names {
            ret.insert(x);
        }
        for x in other.names {
            ret.insert(x);
        }
        return ret;
    }
}

impl Parse {
    fn insert_str(&mut self, s: &str) {
        self.insert(s.to_owned());
    }

    fn insert(&mut self, s: String) {
        self.names.insert(s);
    }

    fn remove<S: AsRef<str>>(&mut self, s: S) {
        self.names.remove(s.as_ref());
    }

    pub fn names_as_refs(&self) -> HashSet<&str> {
        self.names.iter().map(|s| s.as_ref()).collect()
    }

    pub fn names(&self) -> HashSet<String> {
        self.names.iter().map(|s| s.to_owned()).collect()
    }
}

pub fn parse_assoc_html(i: &str) -> anyhow::Result<Parse> {
    let (_, result) = complete_assoc(i)
        .finish()
        .map(|(rem, p)| (rem, filter_bare_modifiers(p)))
        .map_err(nom_error_to_anyhow_debuggable(i))?;
    Ok(result)
}

/// Removes single-word names that are bare adjective-modifiers,
/// not real ingredient names. These appear when `conjunction` parses
/// "X, dried or fresh" as `qualified("X, dried") + word("fresh")`.
fn filter_bare_modifiers(mut p: Parse) -> Parse {
    const BARE_MODIFIERS: &[&str] = &[
        "fresh", "dried", "wild", "sundried", "sun-dried",
        "winter", "summer",
    ];
    for &m in BARE_MODIFIERS {
        p.remove(m);
    }
    p
}

pub fn parse_title_html(i: &str) -> anyhow::Result<Parse> {
    let i = i.to_lowercase();
    let result = complete_title(&i)
        .finish()
        .map(|(_, p)| p)
        .map(filter_restricted)
        .map_err(nom_error_to_anyhow_debuggable(&i))?;
    Ok(result)
}

pub fn filter_restricted(mut p: Parse) -> Parse {
    lazy_static! {
        static ref restricted: Vec<&'static str> = { vec![
        "mixed",
        ]};
    }
    for elem in restricted.iter() {
        p.remove(elem);
    }
    return p;
}

pub fn nom_error_to_anyhow_debuggable(
    i: &str,
) -> impl '_ + Fn(nom::error::Error<&str>) -> anyhow::Error {
    return move |e: nom::error::Error<&str>| {
        let prefix = i.strip_suffix(e.input).unwrap_or("NULL");
        if prefix.is_empty() {
            return anyhow!("~> {}", e.input);
        } else {
            return anyhow!("{1}~~X~~>{0}", e.input, prefix,);
        }
    };
}

fn complete_title(i: &str) -> IResult<&str, Parse> {
    let (remainder, output) = alt((
        all_consuming(complete_assoc),
        all_consuming(qualified_scary),
        all_consuming(ingredient),
        all_consuming(map(
            separated_pair(
                leftside,
                multispace1,
                delimited(tag("("), parenthesized, tag(")")),
            ),
            Parse::from,
        )),
        all_consuming(map(
            separated_pair(
                qualified_scary,
                multispace1,
                delimited(tag("("), parenthesized, tag(")")),
            ),
            Parse::from,
        )),
    ))(i)?;

    Ok((remainder, output))
}

/// Matches trailing qualifier noise that follows a base ingredient:
/// `, e.g., <rest>` | `, esp. <rest>` | `, i.e., <rest>`
/// Also handles `, other, e.g., <rest>` and `, other, <rest>`.
/// Also handles optional trailing comma after the list.
/// The matched text is discarded — only the base ingredient matters.
fn trailing_qualifier(i: &str) -> IResult<&str, &str> {
    let (i, _) = alt((
        // ", other, e.g., ..." or ", other, esp. ..."
        recognize(tuple((
            tag(", other, "),
            alt((tag("e.g., "), tag("esp. "), tag("i.e., "))),
        ))),
        // ", esp. <qualifier>, e.g., ..." (esp before e.g.)
        recognize(tuple((
            tag(", esp. "),
            take_while(|c: char| c != ','),
            tag(", e.g., "),
        ))),
        // simple trailing qualifiers
        tag(", e.g., "),
        tag(", esp. "),
        tag(", i.e., "),
        // ", other, <rest>" without e.g.
        tag(", other, "),
    ))(i)?;
    // consume everything remaining
    rest(i)
}

/// Matches a trailing simple comma qualifier: `, <rest>`.
/// Greedy fallback — must be tried last in trailing_noise's alt() chain,
/// after more specific patterns like trailing_qualifier.
fn trailing_simple_qualifier(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag(", ")(i)?;
    // Must have at least one character after the comma
    if i.is_empty() {
        let e = nom::error::Error {
            input: i,
            code: ErrorKind::ParseTo,
        };
        return Err(nom::Err::Error(e));
    }
    rest(i)
}

/// Matches trailing parenthetical content: ` (<anything>)` optionally followed
/// by any remaining text. Extracts only the base ingredient before the paren.
/// Handles: `allspice (peak: autumn/winter)`, `apples (dried and fresh), apple cider, and apple juice`
fn trailing_parens(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag(" (")(i)?;
    // Find the closing paren
    let (i, _) = take_till(|c| c == ')')(i)?;
    let (i, _) = tag(")")(i)?;
    // Consume any remaining text after the closing paren
    rest(i)
}

/// Matches trailing plus-separated affinity patterns: ` + <rest>`.
/// Handles: `almond milk + almonds + oat flour + oil`
fn trailing_plus(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag(" + ")(i)?;
    rest(i)
}

/// Matches trailing slash patterns (spaced): ` / <rest>`.
/// Handles: `butter / ghee`, `hot chocolate / hot cocoa`
fn trailing_spaced_slash(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag(" / ")(i)?;
    rest(i)
}

/// Matches trailing slash patterns (unspaced): `/<rest>`.
/// Handles: `preserves/jams`, `ices/granitas`
fn trailing_nospace_slash(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag("/")(i)?;
    if i.is_empty() {
        let e = nom::error::Error {
            input: i,
            code: ErrorKind::ParseTo,
        };
        return Err(nom::Err::Error(e));
    }
    rest(i)
}

/// Matches trailing colon patterns: `: <rest>`.
/// Handles: `egg dishes: frittatas, omelets, scrambled`
fn trailing_colon(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag(": ")(i)?;
    rest(i)
}

/// Matches trailing em-dash followed by e.g.: `—e.g., <rest>`.
/// Handles: `squash—e.g., acorn, buttercup, butternut...`
fn trailing_emdash(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag("\u{2014}")(i)?; // em-dash
    rest(i)
}

/// Matches trailing bracket patterns: ` [<rest>]`.
/// Handles: `caribbean cuisines [+ cumin + garlic + ...]`
fn trailing_bracket(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag(" [")(i)?;
    let (i, _) = take_till(|c| c == ']')(i)?;
    let (i, _) = tag("]")(i)?;
    rest(i)
}

/// Matches trailing semicolon patterns: `; <rest>`.
/// Handles: `apples, dried or fresh; and apple juice`
fn trailing_semicolon(i: &str) -> IResult<&str, &str> {
    let (i, _) = tag("; ")(i)?;
    rest(i)
}

/// Matches trailing " and <rest>" or " or <rest>" or " and/or <rest>".
/// Handles: `fruit and fruit jams and preserves` (second "and" is noise),
///          `almonds and almond-flavored cookies or cream`
fn trailing_conjunction(i: &str) -> IResult<&str, &str> {
    let (i, _) = alt((tag(" and/or "), tag(" and "), tag(" or ")))(i)?;
    rest(i)
}

/// Matches any trailing noise after a base ingredient and discards it.
/// Tries specific patterns first, with greedy comma fallback last.
fn trailing_noise(i: &str) -> IResult<&str, &str> {
    alt((
        trailing_parens,
        trailing_qualifier,
        trailing_plus,
        trailing_spaced_slash,
        trailing_nospace_slash,
        trailing_colon,
        trailing_emdash,
        trailing_bracket,
        trailing_semicolon,
        trailing_conjunction,
        trailing_simple_qualifier, // greedy fallback, must be last
    ))(i)
}

fn complete_assoc(i: &str) -> IResult<&str, Parse> {
    let (remainder, output) = alt((
        all_consuming(fallback),
        all_consuming(general_eg_specifics),
        // leftside + parens + trailing qualifier
        all_consuming(terminated(
            map(
                separated_pair(
                    leftside,
                    multispace1,
                    delimited(
                        tag("("),
                        parenthesized,
                        tag(")"),
                    ),
                ),
                Parse::from,
            ),
            preceded(opt(tag(",")), trailing_qualifier),
        )),
        // leftside + trailing qualifier (handles e.g., esp., i.e.)
        all_consuming(terminated(leftside, trailing_qualifier)),
        all_consuming(map(
            separated_pair(
                leftside,
                multispace1,
                delimited(
                    tag("("),
                    parenthesized,
                    tag(")"),
                ),
            ),
            Parse::from,
        )),
        all_consuming(leftside),
        // leftside + any trailing noise (greedy patterns)
        all_consuming(terminated(leftside, trailing_noise)),
    ))(i)?;

    Ok((remainder, output))
}

fn fallback(i: &str) -> IResult<&str, Parse> {
    lazy_static! {
        static ref FALLBACKS: Vec<(&'static str, &'static [&'static str])> = vec![
            ("adobo sauce and/or seasoning (see also chiles, chipotle)",
             &["adobo sauce", "adobo seasoning", "chiles, chipotle"]),
            ("asian cuisine, and sometimes called the potato of asia",
             &["asian cuisine"]),
            ("squash, summer and esp. winter, e.g., butternut, delicata, kabocha",
             &["squash"]),
        ];
    }
    for (pattern, names) in FALLBACKS.iter() {
        if i == *pattern {
            let mut p = Parse::default();
            for name in *names {
                p.insert_str(name);
            }
            return Ok(("", p));
        }
    }
    Err(nom::Err::Error(nom::error::Error {
        input: i,
        code: nom::error::ErrorKind::ParseTo,
    }))
}

fn leftside(i: &str) -> IResult<&str, Parse> {
    alt((
        conjunction,
        map(
            separated_pair(ing_in_general, tag(", "), or_ing),
            Parse::from,
        ),
        ing_in_general,
        map(
            // TODO: this is duplicated in see also. consider refactoring
            separated_pair(ingredient_list, tag(", "), and_ing),
            Parse::from,
        ),
        ingredient,
    ))(i)
}

fn parenthesized(i: &str) -> IResult<&str, Parse> {
    alt((
        map(
            separated_pair(
                see_also,
                tag(", e.g., "),
                ingredient_list,
            ),
            Parse::from,
        ),
        map(
            separated_pair(see_also, tag("; "), ingredient),
            Parse::from,
        ),
        map(
            separated_pair(alt((aka, and_ing)), tag("; "), see_also),
            Parse::from,
        ),
        see_also,
        aka,
    ))(i)
}

fn see_also(i: &str) -> IResult<&str, Parse> {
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
                    separated_pair(
                        ingredient_list,
                        tag(", "),
                        and_ing,
                    ),
                    Parse::from,
                ),
                ingredient_list,
                ingredient,
            )),
        ),
        preceded(
            tag("see "),
            alt((
                map(
                    separated_pair(ingredient, tag(" and "), ingredient),
                    Parse::from,
                ),
                terminated(alt((ingredient_list, ingredient)), tag(", etc.")),
                alt((ingredient_list, ingredient)),
            )),
        ),
    ))(i)
}

fn ingredient_list(i: &str) -> IResult<&str, Parse> {
    // "eggs, green; pepper, bell",
    let (i, vec) = alt((
        separated_list1(tag("; "), qualified),
        separated_list1(tag(", "), ingredient),
    ))(i)?;
    // we can unwrap because list1 matches at least one?
    let r = Parse::from_iter(vec);
    Ok((i, r))
}

fn aka(i: &str) -> IResult<&str, Parse> {
    alt((
        preceded(tag("aka "), conjunction),
        preceded(tag("aka "), ingredient),
    ))(i)
}

fn general_eg_specifics(i: &str) -> IResult<&str, Parse> {
    let (i, (general, _, specifics)) = tuple((
        word,
        tag(", e.g., "),
        separated_list1(tag(", "), word),
    ))(i)?;

    let mut result = Parse::default();

    specifics
        .iter()
        .map(|&specific| {
            vec![
                format!("{}, {}", general, specific),
                format!("{} {}", specific, general),
            ]
        })
        .flatten()
        .for_each(|s| result.insert(s));

    Ok((i, result))
}

fn conjunction(i: &str) -> IResult<&str, Parse> {
    let (i, (fst, _, snd)) = alt((
        tuple((ingredient, multispace1, and_ing)),
        tuple((ingredient, multispace1, or_ing)),
    ))(i)?;
    let combined = fst + snd;
    Ok((i, combined))
}

fn and_ing(i: &str) -> IResult<&str, Parse> {
    preceded(tag("and "), ingredient)(i)
}

fn or_ing(i: &str) -> IResult<&str, Parse> {
    preceded(tag("or "), ingredient)(i)
}

fn ing_in_general(i: &str) -> IResult<&str, Parse> {
    terminated(
        ingredient,
        alt((
            tag("—in general or mixed"),
            tag(", in general or mixed"),
            tag("—in general"),
            tag(", in general"),
        )),
    )(i)
}

fn ingredient(i: &str) -> IResult<&str, Parse> {
    let (i, out) = alt((
        map(word4, Parse::from),
        map(word3, Parse::from),
        map(word2, Parse::from),
        qualified,
        map(word, Parse::from),
    ))(i)?;
    Ok((i, out))
}

/// Loads normalized titles from the book's ebook data.
/// Returns an empty set on any error (file not found, parse error, etc.).
fn book_title_set() -> HashSet<String> {
    load_book_titles().unwrap_or_default()
}

fn load_book_titles() -> anyhow::Result<HashSet<String>> {
    let paths = crate::file_paths_sorted(crate::book_path())?;
    let strings = flavor_common::read_paths_to_strings(&paths)?;
    let (_, htmls) =
        crate::ingredient_html::IngredientHtml::parse_lines(&strings);
    let titles_raw: Vec<&str> =
        htmls.iter().map(|x| x.title.as_str()).collect();
    let titles_htmls: Vec<scraper::Html> = titles_raw
        .iter()
        .map(|t| scraper::Html::parse_document(t))
        .collect();
    let titles_elems: Vec<scraper::ElementRef> = titles_htmls
        .iter()
        .map(|doc| doc.root_element())
        .collect();
    let titles_verbatim = crate::get_titles_verbatim(&titles_elems)?;
    let titles_norm = crate::normalize_titles(&titles_verbatim)?;
    Ok(titles_norm.into_iter().collect())
}

// recognizes ingredients in format "pepper, bell" or "palm, hearts of"
fn qualified_inner(input: &str, validate_trie: bool) -> IResult<&str, Parse> {
    lazy_static! {
        static ref TRIE: trie_rs::Trie<u8> = new_trie();
        static ref BOOK_TITLES: HashSet<String> = book_title_set();
    }
    let (input, (base, _, _, qualifier)) = alt((
        tuple((word, tag(","), multispace1, word2)),
        tuple((word, tag(","), multispace1, word)),
    ))(input)?;
    let qualified_form = format!("{}, {}", base, qualifier);

    if validate_trie
        && TRIE.predictive_search(&qualified_form).is_empty()
        && !BOOK_TITLES.contains(&qualified_form)
    {
        let e = nom::error::Error {
            input,
            code: nom::error::ErrorKind::ParseTo,
        };
        return Err(nom::Err::Error(e));
    }

    let mut r = Parse::from(format!("{} {}", qualifier, base));
    r.insert(qualified_form);
    Ok((input, r))
}

fn qualified(input: &str) -> IResult<&str, Parse> {
    qualified_inner(input, true)
}

fn qualified_scary(input: &str) -> IResult<&str, Parse> {
    qualified_inner(input, false)
}

fn word4(i: &str) -> IResult<&str, &str> {
    recognize(tuple((word3, multispace1, word)))(i)
}

fn word3(i: &str) -> IResult<&str, &str> {
    recognize(tuple((word2, multispace1, word)))(i)
}

fn word2(i: &str) -> IResult<&str, &str> {
    recognize(tuple((word, multispace1, word)))(i)
}

fn word(input: &str) -> IResult<&str, &str> {
    if input.is_empty() || starts_with_keyword(input) {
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
    if out.is_empty() || is_keyword(out) {
        let e = nom::error::Error {
            input,
            code: nom::error::ErrorKind::ParseTo,
        };
        let r = nom::Err::Error(e);
        return Err(r);
    }
    Ok((input, out.into()))
}

fn is_keyword(s: &str) -> bool {
    const KEYWORDS: [&str; 1] = ["and"];
    for &kw in KEYWORDS.iter() {
        if s == kw {
            return true;
        }
    }
    return false;
}

fn starts_with_keyword(s: &str) -> bool {
    const KEYWORDS: [&str; 5] =
        ["and/or", "or ", "and ", "e.g.", "etc."];
    for kw in &KEYWORDS {
        if s.starts_with(kw) {
            return true;
        }
    }
    return false;
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::hash::Hash;

    use anyhow::anyhow;
    use literal::{set, SetLiteral};

    use crate::get_some_titles;

    use super::*;

    enum Expect<T> {
        Error,
        Ok(HashSet<T>),
    }

    impl<Item> SetLiteral<Item> for Expect<Item>
    where
        Item: Eq + Hash,
    {
        fn new() -> Self {
            Expect::Ok(HashSet::new())
        }

        fn insert(m: &mut Self, item: Item) {
            match m {
                Expect::Ok(set) => {
                    set.insert(item);
                }
                _ => {}
            }
        }
    }

    type TestCase = (&'static str, Expect<&'static str>);
    type TestCasePrev = (&'static str, HashSet<&'static str>);
    type TestCasePrimitive = (&'static str, &'static str);
    type Combinator = fn(&str) -> IResult<&str, Parse>;
    type CombinatorStr = fn(&str) -> IResult<&str, &str>;

    #[test]
    #[ignore]
    fn test_complete_title_on_real_data2() -> anyhow::Result<()> {
        let titles = get_some_titles()?;
        for input in titles {
            let lower = input.to_lowercase();
            match complete_assoc(&lower) {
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
            // Trailing qualifier patterns
            (
                "baked goods, e.g., breads, cakes, cookies, muffins",
                set! {"baked goods"},
            ),
            (
                "cheese, e.g., blue, feta, goat, ricotta salata",
                set! {"cheese"},
            ),
            // Pattern 2: trailing esp.
            (
                "bell peppers, esp. red",
                set! {"bell peppers"},
            ),
            (
                "nuts, esp. almonds, cashews, peanuts, pecans, pine nuts",
                set! {"nuts"},
            ),
            // Pattern 3: trailing i.e.
            (
                "dals, i.e., indian stewed lentils",
                set! {"dals"},
            ),
            (
                "mirin, i.e., rice wine",
                set! {"mirin"},
            ),
            // Compound: esp. before e.g.
            (
                "baked goods, esp. italian, e.g., cakes, cookies, piecrusts",
                set! {"baked goods"},
            ),
            // "other" noise before e.g.
            (
                "beans, other, e.g., anasazi, fava, green",
                set! {"beans"},
            ),
            // Trailing simple comma qualifiers
            (
                "acorn squash, stuffed",
                set! {"acorn squash"},
            ),
            (
                "beans, dried",
                set! {"beans"},
            ),
            (
                "beans, green",
                set! {"beans, green", "green beans"},
            ),
            (
                "asparagus, green",
                set! {"asparagus"},
            ),
            (
                "basil, thai",
                set! {"basil, thai", "thai basil"},
            ),
            (
                "bacon, tempeh",
                set! {"bacon"},
            ),
            (
                "artichokes, jerusalem",
                set! {"artichokes, jerusalem", "jerusalem artichokes"},
            ),
            // Multi-word qualifier
            (
                "beans, fermented black",
                set! {"beans, fermented black", "fermented black beans"},
            ),
            (
                "bean pastes, fermented",
                set! {"bean pastes"},
            ),
            (
                "breads, whole-grain",
                set! {"breads"},
            ),
            (
                "wine, dry white",
                set! {"wine"},
            ),
            // Qualifier + e.g. chain
            (
                "beans, dried, e.g., black, kidney, pinto",
                set! {"beans"},
            ),
            (
                "apples, tart, e.g., granny smith, winesap",
                set! {"apples"},
            ),
            (
                "baked goods, multigrain, e.g., breads, muffins",
                set! {"baked goods"},
            ),
            (
                "bagel, whole grain, e.g., with nut butter",
                set! {"bagel"},
            ),
            // Comma-separated compound lists (extract first item at minimum)
            (
                "apples, apple cider, apple juice",
                set! {"apples"},
            ),
            (
                "apples, apple cider and apple juice",
                set! {"apples"},
            ),
            (
                "apples, apple cider, or apple juice",
                set! {"apples"},
            ),
            (
                "apples, baked",
                set! {"apples"},
            ),
            // Parenthetical after base ingredient
            (
                "allspice (peak: autumn/winter)",
                set! {"allspice"},
            ),
            (
                "ghee (clarified butter)",
                set! {"ghee"},
            ),
            (
                "apples (dried and fresh), apple cider, and apple juice",
                set! {"apples"},
            ),
            (
                "mirepoix (carrots + celery + onions)",
                set! {"mirepoix"},
            ),
            // Plus patterns
            (
                "almond milk + almonds + oat flour + oil",
                set! {"almond milk"},
            ),
            (
                "ricotta + almonds + cinnamon + honey",
                set! {"ricotta"},
            ),
            // Slash patterns (spaced)
            (
                "butter / ghee",
                set! {"butter"},
            ),
            (
                "hot chocolate / hot cocoa",
                set! {"hot chocolate"},
            ),
            // Slash patterns (unspaced)
            (
                "preserves/jams",
                set! {"preserves"},
            ),
            (
                "ices/granitas",
                set! {"ices"},
            ),
            // Colon patterns
            (
                "egg dishes: frittatas, omelets, scrambled",
                set! {"egg dishes"},
            ),
            (
                "pastas: fettuccine, orzo, penne, ravioli, spaghetti",
                set! {"pastas"},
            ),
            // Bracket patterns
            (
                "caribbean cuisines [+ cumin + garlic + orange juice + oregano]",
                set! {"caribbean cuisines"},
            ),
            // Em-dash patterns
            (
                "squash\u{2014}e.g., acorn, buttercup, butternut",
                set! {"squash"},
            ),
            // Semicolon patterns
            // "apples, dried or fresh" is parsed as conjunction of qualified "apples, dried" or "fresh"
            // Note: "fresh" is filtered as a bare modifier in parse_assoc_html (post-processing)
            (
                "apples, dried or fresh; and apple juice",
                set! {"apples, dried", "dried apples", "fresh"},
            ),
            // Trailing conjunction patterns
            (
                "fruit and fruit jams and preserves",
                set! {"fruit", "fruit jams"},
            ),
            // In-general or mixed
            (
                "berries, in general or mixed",
                set! {"berries"},
            ),
            (
                "herbs, in general or mixed",
                set! {"herbs"},
            ),
            // 4-word ingredients
            (
                "corn on the cob",
                set! {"corn on the cob"},
            ),
            (
                "mashed potatoes with skins",
                set! {"mashed potatoes with skins"},
            ),
        ];
        return run_test_cases_on_combinator(
            complete_assoc,
            cases.as_slice(),
        );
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
        return run_test_cases_on_combinator(
            leftside,
            cases.as_slice(),
        );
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
            (
                "aka apples; see also sticks",
                set! {"apples", "sticks"},
            ),
            (
                "and apples; see also sticks",
                set! {"apples", "sticks"},
            ),
        ];
        return run_test_cases_on_combinator(
            parenthesized,
            cases.as_slice(),
        );
    }

    #[test]
    fn test_ing_in_general() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("eggs—in general", set! {"eggs"}),
            ("garlic, in general", set! {"garlic"}),
        ];
        return run_test_cases_on_combinator(
            ing_in_general,
            cases.as_slice(),
        );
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
        return run_test_cases_on_combinator(
            see_also,
            cases.as_slice(),
        );
    }

    #[test]
    fn test_general_eg_specifics() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![(
            "beans, e.g., black, fava",
            set! {"beans, fava", "fava beans", "beans, black", "black beans"},
        )];
        return run_test_cases_on_combinator(
            general_eg_specifics,
            cases.as_slice(),
        );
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
        return run_test_cases_on_combinator(
            ingredient_list,
            cases.as_slice(),
        );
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
                "adobo sauce and/or seasoning (see also chiles, chipotle)",
                Expect::Error,
            ),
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
        return run_test_cases_on_combinator(
            conjunction,
            cases.as_slice(),
        );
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
        return run_test_cases_on_combinator(
            or_ing,
            cases.as_slice(),
        );
    }

    #[test]
    fn test_and_ing() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            ("and light blue cheese", set! {"light blue cheese"}),
            ("and blue cheese", set! {"blue cheese"}),
            ("and cheese", set! {"cheese"}),
            (
                "and pepper, bell",
                set! {"bell pepper", "pepper, bell"},
            ),
            (
                "and palm, hearts of",
                set! {"hearts of palm", "palm, hearts of"},
            ),
        ];
        return run_test_cases_on_combinator(
            and_ing,
            cases.as_slice(),
        );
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
        return run_test_cases_on_combinator(
            ingredient,
            cases.as_slice(),
        );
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
        run_test_cases_on_combinator(qualified, cases.as_slice())?;
        Ok(())
    }

    #[test]
    fn test_fallback() -> anyhow::Result<()> {
        let cases: Vec<TestCase> = vec![
            //            ("adobo sauce and/or seasoning (see also chiles, chipotle)", set! {"eggs, green", "green eggs"}),
        ];
        run_test_cases_on_combinator(fallback, cases.as_slice())?;
        Ok(())
    }

    #[test]
    fn test_word() -> anyhow::Result<()> {
        let cases: Vec<TestCasePrimitive> = vec![
            ("pepper", "pepper"),
            ("apple ", "apple"),
            ("LAMB’S-QUARTER", "LAMB’S-QUARTER"),
        ];
        return run_test_cases_on_str_combinator(
            word,
            cases.as_slice(),
        );
    }

    #[test]
    fn test_word2() -> anyhow::Result<()> {
        let cases: Vec<TestCasePrimitive> =
            vec![("red pepper", "red pepper"), ("a b c", "a b")];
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

    fn run_test_cases_on_combinator(
        f: Combinator,
        cases: &[TestCase],
    ) -> anyhow::Result<()> {
        f("")
            .expect_err("expected empty input to result in an error");
        f("&*(&*(")
            .expect_err("expected empty input to result in an error");
        for test_case in cases {
            let input = test_case.0.to_lowercase();
            match &test_case.1 {
                Expect::Error => match f(&input) {
                    Err(_e) => {
                        return Ok(());
                    }
                    Ok((remainder, result)) => {
                        let e = anyhow!(
                            "expected an error but remainder was '{}' and output was '{}' for input '{}'",
                            remainder,
                            result,
                            input,
                        );
                        return Err(e);
                    }
                },
                Expect::Ok(set) => match f(&input) {
                    Err(e) => {
                        return Err(anyhow!(
                            "input was: '{}'; err: {}",
                            input,
                            e
                        ));
                    }
                    Ok((remainder, result)) => {
                        assert_eq!(
                            "", remainder,
                            "remainder is expected to be empty. NB, input was '{}' and result is: '{}'",
                            test_case.0, result,
                        );
                        assert_eq!(set, &result.names_as_refs());
                    }
                },
            }
        }
        Ok(())
    }

    fn run_test_cases_on_str_combinator(
        f: CombinatorStr,
        cases: &[TestCasePrimitive],
    ) -> anyhow::Result<()> {
        f("").expect_err("expected empty input to return an error");
        for test_case in cases {
            let (_, result) = f(&test_case.0)?;
            assert_eq!(test_case.1, result);
        }
        Ok(())
    }

    // Fix 1: Book titles recognized in qualified() disambiguation
    #[test]
    fn test_qualified_book_titles() -> anyhow::Result<()> {
        // These are book titles that should now be recognized by qualified()
        let cases: Vec<TestCase> = vec![
            (
                "pepper, black",
                set! {"pepper, black", "black pepper"},
            ),
            (
                "artichokes, jerusalem",
                set! {"artichokes, jerusalem", "jerusalem artichokes"},
            ),
            (
                "basil, thai",
                set! {"basil, thai", "thai basil"},
            ),
            (
                "beans, fermented black",
                set! {"beans, fermented black", "fermented black beans"},
            ),
        ];
        run_test_cases_on_combinator(qualified, cases.as_slice())?;
        Ok(())
    }

    // Fix 2: Bare modifier filtering in parse_assoc_html
    #[test]
    fn test_filter_bare_modifiers() -> anyhow::Result<()> {
        // "fresh" should be filtered out as a bare modifier
        let result = parse_assoc_html("apricots, dried or fresh")?;
        let names = result.names();
        assert!(
            names.contains("apricots, dried") || names.contains("dried apricots"),
            "should contain apricots form, got: {:?}",
            names
        );
        assert!(
            !names.contains("fresh"),
            "standalone 'fresh' should be filtered, got: {:?}",
            names
        );

        // "winter" should be filtered out as a bare modifier
        let result = parse_assoc_html("squash, summer and winter")?;
        let names = result.names();
        assert!(
            names.contains("squash, summer") || names.contains("summer squash"),
            "should contain squash form, got: {:?}",
            names
        );
        assert!(
            !names.contains("winter"),
            "standalone 'winter' should be filtered, got: {:?}",
            names
        );

        Ok(())
    }
}
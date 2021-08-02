use std::collections::HashSet;

use itertools::Itertools;

#[derive(Clone, Default)]
pub struct IngredientHtml {
    pub title: String,
    pub headnotes: Vec<String>,
    pub assocs: Vec<String>,
    pub affinities: Vec<String>,
}

impl IngredientHtml {
    pub fn parse_lines(
        files: &[String],
    ) -> (Vec<usize>, Vec<IngredientHtml>) {
        let mut indices = HashSet::<usize>::new();
        let mut out = Vec::new();
        let mut curr = IngredientHtml::default();

        for (i, f) in files.iter().enumerate() {
            let mut in_headnote = false;
            let mut in_affinities = false;

            for line in f.lines() {
                if is_title(line) {
                    // TODO refactor to extract common method. there are complications
                    // around lifetime and borrowing, so don't get too worked up if
                    // it doesn't go as planned.
                    if !curr.title.is_empty() {
                        indices.insert(i);
                        out.push(curr.clone());
                        curr = IngredientHtml::default();
                        in_affinities = false;
                    }
                    curr.title = line.to_string();
                }

                if is_assoc_or_affinity(line) {
                    if in_affinities {
                        curr.affinities.push(line.to_string());
                    } else {
                        curr.assocs.push(line.to_string());
                    }
                }

                if in_headnote {
                    curr.headnotes.push(line.to_string());
                    in_headnote = false;
                }

                // NB: function remains in affinities until next recipe
                in_affinities =
                    in_affinities || is_affinities_delim_start(line);

                // NB: remains in headnote for just one line
                in_headnote = is_headnote_delim_start(line);
            }

            if !curr.title.is_empty() {
                indices.insert(i);
                out.push(curr.clone());
                curr = IngredientHtml::default();
                in_affinities = false;
            }
        }
        (indices.into_iter().sorted().collect(), out)
    }
}

fn is_headnote_delim_start(s: &str) -> bool {
    s.starts_with(r#"<div class="headnote">"#)
}

fn is_assoc_or_affinity(s: &str) -> bool {
    s.starts_with(r#"<p class="ingredient">"#)
}

fn is_recipe_delim_start(s: &str) -> bool {
    s == r#"<div class="recipe">"#
}

fn is_affinities_delim_start(s: &str) -> bool {
    // TODO test that there are 436 in book
    s.contains(r#"ingredients-title"#)
        && s.contains(r#"Flavor Affinities"#)
}

fn is_title(s: &str) -> bool {
    s.starts_with(r#"<h1 class="recipe-title""#)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_is_title() -> anyhow::Result<()> {
        assert!(!is_recipe_delim_start(""));
        assert!(is_recipe_delim_start(r#"<div class="recipe">"#));
        Ok(())
    }

    #[test]
    fn test_lines() -> anyhow::Result<()> {
        static FRAGMENT: &str = r#"
<div class="galley-rw">
<section class="bodymatter-rw Chapter-rw" epub:type="bodymatter chapter" id="chapter004d">
<p class="lineh1"> </p>
<div class="recipe">
<h1 class="recipe-title" id="link-recipe619"><span class="b1">CHERRIES, DRIED, esp. SOUR</span></h1>
<div class="headnote">
<p class="noindent"><strong>Flavor:</strong> sour, with a chewy texture</p>
</div>
<div class="headnote">
<p class="noindent"><strong>Volume:</strong> moderate–loud</p>
</div>
<div class="ingredients">
<p class="ingredient">apples and apple juice</p>
<p class="ingredient"><em>baked goods, e.g., biscotti, breads, pastries</em></p>
<p class="ingredient">walnuts</p>
</div>
<div class="ingredients">
<h1 class="ingredients-title">Flavor Affinities</h1>
<p class="ingredient">dried cherries + apple juice + ginger + quince + sugar</p>
</div>
<div class="sidebarh2">
<h1 class="sidebar-titlehs2">Dishes</h1>
<div class="blockquote-b">
<p class="noindenth1"><strong>Glenmere Salad: Baby Mixed Greens, Beets, Radishes, Candied Walnuts, Dried Cherries, Goat Cheese, and Cherry Vinaigrette</strong></p>
<p class="attributionhs">—Glenmere Mansion (Chester, New York)</p>
</div>
</div>
</div>
<p class="lineh1"> </p>
    "#;
        let strings = vec![FRAGMENT.to_string()];
        let (_, htmls) = IngredientHtml::parse_lines(&strings);
        assert_eq!(1, htmls.len());
        assert_eq!(2, htmls.get(0).unwrap().headnotes.len());
        assert_eq!(1, htmls.get(0).unwrap().affinities.len());
        assert_eq!(3, htmls.get(0).unwrap().assocs.len());
        let notes = &htmls.get(0).unwrap().headnotes;
        assert!(notes.get(0).unwrap().contains("Flavor:"));
        assert!(notes.get(1).unwrap().contains("Volume:"));
        Ok(())
    }
}
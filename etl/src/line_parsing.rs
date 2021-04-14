
#[derive(Clone)]
pub(crate) struct IngredientHtml<'a> {
    title: &'a str,
    lines: Vec<&'a str>,
}

pub(crate) fn parse_lines(files: &[String]) -> Vec<IngredientHtml> {
    let mut in_recipe = false;
    let mut out = Vec::new();
    let mut curr = IngredientHtml{title: "", lines:Vec::new()};
    for f in files {
        for line in f.lines() {
            if in_recipe {
                if is_assoc(line) {
                    &curr.lines.push(line);
                }
            } else {
                if is_title(line) {
                    out.push(curr.clone());
                    in_recipe = true;
                    // save line to struct
                    // curr.title = line;
                }
            }
        }
    }
    out
}

fn is_assoc(s: &str) -> bool {
    false
}

fn is_title(s: &str) -> bool {
    // contains div .recipe pattern
    // skip the extraction just test and match
    // using parser library?
    false
}


#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[test]
    fn test_lines() -> anyhow::Result<()> {
        Ok(())
    }
}
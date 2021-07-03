use crate::cache::maybe_get_or_insert_with;
use crate::images::recipe_id;
use crate::{images, RecipeID, Database};
use anyhow::anyhow;
use color_thief::get_palette;
use color_thief::ColorFormat::Rgb;
use flavor_common::from_repo_root;
use rgb::ComponentBytes;
use std::collections::HashMap;
use std::fs::DirEntry;
use std::{fs, io};

fn compute_colors() -> anyhow::Result<()> {
    /* NB: re: |max_colors_for_recipe_palettes|

    a recipe image may have colors that stand out
    and not all of them are what we're looking for.

    for instance, the dominant color might belong to a tablecloth.

    in order to work around this, we collect a larger set of colors
    with the hope that in aggregate, an ingredient's color will be present in many recipes.
    and therefore, we will be able to identify the ingredient in the end.
     */
    let max_colors_for_recipe_palettes = 16;

    let max_colors_for_ingredient_palettes = 2;

    // NB: |step| supposedly decreases computational cost of get_palette but i haven't noticed a difference.
    let step = 1;

    let fmt = Rgb;

    let recipe_image_filenames: Vec<DirEntry> =
        fs::read_dir(images::path())?
            .collect::<Result<Vec<DirEntry>, io::Error>>()?;

    let mut recipe_to_palette: HashMap<RecipeID, Vec<u8>> = HashMap::default();

    for dir_entry in recipe_image_filenames {
        let image_name = dir_entry.path();

        if image_name.extension().unwrap_or_default() != "jpg" {
            continue;
        }

        let recipe_id = recipe_id(&image_name)?;

        let cache_key = format!(
            "palette-{}-step-{}-recipe-{}",
            max_colors_for_recipe_palettes.to_string(),
            step.to_string(),
            recipe_id.to_string(),
        );

        let compute_recipe_palette = || {
            let image = image::open(&image_name)?;
            let data = image.to_rgb8().into_raw();
            let palette =
                get_palette(&data, fmt, step, max_colors_for_recipe_palettes)?;
            Ok(palette.as_bytes().to_vec())
        };

        let palette =
            maybe_get_or_insert_with(cache_key, compute_recipe_palette)?;

        recipe_to_palette.insert(recipe_id, palette);
    }

    assert!(!recipe_to_palette.is_empty());

    let db = Database::load()?;

    let palettes_path = from_repo_root("data/nyt/colors/ingredient_palettes");
    fs::create_dir_all(&palettes_path)?;

    for &ingredient_id in db.ingredients() {
        // we will concatenate the palettes of all recipes containing this ingredient into one vector
        let mut ingredient_candidates: Vec<u8> = Vec::new();

        let recipes_containing_this_ingredient = db
            .ingredients_recipes
            .get(&ingredient_id)
            .ok_or(anyhow!("no recipes present for ingredient"))?;

        for recipe_id in recipes_containing_this_ingredient {
            let recipe_palette = recipe_to_palette.get(recipe_id);
            recipe_palette.map(|p| ingredient_candidates.extend(p));
        }

        if ingredient_candidates.is_empty() {
            continue;
        }

        let ingredient_palette = get_palette(
            &ingredient_candidates,
            fmt,
            1,
            max_colors_for_ingredient_palettes,
        )?;
        let ingredient_name = db.ingredient_name(ingredient_id);

        for (i, color) in ingredient_palette.iter().enumerate() {
            let pixel = image::Rgb::<u8>::from([color.r, color.g, color.b]);
            let buffer = image::ImageBuffer::from_pixel(100, 100, pixel);
            let stem = format!("{}-{}", ingredient_name, i.to_string());
            let image_path = palettes_path.join(stem).with_extension("png");
            buffer.save(image_path)?;
        }
    }
    Ok(())
}

mod tests {
    use crate::color::*;

    #[test]
    #[ignore]
    fn test_compute_colors() -> anyhow::Result<()> {
        compute_colors()?;
        Ok(())
    }
}
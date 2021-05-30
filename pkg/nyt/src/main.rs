use std::process::exit;

use anyhow::anyhow;
use flavor_common::{
    debug_write, debug_write_json, debug_write_sorted, from_repo_root,
};
use itertools::Itertools;
use nyt::DB;
use plotters::prelude::*;
use std::collections::HashMap;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#?}", e);
        exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let db = DB::load()?;
    debug_write_json(&db.ingredients_recipes, "nyt.json")?;
    debug_write_sorted(
        &db.ingredients_not_in_a_recipe(),
        "nyt/not-in-any-recipe.txt",
    )?;
    debug_write(
        &db.pairings_sorted_by_frequency()
            .iter()
            .map(|(a, b, v)| format!("{} + {} ({})", a, b, v))
            .collect_vec(),
        "nyt/most-frequent-pairings.txt",
    )?;

    print_plot(&db)?;
    Ok(())
}

struct PlotData {
    bucket: usize,
    count: usize,
}

impl From<(usize, usize)> for PlotData {
    fn from((a, b): (usize, usize)) -> Self {
        PlotData {
            bucket: a,
            count: b,
        }
    }
}

fn plot_data(db: &DB) -> Vec<PlotData> {
    let freqs = db.pairing_frequencies();
    let mut out = HashMap::new();
    for (_, bucket) in freqs {
        *out.entry(bucket).or_default() += 1;
    }
    let mut out = out.into_iter().map(PlotData::from).collect::<Vec<_>>();
    out.sort_by_key(|d| d.bucket);
    out
}

fn print_plot(db: &DB) -> anyhow::Result<()> {
    let data = plot_data(db);

    let out_file_name = from_repo_root("debug/nyt/pairings-histogram.png");
    let root =
        BitMapBackend::new(&out_file_name, (1640, 480)).into_drawing_area();

    root.fill(&WHITE)?;

    println!("{} buckets", data.len());
    let x_spec = (0..data.len() as u32).into_segmented();

    let max_y = data
        .iter()
        .map(|d| d.count)
        .max()
        .ok_or(anyhow!("no max!"))?;
    println!("{} is the highest count", max_y);
    let y_spec = (0..100);

    let maxed = data.iter().filter(|d|d.count == max_y).collect_vec();
    println!("{:?}", maxed.first().unwrap().bucket);

    let mut chart = ChartBuilder::on(&root)
        .x_label_area_size(35)
        .y_label_area_size(40)
        .margin(5)
        .caption("Histogram Test", ("sans-serif", 50.0))
        .build_cartesian_2d(x_spec, y_spec)?;

    chart
        .configure_mesh()
        .disable_x_mesh()
        .bold_line_style(&WHITE.mix(0.3))
        .y_desc("Count")
        .x_desc("Bucket")
        .axis_desc_style(("sans-serif", 15))
        .draw()?;

    let data = data.iter().map(|d|d.count as u32).collect_vec();

    chart.draw_series(
        Histogram::vertical(&chart)
            .style(RED.mix(0.5).filled())
            .data(data.iter().map(|x: &u32| (*x, 4))),
    )?;

    // To avoid the IO failure being ignored silently, we manually call the present function
    root.present().expect("Unable to write result to file, please make sure 'plotters-doc-data' dir exists under current dir");
    Ok(())
}
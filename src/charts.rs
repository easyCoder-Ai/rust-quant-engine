use plotters::prelude::*;

pub fn draw_chart(
    prices: &[f64],
    sma: &[f64],
) -> Result<(), Box<dyn std::error::Error>> {

    let root =
        BitMapBackend::new("chart.png", (1280, 720))
            .into_drawing_area();

    root.fill(&WHITE)?;

    let max_price = prices
        .iter()
        .cloned()
        .fold(f64::MIN, f64::max);

    let min_price = prices
        .iter()
        .cloned()
        .fold(f64::MAX, f64::min);

    let mut chart = ChartBuilder::on(&root)
        .caption("Price + SMA", ("sans-serif", 40))
        .margin(10)
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(
            0..prices.len(),
            min_price..max_price,
        )?;

    chart.configure_mesh().draw()?;

    chart.draw_series(LineSeries::new(
        prices.iter().enumerate().map(|(x, y)| (x, *y)),
        &BLUE,
    ))?;

    chart.draw_series(LineSeries::new(
        sma.iter().enumerate().map(|(x, y)| (x + 4, *y)),
        &RED,
    ))?;

    root.present()?;

    Ok(())
}
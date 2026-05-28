pub fn sma(prices: &[f64], period: usize) -> Vec<f64> {
    prices
        .windows(period)
        .map(|window| {
            window.iter().sum::<f64>() / period as f64
        })
        .collect()
}

pub fn ema(prices: &[f64], period: usize) -> Vec<f64> {
    let multiplier = 2.0 / (period as f64 + 1.0);

    let mut ema_values = Vec::new();

    let mut previous_ema = prices[0];

    for &price in prices {
        let ema = (price - previous_ema) * multiplier + previous_ema;

        ema_values.push(ema);

        previous_ema = ema;
    }

    ema_values
}
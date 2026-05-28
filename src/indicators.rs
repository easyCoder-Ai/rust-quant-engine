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

        let ema =
            (price - previous_ema) * multiplier
            + previous_ema;

        ema_values.push(ema);

        previous_ema = ema;
    }

    ema_values
}

pub fn rsi(prices: &[f64], period: usize) -> Vec<f64> {

    let mut gains = Vec::new();
    let mut losses = Vec::new();

    for i in 1..prices.len() {

        let diff = prices[i] - prices[i - 1];

        if diff >= 0.0 {
            gains.push(diff);
            losses.push(0.0);
        } else {
            gains.push(0.0);
            losses.push(diff.abs());
        }
    }

    let avg_gain = sma(&gains, period);
    let avg_loss = sma(&losses, period);

    let mut rsi_values = Vec::new();

    for i in 0..avg_gain.len() {

        if avg_loss[i] == 0.0 {
            rsi_values.push(100.0);
            continue;
        }

        let rs = avg_gain[i] / avg_loss[i];

        let rsi =
            100.0 - (100.0 / (1.0 + rs));

        rsi_values.push(rsi);
    }

    rsi_values
}

pub fn macd(prices: &[f64]) -> Vec<f64> {

    let ema12 = ema(prices, 12);

    let ema26 = ema(prices, 26);

    let min_len =
        ema12.len().min(ema26.len());

    let mut macd_values = Vec::new();

    for i in 0..min_len {

        macd_values.push(
            ema12[i] - ema26[i]
        );
    }

    macd_values
}

pub fn bollinger_bands(
    prices: &[f64],
    period: usize,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {

    let sma_values = sma(prices, period);

    let mut upper_band = Vec::new();
    let mut lower_band = Vec::new();

    for window in prices.windows(period) {

        let mean =
            window.iter().sum::<f64>()
            / period as f64;

        let variance =
            window.iter()
            .map(|price| {
                (price - mean).powi(2)
            })
            .sum::<f64>()
            / period as f64;

        let std_dev = variance.sqrt();

        upper_band.push(mean + 2.0 * std_dev);

        lower_band.push(mean - 2.0 * std_dev);
    }

    (
        sma_values,
        upper_band,
        lower_band,
    )
}